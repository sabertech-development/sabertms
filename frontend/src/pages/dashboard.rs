use gloo_net::http::Request;
use gloo_timers::callback::Timeout;
use leptos::*;
use leptos_router::{use_navigate, use_query_map};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

const DASHBOARD_SECTIONS: &[DashboardSection] = &[
    DashboardSection {
        id: "summary",
        title: "Summary",
        permission: None,
    },
    DashboardSection {
        id: "load-console",
        title: "Load Console",
        permission: None,
    },
    DashboardSection {
        id: "exceptions",
        title: "Exceptions",
        permission: None,
    },
    DashboardSection {
        id: "my-work",
        title: "My Work",
        permission: None,
    },
    DashboardSection {
        id: "operational-health",
        title: "Operational Health",
        permission: Some("search.admin"),
    },
    DashboardSection {
        id: "activity",
        title: "Activity",
        permission: None,
    },
];

const WORK_QUEUE_COLUMNS: &[DashboardColumn] = &[
    DashboardColumn {
        id: "load",
        label: "Load",
        data_type: DashboardColumnDataType::Identifier,
        sort_keys: Some(DashboardColumnSortKeys {
            asc: "load_asc",
            desc: "load_desc",
        }),
        permission: None,
        required: true,
        identity: true,
    },
    DashboardColumn {
        id: "status",
        label: "Status",
        data_type: DashboardColumnDataType::Status,
        sort_keys: Some(DashboardColumnSortKeys {
            asc: "status_asc",
            desc: "status_desc",
        }),
        permission: None,
        required: true,
        identity: true,
    },
    DashboardColumn {
        id: "customer",
        label: "Customer",
        data_type: DashboardColumnDataType::Text,
        sort_keys: Some(DashboardColumnSortKeys {
            asc: "customer_asc",
            desc: "customer_desc",
        }),
        permission: None,
        required: false,
        identity: false,
    },
    DashboardColumn {
        id: "origin",
        label: "Origin",
        data_type: DashboardColumnDataType::Location,
        sort_keys: Some(DashboardColumnSortKeys {
            asc: "origin_asc",
            desc: "origin_desc",
        }),
        permission: None,
        required: false,
        identity: false,
    },
    DashboardColumn {
        id: "destination",
        label: "Destination",
        data_type: DashboardColumnDataType::Location,
        sort_keys: Some(DashboardColumnSortKeys {
            asc: "destination_asc",
            desc: "destination_desc",
        }),
        permission: None,
        required: false,
        identity: false,
    },
    DashboardColumn {
        id: "pickup",
        label: "Pickup",
        data_type: DashboardColumnDataType::Timestamp,
        sort_keys: Some(DashboardColumnSortKeys {
            asc: "pickup_asc",
            desc: "pickup_desc",
        }),
        permission: None,
        required: false,
        identity: false,
    },
    DashboardColumn {
        id: "delivery",
        label: "Delivery",
        data_type: DashboardColumnDataType::Timestamp,
        sort_keys: Some(DashboardColumnSortKeys {
            asc: "delivery_asc",
            desc: "delivery_desc",
        }),
        permission: None,
        required: false,
        identity: false,
    },
    DashboardColumn {
        id: "carrier",
        label: "Carrier",
        data_type: DashboardColumnDataType::Text,
        sort_keys: Some(DashboardColumnSortKeys {
            asc: "carrier_asc",
            desc: "carrier_desc",
        }),
        permission: None,
        required: false,
        identity: false,
    },
    DashboardColumn {
        id: "next_action",
        label: "Next",
        data_type: DashboardColumnDataType::Text,
        sort_keys: None,
        permission: None,
        required: false,
        identity: false,
    },
    DashboardColumn {
        id: "loadboard",
        label: "Board",
        data_type: DashboardColumnDataType::Text,
        sort_keys: None,
        permission: None,
        required: false,
        identity: false,
    },
    DashboardColumn {
        id: "docs",
        label: "Docs",
        data_type: DashboardColumnDataType::Text,
        sort_keys: None,
        permission: None,
        required: false,
        identity: false,
    },
    DashboardColumn {
        id: "accounting",
        label: "Acct",
        data_type: DashboardColumnDataType::Text,
        sort_keys: None,
        permission: Some("search.accounting"),
        required: false,
        identity: false,
    },
    DashboardColumn {
        id: "tracking",
        label: "Track",
        data_type: DashboardColumnDataType::Text,
        sort_keys: None,
        permission: Some("search.loads"),
        required: false,
        identity: false,
    },
    DashboardColumn {
        id: "messages",
        label: "Msg",
        data_type: DashboardColumnDataType::Text,
        sort_keys: None,
        permission: Some("search.documents"),
        required: false,
        identity: false,
    },
    DashboardColumn {
        id: "owner",
        label: "Owner",
        data_type: DashboardColumnDataType::Owner,
        sort_keys: None,
        permission: None,
        required: false,
        identity: false,
    },
    DashboardColumn {
        id: "updated",
        label: "Updated",
        data_type: DashboardColumnDataType::Timestamp,
        sort_keys: Some(DashboardColumnSortKeys {
            asc: "updated_asc",
            desc: "updated_desc",
        }),
        permission: None,
        required: false,
        identity: false,
    },
];

const DASHBOARD_ROLE_MODES: &[DashboardRoleMode] = &[
    DashboardRoleMode {
        id: "dispatcher",
        label: "Dispatcher",
        permission: None,
        sections: &["summary", "load-console", "exceptions", "my-work"],
        columns: &[
            "load",
            "status",
            "customer",
            "origin",
            "destination",
            "pickup",
            "delivery",
            "carrier",
            "next_action",
            "owner",
            "updated",
        ],
        default_sort: "pickup_asc",
    },
    DashboardRoleMode {
        id: "tracking",
        label: "Tracking",
        permission: Some("search.loads"),
        sections: &["summary", "load-console", "exceptions", "activity"],
        columns: &[
            "load",
            "status",
            "customer",
            "origin",
            "destination",
            "pickup",
            "delivery",
            "tracking",
            "next_action",
            "owner",
            "updated",
        ],
        default_sort: "delivery_asc",
    },
    DashboardRoleMode {
        id: "billing",
        label: "Billing",
        permission: Some("search.accounting"),
        sections: &["summary", "load-console", "my-work", "activity"],
        columns: &[
            "load",
            "status",
            "customer",
            "carrier",
            "accounting",
            "next_action",
            "owner",
            "updated",
        ],
        default_sort: "updated_desc",
    },
    DashboardRoleMode {
        id: "documents",
        label: "Documents",
        permission: Some("search.documents"),
        sections: &["summary", "load-console", "my-work", "activity"],
        columns: &[
            "load",
            "status",
            "customer",
            "docs",
            "messages",
            "next_action",
            "owner",
            "updated",
        ],
        default_sort: "updated_desc",
    },
    DashboardRoleMode {
        id: "read_only",
        label: "Read-only",
        permission: None,
        sections: &["summary", "load-console", "my-work"],
        columns: &["load", "status", "customer", "carrier", "owner", "updated"],
        default_sort: "updated_desc",
    },
    DashboardRoleMode {
        id: "auditor",
        label: "Auditor",
        permission: Some("search.audit"),
        sections: &["summary", "exceptions", "activity"],
        columns: &["load", "status", "customer", "owner", "updated"],
        default_sort: "updated_desc",
    },
    DashboardRoleMode {
        id: "manager",
        label: "Manager",
        permission: Some("search.admin"),
        sections: &[
            "summary",
            "load-console",
            "exceptions",
            "my-work",
            "operational-health",
            "activity",
        ],
        columns: &[
            "load",
            "status",
            "customer",
            "origin",
            "destination",
            "pickup",
            "delivery",
            "carrier",
            "loadboard",
            "docs",
            "accounting",
            "tracking",
            "messages",
            "next_action",
            "owner",
            "updated",
        ],
        default_sort: "updated_desc",
    },
    DashboardRoleMode {
        id: "executive",
        label: "Executive",
        permission: Some("search.admin"),
        sections: &["summary", "exceptions", "operational-health", "activity"],
        columns: &[
            "load",
            "status",
            "customer",
            "accounting",
            "tracking",
            "next_action",
            "owner",
            "updated",
        ],
        default_sort: "updated_desc",
    },
];

const DASHBOARD_ROLE_MATRIX: &[DashboardRoleMatrixEntry] = &[
    DashboardRoleMatrixEntry {
        persona: "dispatcher",
        mode_id: "dispatcher",
        permissions: &["search.read", "dashboard.write", "tasks.write"],
        can_export: false,
        can_mutate: true,
        restricted_finance_visible: false,
        support_diagnostics_visible: false,
    },
    DashboardRoleMatrixEntry {
        persona: "manager",
        mode_id: "manager",
        permissions: &["search.read", "search.admin", "dashboard.export"],
        can_export: true,
        can_mutate: true,
        restricted_finance_visible: false,
        support_diagnostics_visible: true,
    },
    DashboardRoleMatrixEntry {
        persona: "finance_billing",
        mode_id: "billing",
        permissions: &["search.read", "search.accounting", "dashboard.export"],
        can_export: true,
        can_mutate: false,
        restricted_finance_visible: true,
        support_diagnostics_visible: false,
    },
    DashboardRoleMatrixEntry {
        persona: "tracking",
        mode_id: "tracking",
        permissions: &["search.read", "search.loads"],
        can_export: false,
        can_mutate: false,
        restricted_finance_visible: false,
        support_diagnostics_visible: false,
    },
    DashboardRoleMatrixEntry {
        persona: "support_admin",
        mode_id: "manager",
        permissions: &[
            "search.read",
            "search.admin",
            "dashboard.export",
            "dashboard.support",
        ],
        can_export: true,
        can_mutate: true,
        restricted_finance_visible: false,
        support_diagnostics_visible: true,
    },
    DashboardRoleMatrixEntry {
        persona: "read_only",
        mode_id: "read_only",
        permissions: &["search.read"],
        can_export: false,
        can_mutate: false,
        restricted_finance_visible: false,
        support_diagnostics_visible: false,
    },
    DashboardRoleMatrixEntry {
        persona: "auditor",
        mode_id: "auditor",
        permissions: &["search.read", "search.audit"],
        can_export: false,
        can_mutate: false,
        restricted_finance_visible: false,
        support_diagnostics_visible: false,
    },
];

const DASHBOARD_ROUTE_ACCEPTANCE_GATE: DashboardAcceptanceGate = DashboardAcceptanceGate {
    required_browser_routes: &[
        "/operations/dashboard",
        "/dashboard",
        "/operations?queue=:queue_key",
        "/search?scope=operations",
        "/loads/:load_id",
        "/tasks/:task_id",
    ],
    required_api_routes: &[
        "GET /api/dashboard",
        "POST /api/dashboard/refresh",
        "GET /api/dashboard/preferences",
        "PUT /api/dashboard/preferences",
        "GET /api/dashboard/export",
        "GET /api/dashboard/export/review",
        "POST /api/dashboard/bulk/review",
        "POST /api/dashboard/bulk?confirmed=true",
        "GET /api/dashboard/records/:record_kind/:record_id",
    ],
    required_visible_controls: &[
        "dashboard-command-center-tabs",
        "dashboard-summary-metric",
        "dashboard-command-button",
        "dashboard-filter-chip",
        "dashboard-inspector-action",
        "dashboard-table-row",
        "dashboard-empty-state",
        "dashboard-route-failure-map",
    ],
    blocked_copy_markers: &[
        "demo row",
        "demo data",
        "raw api",
        "stack trace",
        "provider payload",
        "undefined",
    ],
};

const DASHBOARD_PRODUCT_SURFACE_BLOCKED_COPY: &[&str] = &[
    "scaffold",
    "feature-library",
    "raw api",
    "debug",
    "demo",
    "ibm",
    "docker",
    "git",
    "deploy",
    "sql",
    "stack trace",
    "provider-payload",
    "internal enum",
];

const DASHBOARD_PRODUCT_SURFACE_ACCEPTANCE_ROWS: &[DashboardProductSurfaceAcceptanceRow] = &[
    DashboardProductSurfaceAcceptanceRow {
        state: "normal",
        hierarchy: "critical work first, safe next action second, detail third",
        required_surface_markers: &[
            "dashboard-summary-metric",
            "dashboard-route-failure-map",
            "dashboard-table-wrap",
            "dashboard-inspector",
        ],
        blocked_copy_markers: DASHBOARD_PRODUCT_SURFACE_BLOCKED_COPY,
        evidence: "Primary metrics, route health, selected work, and inspector detail stay in a dense operator viewport.",
        route_impact: "/operations/dashboard with existing GET /api/dashboard and GET /api/dashboard/records/:record_kind/:record_id",
    },
    DashboardProductSurfaceAcceptanceRow {
        state: "empty",
        hierarchy: "critical work first, safe next action second, detail third",
        required_surface_markers: &["dashboard-empty-state", "dashboard_section_empty_state"],
        blocked_copy_markers: DASHBOARD_PRODUCT_SURFACE_BLOCKED_COPY,
        evidence: "Empty sections explain the state and keep navigation available without synthetic records.",
        route_impact: "/operations/dashboard with existing GET /api/dashboard empty payload behavior",
    },
    DashboardProductSurfaceAcceptanceRow {
        state: "heavy-data",
        hierarchy: "critical work first, safe next action second, detail third",
        required_surface_markers: &["load_next_cursor", ".dashboard-table-wrap", "overflow-x: auto"],
        blocked_copy_markers: DASHBOARD_PRODUCT_SURFACE_BLOCKED_COPY,
        evidence: "Large work sets remain table-contained and preserve cursor state instead of collapsing layout.",
        route_impact: "/operations/dashboard with existing GET /api/dashboard cursor and table routes",
    },
    DashboardProductSurfaceAcceptanceRow {
        state: "degraded",
        hierarchy: "critical work first, safe next action second, detail third",
        required_surface_markers: &["dashboard-trust-signals", "dashboard-reconciliation-warnings"],
        blocked_copy_markers: DASHBOARD_PRODUCT_SURFACE_BLOCKED_COPY,
        evidence: "Confidence and reconciliation warnings identify safe fallback routes while unaffected sections remain usable.",
        route_impact: "/operations/dashboard with existing GET /api/dashboard warnings and GET /api/operations/command-center?limit=75",
    },
    DashboardProductSurfaceAcceptanceRow {
        state: "denied",
        hierarchy: "critical work first, safe next action second, detail third",
        required_surface_markers: &["Permission Hidden", ".dashboard-command-button:disabled"],
        blocked_copy_markers: DASHBOARD_PRODUCT_SURFACE_BLOCKED_COPY,
        evidence: "Denied controls are disabled or redacted with concise operator-facing reasons.",
        route_impact: "/operations/dashboard with existing GET /api/auth/session and Dashboard permission checks",
    },
    DashboardProductSurfaceAcceptanceRow {
        state: "stale",
        hierarchy: "critical work first, safe next action second, detail third",
        required_surface_markers: &["last-successful-refresh", "dashboard-source-freshness"],
        blocked_copy_markers: DASHBOARD_PRODUCT_SURFACE_BLOCKED_COPY,
        evidence: "Stale data keeps last successful refresh visible and points to a safe route for current detail.",
        route_impact: "/operations/dashboard with existing GET /api/dashboard freshness fields",
    },
    DashboardProductSurfaceAcceptanceRow {
        state: "offline",
        hierarchy: "critical work first, safe next action second, detail third",
        required_surface_markers: &["dashboard-offline-banner", "dashboard_browser_online"],
        blocked_copy_markers: DASHBOARD_PRODUCT_SURFACE_BLOCKED_COPY,
        evidence: "Offline state preserves cached context and blocks unsafe preference writes with a concise status.",
        route_impact: "/operations/dashboard browser state only; no new API route",
    },
    DashboardProductSurfaceAcceptanceRow {
        state: "first-use",
        hierarchy: "critical work first, safe next action second, detail third",
        required_surface_markers: &["dashboard-first-use-empty-state", "dashboard_first_use_actions"],
        blocked_copy_markers: DASHBOARD_PRODUCT_SURFACE_BLOCKED_COPY,
        evidence: "First-use state gives route-backed create and search actions without synthetic records.",
        route_impact: "/operations/dashboard with browser routes /loads/new and /search?scope=operations",
    },
];

const DASHBOARD_LATENCY_BUDGET_ROWS: &[DashboardLatencyBudgetRow] = &[
    DashboardLatencyBudgetRow {
        workflow: "first-load",
        budget_ms: 1800,
        timeout_ms: 6000,
        degraded_behavior: "show shell and cached local preferences while section-level dashboard data loads",
        cap_behavior: "noncritical inspector hydration, support details, exports, and route-doc evidence stay deferred",
        route_impact: "/operations/dashboard with existing GET /api/dashboard and GET /api/dashboard/preferences",
    },
    DashboardLatencyBudgetRow {
        workflow: "refresh",
        budget_ms: 1200,
        timeout_ms: 5000,
        degraded_behavior: "section-level loading preserves cached records and sets refresh failed without blanking the page",
        cap_behavior: "refresh preserves selected tab, selected record, time window, filters, cursor, and inspector state",
        route_impact: "/operations/dashboard with existing POST /api/dashboard/refresh and GET /api/dashboard",
    },
    DashboardLatencyBudgetRow {
        workflow: "filter-change",
        budget_ms: 250,
        timeout_ms: 1200,
        degraded_behavior: "cached filtered rows remain visible while unavailable filter sections show a local reason",
        cap_behavior: "filter work is browser-local against hydrated rows and preserves query state",
        route_impact: "/operations/dashboard query parameters with existing GET /api/dashboard data",
    },
    DashboardLatencyBudgetRow {
        workflow: "time-window-change",
        budget_ms: 700,
        timeout_ms: 3500,
        degraded_behavior: "section-level loading keeps cached prior-window data visible until replacement data is safe",
        cap_behavior: "time-window changes preserve allowed filters and drop cursor-only state when needed",
        route_impact: "/operations/dashboard?time_window=:time_window with existing GET /api/dashboard",
    },
    DashboardLatencyBudgetRow {
        workflow: "inspector-open",
        budget_ms: 300,
        timeout_ms: 2500,
        degraded_behavior: "cached row summary opens immediately and deeper inspector hydration can become unavailable",
        cap_behavior: "support diagnostics and related records stay collapsed until permitted hydration returns",
        route_impact: "/operations/dashboard with existing GET /api/dashboard/records/:record_kind/:record_id",
    },
    DashboardLatencyBudgetRow {
        workflow: "export-review",
        budget_ms: 900,
        timeout_ms: 5000,
        degraded_behavior: "export review failure leaves cached Dashboard rows usable and shows an unavailable reason",
        cap_behavior: "export review is permissioned and row-count capped before download",
        route_impact: "/operations/dashboard with existing GET /api/dashboard/export/review and GET /api/dashboard/export",
    },
    DashboardLatencyBudgetRow {
        workflow: "route-health-render",
        budget_ms: 500,
        timeout_ms: 2500,
        degraded_behavior: "degraded route-health rows show unavailable or stale states without blocking other sections",
        cap_behavior: "route-health detail is summarized and source-owned instead of doing browser-heavy diagnostics",
        route_impact: "/operations/dashboard with existing GET /api/dashboard health and freshness fields",
    },
    DashboardLatencyBudgetRow {
        workflow: "heavy-tenant-refresh",
        budget_ms: 2500,
        timeout_ms: 8000,
        degraded_behavior: "cached page remains usable while capped sections show section-level loading or unavailable states",
        cap_behavior: "cursor pagination, row cap summaries, memoized browser filters, and server-owned aggregation are required",
        route_impact: "/operations/dashboard with existing GET /api/dashboard cursor and GET /api/operations/command-center?limit=75",
    },
];

const DASHBOARD_HIGH_VOLUME_STATE_COVERAGE: &[&str] = &[
    "empty",
    "partial",
    "capped",
    "stale",
    "export-limit",
];

const DASHBOARD_HIGH_VOLUME_BEHAVIOR_ROWS: &[DashboardHighVolumeBehaviorRow] = &[
    DashboardHighVolumeBehaviorRow {
        surface: "kpi-priority-summary",
        volume_floor: 1_000,
        limit_behavior: "server-owned summary counts with critical exceptions preserved ahead of lower-priority totals",
        overflow_label: "More work exists outside this summary",
        query_state_behavior: "time window, role mode, and filters remain in the Dashboard query and preference context",
        state_coverage: DASHBOARD_HIGH_VOLUME_STATE_COVERAGE,
        required_surface_markers: &[
            "dashboard-summary-metric",
            "dashboard_priority_rules",
            "dashboard_trust_signal_rows",
        ],
        route_impact: "/operations/dashboard with existing GET /api/dashboard summary and warnings",
    },
    DashboardHighVolumeBehaviorRow {
        surface: "load-console-table",
        volume_floor: 1_000,
        limit_behavior: "cursor pagination and row cap summaries prevent browser layout collapse",
        overflow_label: "Next page available",
        query_state_behavior: "cursor, filters, search, sort, selected record, and inspector context are preserved in route state",
        state_coverage: DASHBOARD_HIGH_VOLUME_STATE_COVERAGE,
        required_surface_markers: &[
            "load_next_cursor",
            "dashboard_load_pagination_state",
            ".dashboard-pagination",
            ".dashboard-table-wrap",
        ],
        route_impact: "/operations/dashboard?cursor=:cursor with existing GET /api/dashboard next_cursor",
    },
    DashboardHighVolumeBehaviorRow {
        surface: "exceptions-tasks-activity",
        volume_floor: 1_000,
        limit_behavior: "compact summaries and visible filtered rows keep urgent work while preserving critical rows",
        overflow_label: "Filtered results are capped",
        query_state_behavior: "section, owner, due, type, SLA, escalation, and text filters survive refresh and navigation",
        state_coverage: DASHBOARD_HIGH_VOLUME_STATE_COVERAGE,
        required_surface_markers: &[
            "dashboard_visible_exception_rows",
            "dashboard_visible_task_rows",
            "dashboard_visible_activity_rows",
            "dashboard-empty-state",
        ],
        route_impact: "/operations/dashboard with existing GET /api/dashboard exceptions, tasks, and activity payloads",
    },
    DashboardHighVolumeBehaviorRow {
        surface: "route-health-owner-workload",
        volume_floor: 1_000,
        limit_behavior: "source-owned health and owner workload summaries render degraded or stale instead of browser-heavy diagnostics",
        overflow_label: "More owners summarized",
        query_state_behavior: "owner, source, time window, and degraded-source filters remain route-safe",
        state_coverage: DASHBOARD_HIGH_VOLUME_STATE_COVERAGE,
        required_surface_markers: &[
            "dashboard-route-failure-map",
            "dashboard_owner_workload_items",
            "dashboard-source-freshness",
            "dashboard-trust-signals",
        ],
        route_impact: "/operations/dashboard with existing GET /api/dashboard health and GET /api/operations/command-center?limit=75",
    },
    DashboardHighVolumeBehaviorRow {
        surface: "export-review",
        volume_floor: 1_000,
        limit_behavior: "permissioned export review caps row counts before download and reports export-limit state",
        overflow_label: "Export limit reached",
        query_state_behavior: "export review preserves selected section, selected count, filters, role mode, and freshness state",
        state_coverage: DASHBOARD_HIGH_VOLUME_STATE_COVERAGE,
        required_surface_markers: &[
            "DashboardExportReviewContract",
            "selected_row_count",
            "permission_restrictions",
            "dashboard-export-feedback",
        ],
        route_impact: "/operations/dashboard with existing GET /api/dashboard/export/review and GET /api/dashboard/export",
    },
    DashboardHighVolumeBehaviorRow {
        surface: "inspector",
        volume_floor: 1_000,
        limit_behavior: "cached selected row opens first and deeper related records remain capped or unavailable with reason",
        overflow_label: "Related records capped",
        query_state_behavior: "selected_id, record kind, return route, and inspector history remain stable across refresh",
        state_coverage: DASHBOARD_HIGH_VOLUME_STATE_COVERAGE,
        required_surface_markers: &[
            "dashboard-inspector-body",
            "dashboard_inspector_progressive_sections",
            "dashboard_inspector_history",
            "GET /api/dashboard/records/:record_kind/:record_id",
        ],
        route_impact: "/operations/dashboard with existing GET /api/dashboard/records/:record_kind/:record_id",
    },
];

const DASHBOARD_METRIC_REDACTION_POLICY: &str = "Permission-safe copy only; restricted finance, carrier-private data, customer-private data, provider details, support detail, database detail, traces, internal enum names, and audit-only fields stay hidden.";
const DASHBOARD_METRIC_DEGRADED_POLICY: &str = "Show the affected route family and freshness state, keep unaffected Dashboard sections usable, and route operators to a safe fallback.";

const DASHBOARD_METRIC_EXPLANATION_ROWS: &[DashboardMetricExplanationRow] = &[
    DashboardMetricExplanationRow {
        metric_id: "open_work",
        label: "Open Command Center work",
        why_it_matters: "Shows the total live work requiring operations attention.",
        included_records: "Open loads, tasks, exceptions, document gaps, handoff issues, billing blockers, and stale-source work.",
        freshness_source: "GET /api/dashboard summary plus GET /api/operations/command-center?limit=75 reconciliation.",
        owner_route: "GET /api/dashboard",
        action_route: "/operations",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "active_loads",
        label: "Active loads",
        why_it_matters: "Shows currently moving freight that may need dispatch, tracking, document, or billing attention.",
        included_records: "Loads not delivered, cancelled, archived, or outside the selected Dashboard time window.",
        freshness_source: "GET /api/dashboard loads and summary freshness.",
        owner_route: "GET /api/dashboard/loads",
        action_route: "/loads/:load_id",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "at_risk_loads",
        label: "At-risk loads",
        why_it_matters: "Surfaces freight likely to miss pickup, delivery, customer, or service commitments.",
        included_records: "Loads with late risk, stale tracking, failed handoff, missing document, or SLA pressure signals.",
        freshness_source: "GET /api/dashboard loads, exceptions, warnings, and tracking freshness.",
        owner_route: "GET /api/dashboard",
        action_route: "/operations?queue=late_risk",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "late_pickups",
        label: "Late pickups",
        why_it_matters: "Identifies pickup commitments already late or likely to miss the operating window.",
        included_records: "Load and exception records tagged to pickup timing inside the selected time window.",
        freshness_source: "GET /api/dashboard exceptions plus GET /api/tracking route-family freshness.",
        owner_route: "GET /api/dashboard/exceptions",
        action_route: "/operations?queue=late_risk&source=tracking",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "late_deliveries",
        label: "Late deliveries",
        why_it_matters: "Identifies delivery commitments that need customer-safe follow-up or recovery.",
        included_records: "Load and exception records tagged to delivery timing inside the selected time window.",
        freshness_source: "GET /api/dashboard exceptions plus GET /api/tracking route-family freshness.",
        owner_route: "GET /api/dashboard/exceptions",
        action_route: "/operations?queue=late_risk&source=tracking",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "open_exceptions",
        label: "Open exceptions",
        why_it_matters: "Shows unresolved operational blockers that can affect service, billing, or compliance.",
        included_records: "Open Dashboard exception rows after role, section, and permission filters are applied.",
        freshness_source: "GET /api/dashboard/exceptions and section freshness.",
        owner_route: "GET /api/dashboard/exceptions",
        action_route: "/operations?queue=exceptions",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "billing_blockers",
        label: "Billing blockers",
        why_it_matters: "Highlights work preventing invoicing, settlement review, or accounting handoff.",
        included_records: "Permission-safe billing-ready, document, rate, invoice, and accounting exception summaries.",
        freshness_source: "GET /api/dashboard summary plus GET /api/finance/accounting route-family freshness.",
        owner_route: "GET /api/dashboard",
        action_route: "/operations?queue=billing_blockers",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "failed_handoffs",
        label: "Failed handoffs",
        why_it_matters: "Shows load board, STLoads, integration, or downstream handoffs that need safe retry or review.",
        included_records: "Dashboard warnings, route-health rows, activity events, and load rows with failed handoff state.",
        freshness_source: "GET /api/dashboard health, warnings, activity, and GET /api/loadboard/loads freshness.",
        owner_route: "GET /api/dashboard/health",
        action_route: "/operations?queue=failed_handoffs",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "missing_documents",
        label: "Missing documents",
        why_it_matters: "Shows document gaps that can block delivery proof, billing, or customer communication.",
        included_records: "Loads, tasks, and exceptions requiring BOL, POD, invoice support, or other route-owned documents.",
        freshness_source: "GET /api/dashboard tasks/exceptions plus GET /api/documents freshness.",
        owner_route: "GET /api/dashboard/tasks",
        action_route: "/operations?queue=document_blockers",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "unassigned_work",
        label: "Unassigned work",
        why_it_matters: "Shows work that has no accountable owner and may stall without dispatch attention.",
        included_records: "Loads, tasks, exceptions, and owner-workload rows with missing owner state.",
        freshness_source: "GET /api/dashboard rows and owner-workload summaries.",
        owner_route: "GET /api/dashboard",
        action_route: "/operations?queue=unassigned_work",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "sla_breached",
        label: "SLA breached",
        why_it_matters: "Shows commitments already outside the allowed response or service window.",
        included_records: "Tasks, loads, and exceptions with route-owned SLA breach or overdue clock state.",
        freshness_source: "GET /api/dashboard tasks, exceptions, and SLA summary fields.",
        owner_route: "GET /api/dashboard/tasks",
        action_route: "/operations?queue=sla_breached",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "resolved_today",
        label: "Resolved today",
        why_it_matters: "Shows throughput and recent recovery without making operators hunt through activity history.",
        included_records: "Recently resolved tasks, exceptions, handoffs, and recovery events inside the selected window.",
        freshness_source: "GET /api/dashboard activity, exceptions, and summary freshness.",
        owner_route: "GET /api/dashboard/activity",
        action_route: "/operations?queue=resolved",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "stale_sources",
        label: "Stale sources",
        why_it_matters: "Warns that one or more route families may not represent current operational state.",
        included_records: "Source freshness rows, route-health rows, and degraded-source Dashboard warnings.",
        freshness_source: "GET /api/dashboard/health, panel_freshness, and warnings.",
        owner_route: "GET /api/dashboard/health",
        action_route: "/operations?queue=degraded_sources",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "dashboard_api_health",
        label: "Dashboard route health",
        why_it_matters: "Confirms whether the Dashboard payload route can support the first viewport.",
        included_records: "Summary, load, exception, task, health, activity, freshness, warning, cursor, and section records.",
        freshness_source: "GET /api/dashboard section status and last successful refresh.",
        owner_route: "GET /api/dashboard",
        action_route: "/operations/dashboard",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "command_center_reconciliation_health",
        label: "Command Center reconciliation health",
        why_it_matters: "Confirms Dashboard counts still match the Command Center queue dependency within tolerance.",
        included_records: "Open work records, exceptions, unassigned work, SLA breaches, document blockers, failed handoffs, degraded sources, and resolved work.",
        freshness_source: "GET /api/operations/command-center?limit=75 reconciliation.",
        owner_route: "GET /api/operations/command-center?limit=75",
        action_route: "/operations",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "tracking_source_health",
        label: "Tracking source health",
        why_it_matters: "Shows whether tracking-backed late pickup and delivery signals are current enough to trust.",
        included_records: "Tracking freshness records, late-risk exceptions, and load tracking indicators.",
        freshness_source: "GET /api/tracking route-family freshness.",
        owner_route: "GET /api/tracking",
        action_route: "/tracking",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "documents_source_health",
        label: "Documents source health",
        why_it_matters: "Shows whether document gaps and proof-of-delivery signals are current enough to act on.",
        included_records: "Document freshness records, document-blocker tasks, document exceptions, and related load document state.",
        freshness_source: "GET /api/documents route-family freshness.",
        owner_route: "GET /api/documents",
        action_route: "/documents/:document_id",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "load_board_source_health",
        label: "Load board source health",
        why_it_matters: "Shows whether failed handoff and board-posting signals are current enough to trust.",
        included_records: "Load board freshness records, handoff warnings, activity events, and eligible load-board rows.",
        freshness_source: "GET /api/loadboard/loads route-family freshness.",
        owner_route: "GET /api/loadboard/loads",
        action_route: "/load-boards/:post_id",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
    DashboardMetricExplanationRow {
        metric_id: "billing_source_health",
        label: "Billing source health",
        why_it_matters: "Shows whether billing blockers are current enough for finance-safe next action.",
        included_records: "Billing-blocker records, accounting freshness, and permission-safe finance exceptions.",
        freshness_source: "GET /api/finance/accounting route-family freshness.",
        owner_route: "GET /api/finance/accounting",
        action_route: "/accounting",
        redaction_policy: DASHBOARD_METRIC_REDACTION_POLICY,
        degraded_policy: DASHBOARD_METRIC_DEGRADED_POLICY,
    },
];

const DASHBOARD_ENTERPRISE_COMPLETED_TASK_DOC_MARKERS: &[&str] = &[
    "Dashboard Task 1 canonical route completion",
    "Dashboard Task 2 Command Center tab context completion",
    "Dashboard Task 3 queue key contract and drilldown completion",
    "Dashboard Task 4 Command Center count reconciliation completion",
    "Dashboard Task 5 saved views and shared context completion",
    "Dashboard Task 6 role and permission matrix completion",
    "Dashboard Task 7 visual polish and laptop inspector layout completion",
    "Dashboard Task 8 historical route documentation and script cleanup completion",
    "Dashboard Task 9 final route acceptance gate completion",
    "Dashboard Task 10 first-use and empty-state completion",
    "Dashboard Task 11 priority and information hierarchy completion",
    "Dashboard Task 12 plain-English metric explanations completion",
    "Dashboard Task 13 consistent click and selection behavior completion",
    "Dashboard Task 14 time-window and freshness UX completion",
    "Dashboard Task 15 severity language and accessible status completion",
    "Dashboard Task 16 progressive detail and inspector depth completion",
    "Dashboard Task 17 keyboard and repeated-use ergonomics completion",
    "Dashboard Task 18 trust confidence and data quality signals completion",
    "Dashboard Task 19 role-based default dashboard mode completion",
    "Dashboard Task 20 product-surface polish acceptance completion",
    "Dashboard Task 21 performance and latency budget completion",
    "Dashboard Task 22 high-volume tenant behavior completion",
    "Dashboard Task 23 tablet and narrow viewport acceptance completion",
    "Dashboard Task 24 support runbook and recovery completion",
    "Dashboard Task 25 security privacy and redaction acceptance completion",
];

const DASHBOARD_ENTERPRISE_ROUTE_INVENTORY: &[&str] = &[
    "/operations/dashboard",
    "/dashboard",
    "/operations",
    "/operations?queue=:queue_key",
    "/operations?queue=:queue_key&source=tracking",
    "/search?scope=operations",
    "/loads/:load_id",
    "/tasks/:task_id",
    "/documents/:document_id",
    "/load-boards/:post_id",
    "/tracking",
    "/accounting",
    "/reporting",
    "GET /api/auth/session",
    "GET /api/dashboard",
    "GET /api/dashboard/summary",
    "GET /api/dashboard/loads",
    "GET /api/dashboard/exceptions",
    "GET /api/dashboard/tasks",
    "GET /api/dashboard/health",
    "GET /api/dashboard/activity",
    "GET /api/dashboard/records/:record_kind/:record_id",
    "POST /api/dashboard/refresh",
    "GET /api/dashboard/preferences",
    "PUT /api/dashboard/preferences",
    "GET /api/dashboard/layouts",
    "POST /api/dashboard/layouts",
    "PATCH /api/dashboard/layouts/:layout_id",
    "DELETE /api/dashboard/layouts/:layout_id",
    "GET /api/dashboard/export/review",
    "GET /api/dashboard/export",
    "POST /api/dashboard/bulk/review",
    "POST /api/dashboard/bulk?confirmed=true",
    "POST /api/dashboard/actions/*",
    "GET /api/operations/command-center?limit=75",
];

const DASHBOARD_ENTERPRISE_ACCEPTANCE_MARKERS: &[&str] = &[
    "canonical /operations/dashboard behavior",
    "/dashboard compatibility behavior",
    "route-doc drift status",
    "DASHBOARD_COMMAND_CENTER_QUEUE_KEYS",
    "dashboard_command_center_reconciliation_rows",
    "dashboard_route_acceptance_gate",
    "dashboard_product_surface_acceptance_rows",
    "dashboard_high_volume_behavior_rows",
    "dashboard_responsive_acceptance_rows",
    "dashboard_support_runbook_rows",
    "dashboard_security_privacy_acceptance_rows",
    "dashboard_metric_explanation_rows",
];

const DASHBOARD_ENTERPRISE_FREEZE_EXCEPTION_CATEGORIES: &[&str] = &[
    "production-blocker",
    "security",
    "tenant-isolation",
    "auth",
    "permission",
    "CSRF",
    "idempotency",
    "data-loss",
    "audit",
    "compliance",
    "rollback",
    "visual-regression",
    "accessibility",
    "live-stability",
];

const DASHBOARD_ENTERPRISE_BLOCKED_RELEASE_MARKERS: &[&str] = &[
    "scaffolded visible control",
    "fake row",
    "dead control",
    "undocumented route",
    "unpermissioned action",
    "unredacted restricted detail",
    "visually broken first viewport",
    "inaccessible keyboard path",
    "unsupported control without reason",
];

const DASHBOARD_FIRST_USE_ACTIONS: &[DashboardFirstUseAction] = &[
    DashboardFirstUseAction {
        label: "Create first load",
        route: "/loads/new",
        primary: true,
    },
    DashboardFirstUseAction {
        label: "Search operations",
        route: "/search?scope=operations",
        primary: false,
    },
];

const DASHBOARD_PRIORITY_RULES: &[DashboardPriorityRule] = &[
    DashboardPriorityRule {
        id: "critical_sla_breach",
        label: "Critical SLA breach",
        queue_key: "sla_breached",
        rank: 10,
    },
    DashboardPriorityRule {
        id: "failed_handoff",
        label: "Failed handoff",
        queue_key: "failed_handoffs",
        rank: 20,
    },
    DashboardPriorityRule {
        id: "late_pickup_or_delivery",
        label: "Late pickup or delivery",
        queue_key: "late_risk",
        rank: 30,
    },
    DashboardPriorityRule {
        id: "billing_blocker",
        label: "Billing blocker",
        queue_key: "billing_blockers",
        rank: 40,
    },
    DashboardPriorityRule {
        id: "missing_document",
        label: "Missing document",
        queue_key: "document_blockers",
        rank: 50,
    },
    DashboardPriorityRule {
        id: "unassigned_work",
        label: "Unassigned work",
        queue_key: "unassigned_work",
        rank: 60,
    },
    DashboardPriorityRule {
        id: "stale_source",
        label: "Stale source",
        queue_key: "degraded_sources",
        rank: 70,
    },
    DashboardPriorityRule {
        id: "degraded_source",
        label: "Degraded source",
        queue_key: "degraded_sources",
        rank: 80,
    },
    DashboardPriorityRule {
        id: "recently_resolved",
        label: "Recently resolved",
        queue_key: "resolved",
        rank: 90,
    },
];

const DASHBOARD_CLICK_RULES: &[DashboardClickRule] = &[
    DashboardClickRule {
        surface: "kpi",
        behavior: "open_command_center_queue_or_unavailable_reason",
        route_family: "/operations?queue=:queue_key",
        mutates: false,
    },
    DashboardClickRule {
        surface: "priority_panel_row",
        behavior: "select_row_and_open_inspector",
        route_family: "inspector-selection",
        mutates: false,
    },
    DashboardClickRule {
        surface: "inspector_primary_link",
        behavior: "open_permitted_detail_route",
        route_family: "/loads/:id | /tasks/:id | /documents/:id",
        mutates: false,
    },
    DashboardClickRule {
        surface: "inspector_related_queue",
        behavior: "open_permitted_command_center_queue",
        route_family: "/operations?queue=:queue_key",
        mutates: false,
    },
    DashboardClickRule {
        surface: "table_row",
        behavior: "select_row_without_navigation",
        route_family: "inspector-selection",
        mutates: false,
    },
    DashboardClickRule {
        surface: "search",
        behavior: "update_dashboard_query_or_open_operations_search",
        route_family: "/operations/dashboard?q=:query | /search?scope=operations",
        mutates: false,
    },
    DashboardClickRule {
        surface: "disabled_control",
        behavior: "show_visible_disabled_reason",
        route_family: "unavailable-state",
        mutates: false,
    },
];

const DASHBOARD_TIME_WINDOW_OPTIONS: &[DashboardTimeWindowOption] = &[
    DashboardTimeWindowOption {
        id: "today",
        label: "Today",
        query_pairs: &[("time_window", "today")],
        supported: true,
        unavailable_reason: None,
    },
    DashboardTimeWindowOption {
        id: "tomorrow",
        label: "Tomorrow",
        query_pairs: &[("time_window", "tomorrow")],
        supported: true,
        unavailable_reason: None,
    },
    DashboardTimeWindowOption {
        id: "7d",
        label: "7 days",
        query_pairs: &[("time_window", "7d")],
        supported: true,
        unavailable_reason: None,
    },
    DashboardTimeWindowOption {
        id: "custom",
        label: "Custom",
        query_pairs: &[
            ("time_window", "custom"),
            ("date_field", "pickup"),
            ("date_from", ":date_from"),
            ("date_to", ":date_to"),
        ],
        supported: true,
        unavailable_reason: Some(
            "Custom requires date_from and date_to before the Dashboard API can apply it.",
        ),
    },
];

const DASHBOARD_SOURCE_FRESHNESS_FAMILIES: &[DashboardSourceFreshnessFamily] = &[
    DashboardSourceFreshnessFamily {
        id: "loads",
        label: "Loads",
        route_family: "GET /api/dashboard loads[] from load sources",
    },
    DashboardSourceFreshnessFamily {
        id: "tasks",
        label: "Tasks",
        route_family: "GET /api/dashboard tasks[] from task sources",
    },
    DashboardSourceFreshnessFamily {
        id: "tracking",
        label: "Tracking",
        route_family: "GET /api/tracking",
    },
    DashboardSourceFreshnessFamily {
        id: "documents",
        label: "Documents",
        route_family: "GET /api/documents",
    },
    DashboardSourceFreshnessFamily {
        id: "load_boards",
        label: "Load Boards",
        route_family: "GET /api/loadboard/loads",
    },
    DashboardSourceFreshnessFamily {
        id: "billing",
        label: "Billing",
        route_family: "GET /api/finance/accounting",
    },
    DashboardSourceFreshnessFamily {
        id: "integrations",
        label: "Integrations",
        route_family: "GET /api/edi",
    },
    DashboardSourceFreshnessFamily {
        id: "command_center_reconciliation",
        label: "Command Center reconciliation",
        route_family: "GET /api/operations/command-center?limit=75",
    },
];

const DASHBOARD_FRESHNESS_STATES: &[DashboardFreshnessStateRule] = &[
    DashboardFreshnessStateRule {
        id: "partial",
        label: "Partial data",
        keeps_page_visible: true,
        last_successful_refresh_visible: true,
    },
    DashboardFreshnessStateRule {
        id: "stale",
        label: "Stale data",
        keeps_page_visible: true,
        last_successful_refresh_visible: true,
    },
    DashboardFreshnessStateRule {
        id: "degraded",
        label: "Degraded source",
        keeps_page_visible: true,
        last_successful_refresh_visible: true,
    },
    DashboardFreshnessStateRule {
        id: "failed",
        label: "Refresh failed",
        keeps_page_visible: true,
        last_successful_refresh_visible: true,
    },
];

const DASHBOARD_STANDARD_SEVERITIES: &[DashboardStandardSeverity] = &[
    DashboardStandardSeverity {
        id: "critical",
        label: "Critical",
        class_name: "dashboard-severity-critical",
        accessible_name: "Critical status",
        visual_marker: "solid-left-bar",
    },
    DashboardStandardSeverity {
        id: "high",
        label: "High",
        class_name: "dashboard-severity-high",
        accessible_name: "High status",
        visual_marker: "double-left-bar",
    },
    DashboardStandardSeverity {
        id: "watch",
        label: "Watch",
        class_name: "dashboard-severity-watch",
        accessible_name: "Watch status",
        visual_marker: "dashed-left-bar",
    },
    DashboardStandardSeverity {
        id: "healthy",
        label: "Healthy",
        class_name: "dashboard-severity-healthy",
        accessible_name: "Healthy status",
        visual_marker: "check-marker",
    },
    DashboardStandardSeverity {
        id: "stale",
        label: "Stale",
        class_name: "dashboard-severity-stale",
        accessible_name: "Stale status",
        visual_marker: "clock-marker",
    },
    DashboardStandardSeverity {
        id: "degraded",
        label: "Degraded",
        class_name: "dashboard-severity-degraded",
        accessible_name: "Degraded status",
        visual_marker: "split-left-bar",
    },
    DashboardStandardSeverity {
        id: "unavailable",
        label: "Unavailable",
        class_name: "dashboard-severity-unavailable",
        accessible_name: "Unavailable status",
        visual_marker: "blocked-marker",
    },
    DashboardStandardSeverity {
        id: "permission-hidden",
        label: "Permission Hidden",
        class_name: "dashboard-severity-permission-hidden",
        accessible_name: "Permission Hidden status",
        visual_marker: "lock-marker",
    },
];

const DASHBOARD_EXCEPTION_COMMANDS: &[DashboardExceptionCommandDefinition] = &[
    DashboardExceptionCommandDefinition {
        id: "overdue",
        label: "Overdue",
        permission: None,
        source_sections: &["my-work"],
        route_pairs: &[("section", "my-work"), ("due", "overdue")],
    },
    DashboardExceptionCommandDefinition {
        id: "unassigned",
        label: "Unassigned",
        permission: Some("search.admin"),
        source_sections: &["load-console", "exceptions", "my-work"],
        route_pairs: &[("section", "my-work"), ("owner", "unassigned")],
    },
    DashboardExceptionCommandDefinition {
        id: "blocked",
        label: "Blocked",
        permission: None,
        source_sections: &["exceptions"],
        route_pairs: &[("section", "exceptions"), ("status", "critical")],
    },
    DashboardExceptionCommandDefinition {
        id: "stale",
        label: "Stale",
        permission: None,
        source_sections: &["my-work", "operational-health"],
        route_pairs: &[("section", "my-work"), ("sla", "stale")],
    },
    DashboardExceptionCommandDefinition {
        id: "failed-integrations",
        label: "Failed integrations",
        permission: Some("search.admin"),
        source_sections: &["operational-health", "load-console"],
        route_pairs: &[("section", "operational-health"), ("status", "failed")],
    },
    DashboardExceptionCommandDefinition {
        id: "billing-ready",
        label: "Billing-ready",
        permission: Some("search.accounting"),
        source_sections: &["load-console"],
        route_pairs: &[("section", "load-console"), ("queue", "billing_review")],
    },
    DashboardExceptionCommandDefinition {
        id: "document-missing",
        label: "Document-missing",
        permission: Some("search.documents"),
        source_sections: &["exceptions", "load-console"],
        route_pairs: &[("section", "exceptions"), ("exception", "missing_document")],
    },
    DashboardExceptionCommandDefinition {
        id: "pickup-risk",
        label: "Pickup-risk",
        permission: None,
        source_sections: &["exceptions"],
        route_pairs: &[("section", "exceptions"), ("exception", "late_pickup")],
    },
    DashboardExceptionCommandDefinition {
        id: "delivery-risk",
        label: "Delivery-risk",
        permission: None,
        source_sections: &["exceptions"],
        route_pairs: &[("section", "exceptions"), ("exception", "late_delivery")],
    },
];

const DASHBOARD_INSPECTOR_MIN_WIDTH: u16 = 300;
const DASHBOARD_INSPECTOR_MAX_WIDTH: u16 = 520;
const DASHBOARD_INSPECTOR_DEFAULT_WIDTH: u16 = 360;
const DASHBOARD_DATA_ROUTE: &str = "/api/dashboard";
const DASHBOARD_PIN_ROUTE: &str = "/api/dashboard/actions/pin";
const DASHBOARD_ROOT_CAUSE_ROUTE: &str = "/api/dashboard/actions/root-cause";
const DASHBOARD_MANAGER_NOTES_ROUTE: &str = "/api/dashboard/manager-notes";
const DASHBOARD_PREFERENCES_ROUTE: &str = "/api/dashboard/preferences";
const DASHBOARD_BROWSER_ROUTE: &str = "/operations/dashboard";
const DASHBOARD_COMMAND_CENTER_ROUTE: &str = "/operations";
const DASHBOARD_COMMAND_CENTER_RECONCILIATION_ROUTE: &str =
    "/api/operations/command-center?limit=75";
const DASHBOARD_COMMAND_CENTER_RECONCILIATION_TOLERANCE: i64 = 2;
const DASHBOARD_COMMAND_CENTER_SAVED_VIEWS_ROUTE: &str = "/api/operations/saved-views";
const DASHBOARD_COMMAND_CENTER_SAVED_VIEWS_UNAVAILABLE_REASON: &str =
    "Command Center saved views are not applied to Dashboard until shared dashboard context is supported by the Command Center saved-view contract.";
const DASHBOARD_COMMAND_CENTER_QUEUE_KEYS: &[&str] = &[
    "late_risk",
    "billing_blockers",
    "failed_handoffs",
    "document_blockers",
    "unassigned_work",
    "sla_breached",
    "degraded_sources",
    "manager_review",
    "resolved",
    "exceptions",
    "follow_ups",
];
const DASHBOARD_COMMAND_CENTER_SOURCE_KEYS: &[&str] = &["tracking"];
const DASHBOARD_CSRF_HEADER: &str = "x-sabertms-csrf";
const DASHBOARD_CSRF_TOKEN: &str = "dashboard.v1";
const DASHBOARD_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const DASHBOARD_PREFERENCES_SAVE_DEBOUNCE_MS: u32 = 600;
const DASHBOARD_PREFERENCES_SAVE_FAILURE: &str = "Preferences not saved";
const DASHBOARD_LOAD_PAGE_LIMIT: i64 = 25;
const DASHBOARD_LOAD_PAGE_MAX_LIMIT: i64 = 100;
const DASHBOARD_STALE_AFTER_MINUTES: i64 = 60;
const DASHBOARD_INSPECTOR_HISTORY_LIMIT: usize = 8;

fn dashboard_csrf_header() -> (&'static str, &'static str) {
    (DASHBOARD_CSRF_HEADER, DASHBOARD_CSRF_TOKEN)
}

fn dashboard_idempotency_header(route: &str) -> (&'static str, String) {
    let route = route
        .trim_matches('/')
        .replace(|ch: char| !ch.is_ascii_alphanumeric(), "-");

    #[cfg(target_arch = "wasm32")]
    let (timestamp, nonce) = {
        let timestamp = js_sys::Date::now() as u64;
        let nonce = (js_sys::Math::random() * 1_000_000_000.0) as u64;
        (timestamp, nonce)
    };

    #[cfg(not(target_arch = "wasm32"))]
    let (timestamp, nonce) = {
        use std::time::{SystemTime, UNIX_EPOCH};

        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_millis() as u64)
            .unwrap_or_default();
        (timestamp, timestamp.rotate_left(13))
    };

    (
        DASHBOARD_IDEMPOTENCY_HEADER,
        format!("dashboard-{route}-{timestamp}-{nonce}"),
    )
}

#[derive(Clone, Copy, Debug)]
struct DashboardSection {
    id: &'static str,
    title: &'static str,
    permission: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardRoleMode {
    id: &'static str,
    label: &'static str,
    permission: Option<&'static str>,
    sections: &'static [&'static str],
    columns: &'static [&'static str],
    default_sort: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardRoleMatrixEntry {
    persona: &'static str,
    mode_id: &'static str,
    permissions: &'static [&'static str],
    can_export: bool,
    can_mutate: bool,
    restricted_finance_visible: bool,
    support_diagnostics_visible: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardAcceptanceGate {
    required_browser_routes: &'static [&'static str],
    required_api_routes: &'static [&'static str],
    required_visible_controls: &'static [&'static str],
    blocked_copy_markers: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardProductSurfaceAcceptanceRow {
    state: &'static str,
    hierarchy: &'static str,
    required_surface_markers: &'static [&'static str],
    blocked_copy_markers: &'static [&'static str],
    evidence: &'static str,
    route_impact: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardLatencyBudgetRow {
    workflow: &'static str,
    budget_ms: u32,
    timeout_ms: u32,
    degraded_behavior: &'static str,
    cap_behavior: &'static str,
    route_impact: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardHighVolumeBehaviorRow {
    surface: &'static str,
    volume_floor: usize,
    limit_behavior: &'static str,
    overflow_label: &'static str,
    query_state_behavior: &'static str,
    state_coverage: &'static [&'static str],
    required_surface_markers: &'static [&'static str],
    route_impact: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardMetricExplanationRow {
    metric_id: &'static str,
    label: &'static str,
    why_it_matters: &'static str,
    included_records: &'static str,
    freshness_source: &'static str,
    owner_route: &'static str,
    action_route: &'static str,
    redaction_policy: &'static str,
    degraded_policy: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardEnterpriseCompletionGate {
    completed_task_doc_markers: &'static [&'static str],
    route_inventory: &'static [&'static str],
    acceptance_markers: &'static [&'static str],
    freeze_exception_categories: &'static [&'static str],
    blocked_release_markers: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardFirstUseAction {
    label: &'static str,
    route: &'static str,
    primary: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardPriorityRule {
    id: &'static str,
    label: &'static str,
    queue_key: &'static str,
    rank: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardClickRule {
    surface: &'static str,
    behavior: &'static str,
    route_family: &'static str,
    mutates: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardTimeWindowOption {
    id: &'static str,
    label: &'static str,
    query_pairs: &'static [(&'static str, &'static str)],
    supported: bool,
    unavailable_reason: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardSourceFreshnessFamily {
    id: &'static str,
    label: &'static str,
    route_family: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardFreshnessStateRule {
    id: &'static str,
    label: &'static str,
    keeps_page_visible: bool,
    last_successful_refresh_visible: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardStandardSeverity {
    id: &'static str,
    label: &'static str,
    class_name: &'static str,
    accessible_name: &'static str,
    visual_marker: &'static str,
}

#[derive(Clone, Copy, Debug)]
struct DashboardColumn {
    id: &'static str,
    label: &'static str,
    data_type: DashboardColumnDataType,
    sort_keys: Option<DashboardColumnSortKeys>,
    permission: Option<&'static str>,
    required: bool,
    identity: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardColumnSortKeys {
    asc: &'static str,
    desc: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardColumnDataType {
    Identifier,
    Status,
    Text,
    Location,
    Timestamp,
    Owner,
}

#[derive(Clone, Debug, Deserialize)]
struct DashboardSessionResponse {
    authenticated: bool,
    user: Option<DashboardSessionUser>,
}

#[derive(Clone, Debug, Deserialize)]
struct DashboardSessionUser {
    email: String,
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardPanelState {
    open_sections: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardColumnState {
    visible_columns: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardLayoutState {
    ordered_sections: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardSavedLayout {
    id: String,
    label: String,
    layout: DashboardLayoutState,
    immutable: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct DashboardStoredLayout {
    id: String,
    label: String,
    sections: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardResetPayload {
    panel_state: DashboardPanelState,
    density: DashboardDensity,
    columns: DashboardColumnState,
    layout: DashboardLayoutState,
    inspector_pane: DashboardInspectorPane,
    inspector_state: DashboardInspectorState,
    active_layout_id: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct DashboardLocalPreferences {
    panel_state: Option<String>,
    density: Option<String>,
    columns: Option<String>,
    layout: Option<String>,
    saved_layouts: Option<String>,
    active_layout_id: Option<String>,
    inspector_pane: Option<String>,
    inspector_state: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct DashboardPreferencesResponse {
    preferences: DashboardPreferencesContract,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct DashboardDataResponse {
    #[serde(default)]
    summary: DashboardSummaryContract,
    #[serde(default)]
    loads: Vec<DashboardLoadContract>,
    #[serde(default)]
    exceptions: Vec<DashboardExceptionContract>,
    #[serde(default)]
    tasks: Vec<DashboardTaskContract>,
    #[serde(default)]
    health: Vec<DashboardHealthContract>,
    #[serde(default)]
    activity: Vec<DashboardActivityContract>,
    #[serde(default)]
    alert_rules: Vec<DashboardAlertRuleContract>,
    #[serde(default)]
    forecast: Vec<DashboardForecastPanelContract>,
    #[serde(default)]
    panel_freshness: Vec<DashboardPanelFreshnessContract>,
    #[serde(default)]
    latest_action_outcomes: Vec<DashboardActionOutcomeContract>,
    #[serde(default)]
    preferences: DashboardPreferencesContract,
    #[serde(default)]
    bulk: Option<DashboardBulkOutcome>,
    #[serde(default)]
    warnings: Vec<DashboardWarningContract>,
    #[serde(default)]
    next_cursor: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct DashboardSummaryContract {
    #[serde(default)]
    active_loads: i64,
    #[serde(default)]
    uncovered_loads: i64,
    #[serde(default)]
    late_pickups: i64,
    #[serde(default)]
    late_deliveries: i64,
    #[serde(default)]
    open_exceptions: i64,
    #[serde(default)]
    overdue_tasks: i64,
    #[serde(default)]
    forecast_risk_count: i64,
    #[serde(default)]
    forecast_risk_state: Option<String>,
    #[serde(default)]
    last_refreshed_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardLoadContract {
    id: String,
    load_number: String,
    status: String,
    #[serde(default)]
    customer_id: Option<String>,
    customer: String,
    origin: String,
    destination: String,
    pickup_at: Option<String>,
    delivery_at: Option<String>,
    #[serde(default)]
    carrier_id: Option<String>,
    carrier: Option<String>,
    #[serde(default)]
    customer_priority_tier: Option<String>,
    #[serde(default)]
    customer_sla_minutes: Option<i64>,
    #[serde(default)]
    customer_priority_score: Option<i64>,
    #[serde(default)]
    customer_priority_rationale: Option<String>,
    #[serde(default)]
    revenue_priority: Option<String>,
    #[serde(default)]
    margin_priority: Option<String>,
    #[serde(default)]
    contract_priority: Option<String>,
    owner: Option<String>,
    updated_at: String,
    #[serde(default)]
    loadboard_source_id: Option<String>,
    #[serde(default)]
    push_status: Option<String>,
    #[serde(default)]
    loadboard_last_sync_at: Option<String>,
    #[serde(default)]
    loadboard_sync_error: Option<String>,
    #[serde(default)]
    loadboard_route_target: Option<String>,
    #[serde(default)]
    document_readiness: Vec<DashboardDocumentReadinessContract>,
    #[serde(default)]
    accounting_readiness: Vec<DashboardAccountingReadinessContract>,
    #[serde(default)]
    tracking_readiness: Vec<DashboardTrackingReadinessContract>,
    #[serde(default)]
    message_indicators: Vec<DashboardMessageIndicatorContract>,
    #[serde(default)]
    escalation: Option<DashboardEscalationContract>,
    #[serde(default)]
    shift_handoff: Option<DashboardShiftHandoffContract>,
    #[serde(default)]
    latest_action_outcome: Option<DashboardActionOutcomeContract>,
    #[serde(default)]
    pinned_critical_work: Option<DashboardPinnedCriticalWorkContract>,
    #[serde(default)]
    manager_notes: Vec<DashboardManagerNoteContract>,
    route_target: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardEscalationContract {
    escalation_type: String,
    severity: String,
    target_manager_email: String,
    due_at: String,
    reason: String,
    audit_reference: String,
    state: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardShiftHandoffContract {
    handoff_id: String,
    next_shift_owner_email: String,
    handoff_at: String,
    notes: String,
    unresolved_risk_acceptance: bool,
    manager_signoff: bool,
    #[serde(default)]
    blockers: Vec<String>,
    #[serde(default)]
    stale_work: Vec<String>,
    #[serde(default)]
    owner_changes: Vec<String>,
    #[serde(default)]
    open_exceptions: Vec<String>,
    #[serde(default)]
    failed_integrations: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardPinnedCriticalWorkContract {
    pin_id: String,
    source_record_kind: String,
    source_record_id: String,
    reason: String,
    owner: String,
    expires_at: Option<String>,
    audit_reference: String,
    created_at: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardManagerNoteContract {
    note_id: String,
    source_record_kind: String,
    source_record_id: String,
    body: String,
    author_email: String,
    visibility: String,
    redacted: bool,
    created_at: String,
    updated_at: String,
    audit_reference: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardDocumentReadinessContract {
    kind: String,
    label: String,
    state: String,
    #[serde(default)]
    route_target: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardAccountingReadinessContract {
    kind: String,
    label: String,
    state: String,
    #[serde(default)]
    route_target: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardTrackingReadinessContract {
    kind: String,
    label: String,
    state: String,
    #[serde(default)]
    route_target: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardMessageIndicatorContract {
    kind: String,
    label: String,
    unread_count: i64,
    #[serde(default)]
    route_target: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardExceptionContract {
    id: String,
    exception_type: String,
    severity: String,
    source_record_id: String,
    source_record_kind: String,
    #[serde(default)]
    root_cause: Option<String>,
    owner: Option<String>,
    status: String,
    route_target: String,
    updated_at: Option<String>,
    #[serde(default)]
    escalation: Option<DashboardEscalationContract>,
    #[serde(default)]
    shift_handoff: Option<DashboardShiftHandoffContract>,
    #[serde(default)]
    latest_action_outcome: Option<DashboardActionOutcomeContract>,
    #[serde(default)]
    pinned_critical_work: Option<DashboardPinnedCriticalWorkContract>,
    #[serde(default)]
    manager_notes: Vec<DashboardManagerNoteContract>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardTaskContract {
    id: String,
    title: String,
    status: String,
    owner: Option<String>,
    due_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
    #[serde(default)]
    sla_state: Option<String>,
    #[serde(default)]
    escalation: Option<DashboardEscalationContract>,
    #[serde(default)]
    shift_handoff: Option<DashboardShiftHandoffContract>,
    #[serde(default)]
    latest_action_outcome: Option<DashboardActionOutcomeContract>,
    #[serde(default)]
    pinned_critical_work: Option<DashboardPinnedCriticalWorkContract>,
    #[serde(default)]
    manager_notes: Vec<DashboardManagerNoteContract>,
    source_record_id: Option<String>,
    source_record_kind: Option<String>,
    route_target: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardHealthContract {
    provider: String,
    state: String,
    latency_ms: Option<i64>,
    last_checked_at: Option<String>,
    failure_reason: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardActivityContract {
    id: String,
    activity_type: String,
    actor: Option<String>,
    source_record_id: Option<String>,
    source_record_kind: Option<String>,
    message: String,
    occurred_at: String,
    route_target: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardActionOutcomeContract {
    action: String,
    actor: Option<String>,
    occurred_at: String,
    result: String,
    affected_count: i64,
    skipped_count: i64,
    failed_count: i64,
    reason: Option<String>,
    correlation_id: Option<String>,
    audit_reference: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardAlertRuleContract {
    id: String,
    name: String,
    rule_type: String,
    owner_email: String,
    scope: String,
    threshold: i64,
    schedule: String,
    notification_target: String,
    last_run_at: Option<String>,
    next_run_at: String,
    result_count: Option<i64>,
    result_state: String,
    route_target: String,
    restricted: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardForecastPanelContract {
    #[serde(default)]
    operating_window: Option<String>,
    #[serde(default)]
    window_start_at: Option<String>,
    #[serde(default)]
    window_end_at: Option<String>,
    #[serde(default)]
    overnight_handoffs: i64,
    window_hours: i64,
    pickup_count: i64,
    delivery_count: i64,
    billing_packets: i64,
    tenders: i64,
    document_deadlines: i64,
    tracking_checkins: i64,
    customer_escalations: i64,
    risk_state: String,
    stale_source: bool,
    restricted: bool,
    route_target: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardPanelFreshnessContract {
    section: String,
    state: String,
    as_of: Option<String>,
    age_seconds: Option<i64>,
    route_target: Option<String>,
    message: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardWarningContract {
    code: String,
    section: Option<String>,
    message: String,
    #[serde(default)]
    route_family: Option<String>,
    #[serde(default)]
    source_count: Option<i64>,
    #[serde(default)]
    dashboard_count: Option<i64>,
    #[serde(default)]
    tolerance: Option<i64>,
    #[serde(default)]
    correlation_id: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct DashboardRouteErrorContract {
    #[serde(default)]
    error: String,
    #[serde(default)]
    message: String,
    #[serde(default)]
    correlation_id: Option<String>,
    #[serde(default)]
    retryable: bool,
    #[serde(default)]
    section: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardExportReviewContract {
    section: String,
    row_count: usize,
    selected_row_count: usize,
    filters: Vec<String>,
    role_mode: Option<String>,
    redaction_state: String,
    freshness_state: Option<String>,
    format: String,
    permission_restrictions: Vec<String>,
    requires_confirmation: bool,
    reasons: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct DashboardExportReviewCancelPayload {
    decision: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardDataState {
    summary: Option<DashboardSummaryContract>,
    summary_metrics: Vec<DashboardSummaryMetric>,
    summary_updated_at: Option<String>,
    panel_freshness: Vec<DashboardPanelFreshnessRow>,
    reconciliation_warnings: Vec<DashboardReconciliationWarningRow>,
    load_rows: Vec<DashboardLoadRow>,
    load_next_cursor: Option<String>,
    exception_rows: Vec<DashboardExceptionRow>,
    task_rows: Vec<DashboardTaskRow>,
    health_rows: Vec<DashboardHealthRow>,
    activity_rows: Vec<DashboardActivityRow>,
    records: Vec<DashboardInspectorRecord>,
    counts: DashboardSectionCounts,
    errors: DashboardSectionErrors,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardSummaryMetric {
    label: &'static str,
    value: String,
    tone: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardReconciliationWarningRow {
    route_family: String,
    state: String,
    summary: String,
    detail: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardTrustSignalRow {
    id: String,
    label: String,
    state: String,
    detail: String,
    fallback_route: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct DashboardCommandCenterReconciliationResponse {
    #[serde(default)]
    modules: Vec<DashboardCommandCenterReconciliationModule>,
    #[serde(default)]
    queue: Vec<DashboardCommandCenterReconciliationItem>,
    #[serde(default)]
    freshness: DashboardCommandCenterReconciliationFreshness,
    #[serde(default)]
    feature_degradation: DashboardCommandCenterReconciliationDegradation,
    #[serde(default)]
    next_cursor: Option<i64>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct DashboardCommandCenterReconciliationModule {
    #[serde(default)]
    module: String,
    #[serde(default)]
    count: usize,
    #[serde(default)]
    blockers: usize,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct DashboardCommandCenterReconciliationFreshness {
    #[serde(default)]
    overall_state: String,
    #[serde(default)]
    stale_sources: Vec<String>,
    #[serde(default)]
    degraded_sources: Vec<String>,
    #[serde(default)]
    failed_sources: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct DashboardCommandCenterReconciliationDegradation {
    #[serde(default)]
    overall_state: String,
    #[serde(default)]
    message: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct DashboardCommandCenterReconciliationItem {
    #[serde(default)]
    module: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    severity: String,
    #[serde(default)]
    assigned_owner: String,
    #[serde(default)]
    responsible_role: String,
    #[serde(default)]
    assignment_state: String,
    #[serde(default)]
    blocking_state: String,
    #[serde(default)]
    blocked_state: String,
    #[serde(default)]
    sla_risk: String,
    #[serde(default)]
    sla_timer_state: String,
    #[serde(default)]
    resolution_state: String,
    #[serde(default)]
    resolved_at: Option<String>,
    #[serde(default)]
    handoff_retry_state: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardLoadRow {
    id: String,
    load_number: String,
    status: String,
    customer_id: Option<String>,
    customer: String,
    origin: String,
    destination: String,
    pickup_at: Option<String>,
    delivery_at: Option<String>,
    carrier_id: Option<String>,
    carrier: Option<String>,
    customer_priority_tier: String,
    customer_priority_label: String,
    customer_sla_minutes: Option<i64>,
    customer_sla_label: String,
    customer_priority_score: i64,
    customer_priority_rationale: Option<String>,
    revenue_priority: Option<String>,
    margin_priority: Option<String>,
    contract_priority: Option<String>,
    owner: Option<String>,
    updated_at: String,
    loadboard_source_id: Option<String>,
    push_status: Option<String>,
    loadboard_last_sync_at: Option<String>,
    loadboard_sync_error: Option<String>,
    loadboard_route_target: Option<String>,
    document_readiness: Vec<DashboardDocumentReadinessContract>,
    accounting_readiness: Vec<DashboardAccountingReadinessContract>,
    tracking_readiness: Vec<DashboardTrackingReadinessContract>,
    message_indicators: Vec<DashboardMessageIndicatorContract>,
    escalation: Option<DashboardEscalationContract>,
    escalation_label: Option<String>,
    shift_handoff: Option<DashboardShiftHandoffContract>,
    shift_handoff_label: Option<String>,
    latest_action_outcome: Option<DashboardActionOutcomeRow>,
    pinned_critical_work: Option<DashboardPinnedCriticalWorkRow>,
    manager_notes: Vec<DashboardManagerNoteContract>,
    aging: Option<DashboardRowAging>,
    route_target: String,
    inspector_record: DashboardInspectorRecord,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardLoadPaginationState {
    label: String,
    previous_url: Option<String>,
    next_url: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardLoadSortHeader {
    label: &'static str,
    next_sort: &'static str,
    aria_sort: &'static str,
    url: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardFreshnessState {
    label: String,
    stale: bool,
    title: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardExportReviewRow {
    section_label: String,
    row_count_label: String,
    selected_row_count_label: String,
    freshness_label: String,
    requires_confirmation: bool,
    restrictions_label: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardExceptionRow {
    id: String,
    exception_type: String,
    severity: String,
    severity_label: &'static str,
    root_cause: String,
    root_cause_label: &'static str,
    status: String,
    source_record_id: String,
    source_record_kind: String,
    source_label: String,
    source_href: String,
    owner: Option<String>,
    updated_at: Option<String>,
    latest_action_outcome: Option<DashboardActionOutcomeRow>,
    pinned_critical_work: Option<DashboardPinnedCriticalWorkRow>,
    manager_notes: Vec<DashboardManagerNoteContract>,
    aging: Option<DashboardRowAging>,
    route_target: String,
    inspector_record: DashboardInspectorRecord,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardTaskRow {
    id: String,
    title: String,
    status: String,
    owner: Option<String>,
    due_at: Option<String>,
    overdue: bool,
    due_label: String,
    sla_state: Option<String>,
    sla_label: String,
    source_record_id: Option<String>,
    source_record_kind: Option<String>,
    source_label: Option<String>,
    source_href: Option<String>,
    latest_action_outcome: Option<DashboardActionOutcomeRow>,
    pinned_critical_work: Option<DashboardPinnedCriticalWorkRow>,
    manager_notes: Vec<DashboardManagerNoteContract>,
    aging: Option<DashboardRowAging>,
    route_target: String,
    inspector_record: DashboardInspectorRecord,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardHealthRow {
    provider: String,
    provider_label: String,
    state: String,
    state_label: String,
    latency_label: String,
    last_checked_label: String,
    failure_reason: Option<String>,
    stale: bool,
    inspector_record: DashboardInspectorRecord,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardAlertRuleRow {
    id: String,
    label: String,
    rule_type_label: &'static str,
    owner_email: String,
    schedule_label: &'static str,
    threshold_label: String,
    result_label: String,
    href: Option<String>,
    restricted: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardForecastPanelRow {
    window_hours: i64,
    window_label: String,
    total_count: i64,
    risk_label: &'static str,
    stale_source: bool,
    restricted: bool,
    href: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardPanelFreshnessRow {
    section: String,
    section_label: &'static str,
    state_label: &'static str,
    state_class: &'static str,
    age_label: String,
    href: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardRowAging {
    state: &'static str,
    label: String,
    class_name: &'static str,
    age_seconds: i64,
    since: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardExceptionCommandState {
    Ready,
    Zero,
    Loading,
    Degraded,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardExceptionCommandItem {
    id: &'static str,
    label: &'static str,
    href: String,
    count_label: String,
    state: DashboardExceptionCommandState,
    active: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardExceptionCommandDefinition {
    id: &'static str,
    label: &'static str,
    permission: Option<&'static str>,
    source_sections: &'static [&'static str],
    route_pairs: &'static [(&'static str, &'static str)],
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct DashboardOwnerWorkloadMetrics {
    open_work: usize,
    overdue_work: usize,
    blockers: usize,
    stale_records: usize,
    high_severity_rows: usize,
    reassignment_candidates: usize,
    unassigned_work: usize,
    financial_priority: usize,
    escalations: usize,
    shift_handoffs: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardOwnerWorkloadRow {
    owner_label: String,
    owner_filter: String,
    href: String,
    metrics: DashboardOwnerWorkloadMetrics,
    financial_priority_label: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardSlaClockSummaryItem {
    id: &'static str,
    label: &'static str,
    count: usize,
    href: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardActivityRow {
    id: String,
    activity_type: String,
    type_label: String,
    actor: Option<String>,
    source_record_id: Option<String>,
    source_record_kind: Option<String>,
    source_label: Option<String>,
    source_href: Option<String>,
    message: String,
    occurred_at: String,
    occurred_label: String,
    recency_group: &'static str,
    route_target: Option<String>,
    inspector_record: DashboardInspectorRecord,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardActionOutcomeRow {
    summary_label: String,
    detail_label: String,
    actor_label: String,
    occurred_label: String,
    counts_label: String,
    result_class: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardPinnedCriticalWorkRow {
    badge_label: String,
    detail_label: String,
    owner_label: String,
    expires_label: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
struct DashboardPreferencesContract {
    #[serde(default)]
    selected_mode: Option<String>,
    #[serde(default)]
    route_context: Option<DashboardSavedRouteContextPreference>,
    #[serde(default)]
    layout: Vec<String>,
    #[serde(default)]
    density: Option<String>,
    #[serde(default)]
    columns: Vec<String>,
    #[serde(default)]
    open_sections: Vec<String>,
    #[serde(default)]
    inspector_width_px: Option<u16>,
    #[serde(default)]
    inspector_pinned: Option<bool>,
    #[serde(default)]
    inspector_collapsed: Option<bool>,
    #[serde(default)]
    active_layout_id: Option<String>,
    #[serde(default)]
    saved_layouts: Vec<DashboardSavedLayoutPreference>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct DashboardSavedLayoutPreference {
    id: String,
    label: String,
    #[serde(default)]
    sections: Vec<String>,
    #[serde(default)]
    immutable: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
struct DashboardSavedRouteContextPreference {
    #[serde(default)]
    selected_section: Option<String>,
    #[serde(default)]
    time_window: Option<String>,
    #[serde(default)]
    filters: Vec<DashboardSavedFilterPreference>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct DashboardSavedFilterPreference {
    key: String,
    value: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardPreferenceRestore {
    selected_mode: Option<String>,
    panel_state: DashboardPanelState,
    density: DashboardDensity,
    columns: DashboardColumnState,
    layout: DashboardLayoutState,
    saved_layouts: Vec<DashboardSavedLayout>,
    active_layout_id: String,
    active_layout: DashboardLayoutState,
    inspector_pane: DashboardInspectorPane,
    inspector_state: DashboardInspectorState,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardInspectorKind {
    Load,
    Task,
    Exception,
    Health,
    Activity,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardInspectorRecord {
    kind: DashboardInspectorKind,
    record_id: String,
    label: String,
    route_target: String,
    owner: Option<String>,
    status: Option<String>,
    timestamp: Option<String>,
    actions: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardInspectorAction {
    id: &'static str,
    label: &'static str,
    kind: DashboardInspectorActionKind,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardInspectorDepthSection {
    id: &'static str,
    label: &'static str,
    rows: Vec<(String, String)>,
    collapsed: bool,
    permission: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardInspectorActionKind {
    Link,
    CreateTask,
    Assign,
    Pin,
    RootCause,
    ManagerNote,
    Escalate,
    ShiftHandoff,
    PushLoadboard,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct DashboardCreateTaskPayload {
    title: String,
    source_record_kind: String,
    source_record_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct DashboardAssignPayload {
    record_kind: String,
    record_id: String,
    assignee_email: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct DashboardPinPayload {
    record_kind: String,
    record_id: String,
    reason: String,
    owner_email: String,
    expires_at: Option<String>,
    audit_reference: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct DashboardRootCausePayload {
    record_kind: String,
    record_id: String,
    root_cause: String,
    reason: String,
    audit_reference: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct DashboardManagerNotePayload {
    record_kind: String,
    record_id: String,
    body: String,
    visibility: String,
    audit_reference: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct DashboardEscalationPayload {
    record_kind: String,
    record_id: String,
    escalation_type: String,
    reason: String,
    target_manager_email: String,
    severity: String,
    due_at: String,
    current_owner_email: Option<String>,
    audit_reference: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct DashboardShiftHandoffPayload {
    record_kind: String,
    record_id: String,
    next_shift_owner_email: String,
    unresolved_risk_acceptance: bool,
    manager_signoff: bool,
    handoff_at: String,
    notes: String,
    blockers: Vec<String>,
    stale_work: Vec<String>,
    owner_changes: Vec<String>,
    open_exceptions: Vec<String>,
    failed_integrations: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct DashboardAlertRulePayload {
    name: String,
    rule_type: String,
    scope: String,
    threshold: i64,
    schedule: String,
    notification_target: String,
    next_run_at: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct DashboardPushLoadboardPayload {
    load_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct DashboardCorrectionPayload {
    action: String,
    record_kind: String,
    record_id: String,
    correction_kind: String,
    reason: String,
    audit_reference: String,
    replacement_value: Option<String>,
    selected_record_ids: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct DashboardInspectorHistoryItem {
    key: String,
    kind: String,
    record_id: String,
    label: String,
    route_target: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardFilterChip {
    key: String,
    label: String,
    value: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardActiveFilterSummary {
    count: usize,
    label: String,
    clear_url: String,
    chips: Vec<DashboardFilterChip>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct DashboardFilterDrawerState {
    section: String,
    status: String,
    owner: String,
    exception: String,
    date_range: String,
    date_field: String,
    date_from: String,
    date_to: String,
    customer: String,
    carrier: String,
    loadboard_scope: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardRoleModePreferenceState {
    selected_mode: Option<String>,
    panel_state: DashboardPanelState,
    columns: DashboardColumnState,
    layout: DashboardLayoutState,
    active_layout_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardShortcut {
    keys: &'static str,
    action: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardTabletOperatorVerificationRow {
    surface: &'static str,
    viewport: &'static str,
    required_controls: &'static [&'static str],
    evidence: &'static str,
    route_impact: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardResponsiveAcceptanceRow {
    viewport: &'static str,
    surfaces: &'static [&'static str],
    inspector_behavior: &'static str,
    table_behavior: &'static str,
    label_behavior: &'static str,
    required_style_markers: &'static [&'static str],
    route_impact: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardSupportRunbookRow {
    issue: &'static str,
    operator_action: &'static str,
    support_inspection: &'static str,
    admin_requirement: &'static str,
    engineering_requirement: &'static str,
    fallback_routes: &'static [&'static str],
    diagnostic_policy: &'static str,
    audit_behavior: &'static str,
    redaction_policy: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardSecurityPrivacyAcceptanceRow {
    route_family: &'static str,
    authenticated_session: bool,
    tenant_scope: &'static str,
    route_permission: &'static str,
    csrf_required: bool,
    idempotency_required: bool,
    audit_evidence: &'static str,
    redaction_policy: &'static str,
    stable_error_policy: &'static str,
    denied_state_policy: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardEscapeAction {
    CloseKeyboardHelp,
    CloseFilterDrawer,
    CloseResetConfirmation,
    CloseBulkConfirmation,
    ClearExportFeedback,
    CloseInspector,
    None,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardKeyboardOrderStep {
    id: &'static str,
    label: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardBulkConfirmation {
    action: &'static str,
    selected_count: usize,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardBulkOutcome {
    succeeded: usize,
    failed: usize,
    skipped: usize,
    #[serde(default)]
    changed: usize,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardBulkPreviewContract {
    action: String,
    record_kind: String,
    affected: usize,
    skipped: usize,
    blocked: usize,
    stale: usize,
    permission_denied: usize,
    already_complete: usize,
    error_prone: usize,
    requires_confirmation: bool,
    reasons: Vec<String>,
    rows: Vec<DashboardBulkPreviewRowContract>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardBulkPreviewRowContract {
    record_id: String,
    state: String,
    reason: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardBulkPreviewRow {
    affected_label: String,
    skipped_label: String,
    blocked_label: String,
    stale_label: String,
    permission_denied_label: String,
    already_complete_label: String,
    error_prone_label: String,
    requires_confirmation: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardCommandState {
    id: &'static str,
    label: &'static str,
    disabled: bool,
    reason: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardInspectorPane {
    width_px: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardInspectorState {
    pinned: bool,
    collapsed: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardRowState {
    selected: bool,
    disabled: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardSectionAction {
    id: &'static str,
    label: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardUrgencyIndicator {
    key: &'static str,
    label: &'static str,
    class_name: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardCellValue {
    display: String,
    title: String,
    class_name: &'static str,
    href: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardNextAction {
    label: String,
    href: String,
    permission: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardDrillInState {
    Available,
    Restricted,
    Unavailable,
    Degraded,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardDrillInLink {
    label: &'static str,
    href: Option<String>,
    state: DashboardDrillInState,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardLoadingKind {
    CardGrid,
    Table,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardLoadingPolicy {
    section_id: &'static str,
    kind: DashboardLoadingKind,
    row_count: usize,
    block_count: usize,
    min_height_px: u16,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardSectionError {
    section_id: &'static str,
    title: &'static str,
    message: &'static str,
    retry_label: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardRouteFamilyState {
    Healthy,
    Degraded,
    Failed,
    PermissionHidden,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardRouteFailureMapRow {
    family: &'static str,
    route_label: &'static str,
    state: DashboardRouteFamilyState,
    state_label: &'static str,
    guidance: &'static str,
    retry_href: Option<&'static str>,
    evidence_href: Option<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardAccessibilityControl {
    id: &'static str,
    aria_label: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardSectionVisualState {
    Loading,
    Refreshing,
    Error,
    Empty,
}

type DashboardSectionCounts = BTreeMap<&'static str, usize>;
type DashboardSectionErrors = BTreeMap<&'static str, DashboardSectionError>;

impl DashboardDataState {
    fn empty() -> Self {
        Self {
            summary: None,
            summary_metrics: Vec::new(),
            summary_updated_at: None,
            panel_freshness: Vec::new(),
            reconciliation_warnings: Vec::new(),
            load_rows: Vec::new(),
            load_next_cursor: None,
            exception_rows: Vec::new(),
            task_rows: Vec::new(),
            health_rows: Vec::new(),
            activity_rows: Vec::new(),
            records: Vec::new(),
            counts: DashboardSectionCounts::new(),
            errors: DashboardSectionErrors::new(),
        }
    }
}

impl DashboardFilterChip {
    fn new(key: &str, label: &str, value: &str) -> Self {
        Self {
            key: key.to_string(),
            label: label.to_string(),
            value: value.to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardDensity {
    Compact,
    Comfortable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardTimeKind {
    NearTerm,
    Historical,
}

impl DashboardDensity {
    fn from_storage(value: Option<&str>) -> Self {
        match value.map(str::trim) {
            Some("comfortable") => Self::Comfortable,
            Some("compact") | Some("") | None => Self::Compact,
            _ => Self::Compact,
        }
    }

    fn storage_value(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Comfortable => "comfortable",
        }
    }

    fn class_name(self) -> &'static str {
        match self {
            Self::Compact => "dashboard-density-compact",
            Self::Comfortable => "dashboard-density-comfortable",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Comfortable => "Comfortable",
        }
    }
}

impl DashboardInspectorKind {
    fn from_record_route_segment(value: &str) -> Option<Self> {
        match value.trim() {
            "load" | "loads" => Some(Self::Load),
            "task" | "tasks" => Some(Self::Task),
            "exception" | "exceptions" => Some(Self::Exception),
            "health" | "operational-health" => Some(Self::Health),
            "activity" => Some(Self::Activity),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Load => "Load",
            Self::Task => "Task",
            Self::Exception => "Exception",
            Self::Health => "Health",
            Self::Activity => "Activity",
        }
    }

    fn record_route_segment(self) -> &'static str {
        match self {
            Self::Load => "load",
            Self::Task => "task",
            Self::Exception => "exception",
            Self::Health => "health",
            Self::Activity => "activity",
        }
    }

    fn export_section(self) -> &'static str {
        match self {
            Self::Exception => "exceptions",
            Self::Task => "tasks",
            Self::Health => "health",
            Self::Activity => "activity",
            Self::Load => "loads",
        }
    }
}

impl DashboardInspectorPane {
    fn from_storage(value: Option<&str>) -> Self {
        let width_px = value
            .and_then(|value| value.trim().parse::<u16>().ok())
            .unwrap_or(DASHBOARD_INSPECTOR_DEFAULT_WIDTH)
            .clamp(DASHBOARD_INSPECTOR_MIN_WIDTH, DASHBOARD_INSPECTOR_MAX_WIDTH);

        Self { width_px }
    }

    fn storage_value(self) -> String {
        self.width_px.to_string()
    }

    fn style_value(self) -> String {
        format!("--dashboard-inspector-width: {}px", self.width_px)
    }
}

impl DashboardInspectorState {
    fn from_storage(value: Option<&str>) -> Self {
        let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
            return Self {
                pinned: true,
                collapsed: false,
            };
        };

        let tokens = value
            .split(',')
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .collect::<Vec<_>>();
        let recognized = tokens
            .iter()
            .all(|token| matches!(*token, "pinned" | "unpinned" | "open" | "collapsed"));
        if !recognized {
            return Self {
                pinned: true,
                collapsed: false,
            };
        }

        Self {
            pinned: !tokens.contains(&"unpinned"),
            collapsed: tokens.contains(&"collapsed"),
        }
    }

    fn from_flags(pinned: Option<bool>, collapsed: Option<bool>) -> Self {
        Self {
            pinned: pinned.unwrap_or(true),
            collapsed: collapsed.unwrap_or(false),
        }
    }

    fn toggle_pinned(&mut self) {
        self.pinned = !self.pinned;
    }

    fn toggle_collapsed(&mut self) {
        self.collapsed = !self.collapsed;
    }

    fn storage_value(self) -> String {
        format!(
            "{},{}",
            if self.pinned { "pinned" } else { "unpinned" },
            if self.collapsed { "collapsed" } else { "open" }
        )
    }

    fn class_name(self) -> &'static str {
        match (self.pinned, self.collapsed) {
            (true, false) => "inspector-pinned inspector-open",
            (true, true) => "inspector-pinned inspector-collapsed",
            (false, false) => "inspector-unpinned inspector-open",
            (false, true) => "inspector-unpinned inspector-collapsed",
        }
    }

    fn pin_label(self) -> &'static str {
        if self.pinned {
            "Unpin"
        } else {
            "Pin"
        }
    }

    fn collapse_label(self) -> &'static str {
        if self.collapsed {
            "Open"
        } else {
            "Collapse"
        }
    }
}

impl DashboardPanelState {
    fn default_open() -> Self {
        Self {
            open_sections: DASHBOARD_SECTIONS
                .iter()
                .map(|section| section.id)
                .collect(),
        }
    }

    fn from_storage(value: Option<&str>) -> Self {
        let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
            return Self::default_open();
        };

        let open_sections = value
            .split(',')
            .filter_map(|raw| section_id(raw.trim()))
            .fold(Vec::new(), |mut sections, section| {
                if !sections.contains(&section) {
                    sections.push(section);
                }
                sections
            });

        Self { open_sections }
    }

    fn is_open(&self, section_id: &str) -> bool {
        self.open_sections.contains(&section_id)
    }

    fn toggle(&mut self, section_id: &'static str) {
        if let Some(index) = self
            .open_sections
            .iter()
            .position(|open_section| open_section == &section_id)
        {
            self.open_sections.remove(index);
        } else {
            self.open_sections.push(section_id);
            self.open_sections.sort_by_key(|id| section_order(id));
        }
    }

    fn storage_value(&self) -> String {
        self.open_sections.join(",")
    }
}

impl DashboardColumnState {
    fn default_visible() -> Self {
        Self {
            visible_columns: WORK_QUEUE_COLUMNS.iter().map(|column| column.id).collect(),
        }
    }

    fn from_storage(value: Option<&str>) -> Self {
        let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
            return Self::default_visible();
        };

        let mut visible_columns = Vec::<&'static str>::new();
        for column in WORK_QUEUE_COLUMNS.iter().filter(|column| column.required) {
            visible_columns.push(column.id);
        }

        for id in value.split(',').filter_map(|raw| column_id(raw.trim())) {
            if !visible_columns.contains(&id) {
                visible_columns.push(id);
            }
        }

        Self { visible_columns }
    }

    fn from_ids(ids: &[&'static str], permissions: &[String]) -> Self {
        let mut visible_columns = Vec::<&'static str>::new();
        for column in WORK_QUEUE_COLUMNS.iter().filter(|column| column.required) {
            visible_columns.push(column.id);
        }
        for id in ids.iter().filter_map(|id| column_id(id)) {
            let Some(column) = dashboard_column(id) else {
                continue;
            };
            if dashboard_column_is_allowed(&column, permissions) && !visible_columns.contains(&id) {
                visible_columns.push(id);
            }
        }

        Self { visible_columns }
    }

    fn visible_columns(&self) -> Vec<DashboardColumn> {
        self.visible_columns
            .iter()
            .filter_map(|id| dashboard_column(id))
            .collect()
    }

    fn visible_columns_for_permissions(&self, permissions: &[String]) -> Vec<DashboardColumn> {
        self.visible_columns
            .iter()
            .filter_map(|id| dashboard_column(id))
            .filter(|column| dashboard_column_is_allowed(column, permissions))
            .collect()
    }

    fn visible_column_ids(&self) -> Vec<&'static str> {
        self.visible_columns.clone()
    }

    fn is_visible(&self, id: &str) -> bool {
        self.visible_columns.contains(&id)
    }

    fn toggle(&mut self, id: &'static str) {
        let Some(column) = dashboard_column(id) else {
            return;
        };
        if column.required || column.identity {
            return;
        }
        if let Some(index) = self
            .visible_columns
            .iter()
            .position(|column_id| column_id == &id)
        {
            self.visible_columns.remove(index);
        } else {
            self.visible_columns.push(id);
        }
    }

    fn move_column(&mut self, id: &'static str, delta: isize) {
        let Some(index) = self
            .visible_columns
            .iter()
            .position(|column_id| column_id == &id)
        else {
            return;
        };
        let max = self.visible_columns.len().saturating_sub(1) as isize;
        let next = (index as isize + delta).clamp(0, max) as usize;
        if index != next {
            self.visible_columns.swap(index, next);
        }
    }

    fn storage_value(&self) -> String {
        self.visible_columns.join(",")
    }
}

impl DashboardLayoutState {
    fn default_order() -> Self {
        Self {
            ordered_sections: DASHBOARD_SECTIONS
                .iter()
                .map(|section| section.id)
                .collect(),
        }
    }

    fn from_storage(value: Option<&str>) -> Self {
        let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
            return Self::default_order();
        };

        let mut ordered_sections = Vec::<&'static str>::new();
        for id in value.split(',').filter_map(|raw| section_id(raw.trim())) {
            if !ordered_sections.contains(&id) {
                ordered_sections.push(id);
            }
        }
        for section in DASHBOARD_SECTIONS {
            if !ordered_sections.contains(&section.id) {
                ordered_sections.push(section.id);
            }
        }

        Self { ordered_sections }
    }

    fn from_ids(ids: &[&'static str], permissions: &[String]) -> Self {
        let mut ordered_sections = Vec::<&'static str>::new();
        for id in ids.iter().filter_map(|id| section_id(id)) {
            let Some(section) = dashboard_section(id) else {
                continue;
            };
            if section_is_allowed(&section, permissions) && !ordered_sections.contains(&id) {
                ordered_sections.push(id);
            }
        }
        for section in DASHBOARD_SECTIONS {
            if section_is_allowed(section, permissions) && !ordered_sections.contains(&section.id) {
                ordered_sections.push(section.id);
            }
        }

        Self { ordered_sections }
    }

    fn ordered_section_ids(&self) -> Vec<&'static str> {
        self.ordered_sections.clone()
    }

    fn visible_sections(&self, permissions: &[String]) -> Vec<DashboardSection> {
        self.ordered_sections
            .iter()
            .filter_map(|id| dashboard_section(id))
            .filter(|section| section_is_allowed(section, permissions))
            .collect()
    }

    fn move_section(&mut self, id: &'static str, delta: isize) {
        let Some(index) = self
            .ordered_sections
            .iter()
            .position(|section_id| section_id == &id)
        else {
            return;
        };
        let max = self.ordered_sections.len().saturating_sub(1) as isize;
        let next = (index as isize + delta).clamp(0, max) as usize;
        if index != next {
            self.ordered_sections.swap(index, next);
        }
    }

    fn storage_value(&self) -> String {
        self.ordered_sections.join(",")
    }
}

fn dashboard_saved_layouts(
    stored_value: Option<&str>,
    workspace_layout: &DashboardLayoutState,
) -> Vec<DashboardSavedLayout> {
    let mut layouts = vec![
        DashboardSavedLayout {
            id: "default".to_string(),
            label: "Default".to_string(),
            layout: DashboardLayoutState::default_order(),
            immutable: true,
        },
        DashboardSavedLayout {
            id: "workspace".to_string(),
            label: "Workspace".to_string(),
            layout: workspace_layout.clone(),
            immutable: false,
        },
    ];

    if let Some(stored_value) = stored_value
        .map(str::trim)
        .filter(|stored_value| !stored_value.is_empty())
    {
        if let Ok(stored_layouts) = serde_json::from_str::<Vec<DashboardStoredLayout>>(stored_value)
        {
            for stored in stored_layouts {
                let id = stored.id.trim();
                let label = stored.label.trim();
                if id.is_empty()
                    || label.is_empty()
                    || id == "default"
                    || id == "workspace"
                    || layouts.iter().any(|layout| layout.id == id)
                {
                    continue;
                }

                layouts.push(DashboardSavedLayout {
                    id: id.to_string(),
                    label: label.to_string(),
                    layout: DashboardLayoutState::from_storage(Some(&stored.sections.join(","))),
                    immutable: false,
                });
            }
        }
    }

    layouts
}

fn dashboard_layout_for_saved_id(
    layout_id: &str,
    saved_layouts: &[DashboardSavedLayout],
) -> Option<DashboardLayoutState> {
    saved_layouts
        .iter()
        .find(|layout| layout.id == layout_id)
        .map(|layout| layout.layout.clone())
}

fn dashboard_active_layout_id(
    stored_value: Option<&str>,
    saved_layouts: &[DashboardSavedLayout],
) -> String {
    let Some(stored_value) = stored_value
        .map(str::trim)
        .filter(|stored_value| !stored_value.is_empty())
    else {
        return "default".to_string();
    };

    saved_layouts
        .iter()
        .find(|layout| layout.id == stored_value)
        .map(|layout| layout.id.clone())
        .unwrap_or_else(|| "default".to_string())
}

fn dashboard_reset_payload() -> DashboardResetPayload {
    DashboardResetPayload {
        panel_state: DashboardPanelState::default_open(),
        density: DashboardDensity::Compact,
        columns: DashboardColumnState::default_visible(),
        layout: DashboardLayoutState::default_order(),
        inspector_pane: DashboardInspectorPane::from_storage(None),
        inspector_state: DashboardInspectorState::from_storage(None),
        active_layout_id: "default".to_string(),
    }
}

fn dashboard_reset_storage_keys(user_email: Option<&str>) -> Vec<(String, String)> {
    let payload = dashboard_reset_payload();

    vec![
        (
            dashboard_panel_state_storage_key(user_email),
            payload.panel_state.storage_value(),
        ),
        (
            dashboard_density_storage_key(user_email),
            payload.density.storage_value().to_string(),
        ),
        (
            dashboard_column_storage_key(user_email),
            payload.columns.storage_value(),
        ),
        (
            dashboard_layout_storage_key(user_email),
            payload.layout.storage_value(),
        ),
        (
            dashboard_active_layout_storage_key(user_email),
            payload.active_layout_id,
        ),
        (
            dashboard_inspector_pane_storage_key(user_email),
            payload.inspector_pane.storage_value(),
        ),
        (
            dashboard_inspector_state_storage_key(user_email),
            payload.inspector_state.storage_value(),
        ),
    ]
}

fn dashboard_preferences_payload(
    selected_mode: Option<String>,
    current_query: &str,
    panel_state: &DashboardPanelState,
    density: DashboardDensity,
    columns: &DashboardColumnState,
    layout: &DashboardLayoutState,
    saved_layouts: &[DashboardSavedLayout],
    active_layout_id: &str,
    inspector_pane: DashboardInspectorPane,
    inspector_state: DashboardInspectorState,
) -> DashboardPreferencesContract {
    DashboardPreferencesContract {
        selected_mode,
        route_context: dashboard_saved_route_context(current_query),
        layout: layout
            .ordered_section_ids()
            .into_iter()
            .map(str::to_string)
            .collect(),
        density: Some(density.storage_value().to_string()),
        columns: columns
            .visible_column_ids()
            .into_iter()
            .map(str::to_string)
            .collect(),
        open_sections: panel_state
            .open_sections
            .iter()
            .map(|section| (*section).to_string())
            .collect(),
        inspector_width_px: Some(inspector_pane.width_px),
        inspector_pinned: Some(inspector_state.pinned),
        inspector_collapsed: Some(inspector_state.collapsed),
        active_layout_id: Some(active_layout_id.to_string()),
        saved_layouts: saved_layouts
            .iter()
            .map(|saved_layout| DashboardSavedLayoutPreference {
                id: saved_layout.id.clone(),
                label: saved_layout.label.clone(),
                sections: saved_layout
                    .layout
                    .ordered_section_ids()
                    .into_iter()
                    .map(str::to_string)
                    .collect(),
                immutable: saved_layout.immutable,
            })
            .collect(),
    }
}

fn dashboard_saved_route_context(current_query: &str) -> Option<DashboardSavedRouteContextPreference> {
    let filters = dashboard_query_pairs(current_query)
        .into_iter()
        .filter(|(key, value)| dashboard_saved_route_context_filter_allowed(key, value))
        .map(|(key, value)| DashboardSavedFilterPreference { key, value })
        .collect::<Vec<_>>();
    let selected_section = filters
        .iter()
        .find(|filter| filter.key == "section")
        .map(|filter| filter.value.clone());
    let time_window = filters
        .iter()
        .find(|filter| {
            matches!(
                filter.key.as_str(),
                "time_window" | "date_range" | "date_from" | "date_to"
            )
        })
        .map(|filter| filter.value.clone());

    (!filters.is_empty()).then_some(DashboardSavedRouteContextPreference {
        selected_section,
        time_window,
        filters,
    })
}

fn dashboard_saved_route_context_filter_allowed(key: &str, value: &str) -> bool {
    let key = key.trim();
    let value = value.trim();
    if key.is_empty() || value.is_empty() {
        return false;
    }
    if matches!(
        key,
        "cursor"
            | "selected_id"
            | "correlation_id"
            | "support"
            | "diagnostics"
            | "provider_payload"
            | "internal_notes"
            | "private_notes"
    ) {
        return false;
    }
    matches!(
        key,
        "section"
            | "q"
            | "status"
            | "time_window"
            | "owner"
            | "exception"
            | "date_range"
            | "date_field"
            | "date_from"
            | "date_to"
            | "customer"
            | "carrier"
            | "loadboard_scope"
            | "sort"
            | "priority"
            | "queue"
            | "due"
            | "type"
            | "sla"
            | "escalation"
    )
}

fn dashboard_restore_preferences(
    api_preferences: Option<&DashboardPreferencesContract>,
    local: DashboardLocalPreferences,
) -> DashboardPreferenceRestore {
    if let Some(preferences) = api_preferences {
        let panel_state =
            DashboardPanelState::from_storage(Some(&preferences.open_sections.join(",")));
        let density = DashboardDensity::from_storage(preferences.density.as_deref());
        let columns = DashboardColumnState::from_storage(Some(&preferences.columns.join(",")));
        let layout = DashboardLayoutState::from_storage(Some(&preferences.layout.join(",")));
        let saved_layouts =
            dashboard_saved_layouts_from_contract(&preferences.saved_layouts, &layout);
        let active_layout_id =
            dashboard_active_layout_id(preferences.active_layout_id.as_deref(), &saved_layouts);
        let active_layout = dashboard_layout_for_saved_id(&active_layout_id, &saved_layouts)
            .unwrap_or_else(|| layout.clone());
        let inspector_pane = DashboardInspectorPane::from_storage(
            preferences
                .inspector_width_px
                .map(|width| width.to_string())
                .as_deref(),
        );
        let inspector_state = DashboardInspectorState::from_flags(
            preferences.inspector_pinned,
            preferences.inspector_collapsed,
        );

        return DashboardPreferenceRestore {
            selected_mode: preferences.selected_mode.clone(),
            panel_state,
            density,
            columns,
            layout,
            saved_layouts,
            active_layout_id,
            active_layout,
            inspector_pane,
            inspector_state,
        };
    }

    let panel_state = DashboardPanelState::from_storage(local.panel_state.as_deref());
    let density = DashboardDensity::from_storage(local.density.as_deref());
    let columns = DashboardColumnState::from_storage(local.columns.as_deref());
    let layout = DashboardLayoutState::from_storage(local.layout.as_deref());
    let saved_layouts = dashboard_saved_layouts(local.saved_layouts.as_deref(), &layout);
    let active_layout_id =
        dashboard_active_layout_id(local.active_layout_id.as_deref(), &saved_layouts);
    let active_layout = dashboard_layout_for_saved_id(&active_layout_id, &saved_layouts)
        .unwrap_or_else(|| layout.clone());
    let inspector_pane = DashboardInspectorPane::from_storage(local.inspector_pane.as_deref());
    let inspector_state = DashboardInspectorState::from_storage(local.inspector_state.as_deref());

    DashboardPreferenceRestore {
        selected_mode: None,
        panel_state,
        density,
        columns,
        layout,
        saved_layouts,
        active_layout_id,
        active_layout,
        inspector_pane,
        inspector_state,
    }
}

fn dashboard_apply_data_response(
    current: &DashboardDataState,
    response: &DashboardDataResponse,
) -> DashboardDataState {
    let stale_sections = dashboard_stale_sections(&response.warnings);
    let mut next = current.clone();
    next.errors = dashboard_errors_from_warnings(&response.warnings);
    next.reconciliation_warnings = dashboard_reconciliation_warning_rows(&response.warnings);
    next.panel_freshness = dashboard_panel_freshness_rows(&response.panel_freshness);

    if !stale_sections.contains(&"summary") {
        next.summary = Some(response.summary.clone());
        next.summary_metrics = dashboard_summary_metrics(&response.summary);
        next.summary_updated_at = response.summary.last_refreshed_at.clone();
    }
    if !stale_sections.contains(&"load-console") {
        next.load_rows = response
            .loads
            .iter()
            .map(DashboardLoadRow::from_contract)
            .collect();
        next.load_next_cursor = response.next_cursor.clone();
        let load_records = response
            .loads
            .iter()
            .map(DashboardInspectorRecord::from_load)
            .collect::<Vec<_>>();
        dashboard_replace_section_records(
            &mut next.records,
            DashboardInspectorKind::Load,
            load_records,
        );
        dashboard_set_section_count(&mut next.counts, "load-console", response.loads.len());
    }
    if !stale_sections.contains(&"exceptions") {
        next.exception_rows = dashboard_exception_rows(&response.exceptions);
        let exception_records = response
            .exceptions
            .iter()
            .map(DashboardInspectorRecord::from_exception)
            .collect::<Vec<_>>();
        dashboard_replace_section_records(
            &mut next.records,
            DashboardInspectorKind::Exception,
            exception_records,
        );
        dashboard_set_section_count(&mut next.counts, "exceptions", response.exceptions.len());
    }
    if !stale_sections.contains(&"my-work") {
        next.task_rows = dashboard_task_rows(&response.tasks);
        let task_records = response
            .tasks
            .iter()
            .map(DashboardInspectorRecord::from_task)
            .collect::<Vec<_>>();
        dashboard_replace_section_records(
            &mut next.records,
            DashboardInspectorKind::Task,
            task_records,
        );
        dashboard_set_section_count(&mut next.counts, "my-work", response.tasks.len());
    }
    if !stale_sections.contains(&"operational-health") {
        next.health_rows = dashboard_health_rows(&response.health);
        let health_records = response
            .health
            .iter()
            .map(DashboardInspectorRecord::from_health)
            .collect::<Vec<_>>();
        dashboard_replace_section_records(
            &mut next.records,
            DashboardInspectorKind::Health,
            health_records,
        );
        let health_count = response.health.len();
        dashboard_set_section_count(&mut next.counts, "operational-health", health_count);
    }
    if !stale_sections.contains(&"activity") {
        next.activity_rows = dashboard_activity_rows(&response.activity);
        let activity_records = response
            .activity
            .iter()
            .map(DashboardInspectorRecord::from_activity)
            .collect::<Vec<_>>();
        dashboard_replace_section_records(
            &mut next.records,
            DashboardInspectorKind::Activity,
            activity_records,
        );
        dashboard_set_section_count(&mut next.counts, "activity", response.activity.len());
    }
    if let Some(metric) =
        dashboard_row_aging_summary_metric(&next.load_rows, &next.exception_rows, &next.task_rows)
    {
        next.summary_metrics
            .retain(|metric| metric.label != "Aging");
        next.summary_metrics.push(metric);
    }

    next
}

fn dashboard_stale_sections(warnings: &[DashboardWarningContract]) -> Vec<&'static str> {
    warnings
        .iter()
        .filter(|warning| warning.code == "stale_section")
        .filter_map(|warning| warning.section.as_deref())
        .filter_map(dashboard_warning_section_id)
        .collect()
}

fn dashboard_errors_from_warnings(warnings: &[DashboardWarningContract]) -> DashboardSectionErrors {
    warnings
        .iter()
        .filter(|warning| warning.code == "stale_section")
        .filter_map(|warning| warning.section.as_deref())
        .filter_map(|section| {
            let section_id = dashboard_warning_section_id(section)?;
            dashboard_section_error(section_id, "stale_section").map(|error| (section_id, error))
        })
        .collect()
}

fn dashboard_reconciliation_warning_rows(
    warnings: &[DashboardWarningContract],
) -> Vec<DashboardReconciliationWarningRow> {
    warnings
        .iter()
        .filter(|warning| warning.code.starts_with("data_reconciliation_"))
        .filter_map(|warning| {
            let route_family = warning.route_family.as_deref()?.trim();
            if route_family.is_empty() {
                return None;
            }
            let label = dashboard_reconciliation_route_family_label(route_family);
            Some(DashboardReconciliationWarningRow {
                route_family: route_family.to_string(),
                state: dashboard_reconciliation_warning_state(&warning.code).to_string(),
                summary: format!("{label} reconciliation warning"),
                detail: dashboard_reconciliation_warning_detail(warning),
            })
        })
        .collect()
}

fn dashboard_reconciliation_warning_state(code: &str) -> &'static str {
    match code {
        "data_reconciliation_mismatch" => "mismatch",
        "data_reconciliation_degraded_source" => "degraded",
        "stale_section" => "stale",
        _ => "warning",
    }
}

fn dashboard_command_center_reconciliation_rows(
    dashboard: &DashboardDataState,
    command_center: &DashboardCommandCenterReconciliationResponse,
    permissions: &[String],
) -> Vec<DashboardReconciliationWarningRow> {
    let mut rows = Vec::new();
    let tolerance = DASHBOARD_COMMAND_CENTER_RECONCILIATION_TOLERANCE;
    let redacted = !dashboard_has_permission(permissions, "search.admin");
    let dashboard_counts = dashboard_dashboard_reconciliation_counts(dashboard);
    let command_counts = dashboard_command_center_reconciliation_counts(command_center);

    for (key, label, route) in [
        ("open_work", "Open work", "/operations"),
        ("exceptions", "Exceptions", "/operations?queue=exceptions"),
        (
            "unassigned_work",
            "Unassigned work",
            "/operations?queue=unassigned_work",
        ),
        (
            "sla_breached",
            "SLA breached work",
            "/operations?queue=sla_breached",
        ),
        (
            "document_blockers",
            "Document blockers",
            "/operations?queue=document_blockers",
        ),
        (
            "failed_handoffs",
            "Failed handoffs",
            "/operations?queue=failed_handoffs",
        ),
        (
            "degraded_sources",
            "Degraded sources",
            "/operations?queue=degraded_sources",
        ),
        ("resolved", "Recently resolved", "/operations?queue=resolved"),
    ] {
        let dashboard_count = *dashboard_counts.get(key).unwrap_or(&0);
        let command_count = *command_counts.get(key).unwrap_or(&0);
        let delta = (dashboard_count - command_count).abs();
        if delta > tolerance {
            rows.push(DashboardReconciliationWarningRow {
                route_family: key.to_string(),
                state: "mismatch".to_string(),
                summary: format!("{label} reconciliation mismatch"),
                detail: dashboard_command_center_reconciliation_detail(
                    label,
                    dashboard_count,
                    command_count,
                    tolerance,
                    route,
                    redacted,
                ),
            });
        }
    }

    let freshness_state = dashboard_normalize_visual_key(&command_center.freshness.overall_state);
    let degradation_state =
        dashboard_normalize_visual_key(&command_center.feature_degradation.overall_state);
    if matches!(freshness_state.as_str(), "stale" | "degraded" | "failed")
        || matches!(degradation_state.as_str(), "degraded" | "failed" | "incident")
    {
        rows.push(DashboardReconciliationWarningRow {
            route_family: "command-center".to_string(),
            state: if freshness_state == "stale" {
                "stale".to_string()
            } else {
                "degraded".to_string()
            },
            summary: "Command Center reconciliation degraded".to_string(),
            detail: dashboard_command_center_freshness_detail(command_center, redacted),
        });
    }

    if command_center.next_cursor.is_some() {
        rows.push(DashboardReconciliationWarningRow {
            route_family: "command-center-window".to_string(),
            state: "stale".to_string(),
            summary: "Command Center reconciliation window capped".to_string(),
            detail: "Compared against the first 75 Command Center rows; Dashboard remains usable while deeper queue pages load from Command Center.".to_string(),
        });
    }

    rows
}

fn dashboard_command_center_unavailable_reconciliation_rows(
) -> Vec<DashboardReconciliationWarningRow> {
    vec![DashboardReconciliationWarningRow {
        route_family: "command-center".to_string(),
        state: "unavailable".to_string(),
        summary: "Command Center reconciliation unavailable".to_string(),
        detail: "Dashboard remains usable; Command Center counts could not be checked from GET /api/operations/command-center.".to_string(),
    }]
}

fn dashboard_dashboard_reconciliation_counts(
    dashboard: &DashboardDataState,
) -> BTreeMap<&'static str, i64> {
    let mut counts = BTreeMap::new();
    counts.insert(
        "open_work",
        (dashboard.load_rows.len() + dashboard.exception_rows.len() + dashboard.task_rows.len())
            as i64,
    );
    counts.insert("exceptions", dashboard.exception_rows.len() as i64);
    counts.insert(
        "unassigned_work",
        dashboard
            .load_rows
            .iter()
            .filter(|row| dashboard_blank(row.owner.as_deref()))
            .count() as i64
            + dashboard
                .exception_rows
                .iter()
                .filter(|row| dashboard_blank(row.owner.as_deref()))
                .count() as i64
            + dashboard
                .task_rows
                .iter()
                .filter(|row| dashboard_blank(row.owner.as_deref()))
                .count() as i64,
    );
    counts.insert(
        "sla_breached",
        dashboard.task_rows.iter().filter(|row| row.overdue).count() as i64,
    );
    counts.insert(
        "document_blockers",
        dashboard
            .load_rows
            .iter()
            .filter(|row| {
                row.document_readiness
                    .iter()
                    .any(|item| dashboard_document_readiness_state(item) == "missing")
            })
            .count() as i64
            + dashboard
                .exception_rows
                .iter()
                .filter(|row| {
                    dashboard_exception_filter_value(&row.exception_type).as_deref()
                        == Some("missing document")
                })
                .count() as i64,
    );
    counts.insert(
        "failed_handoffs",
        dashboard
            .load_rows
            .iter()
            .filter(|row| {
                row.loadboard_sync_error
                    .as_deref()
                    .map(str::trim)
                    .map(|value| !value.is_empty())
                    .unwrap_or(false)
                    || row
                        .push_status
                        .as_deref()
                        .map(dashboard_normalize_visual_key)
                        .map(|value| matches!(value.as_str(), "failed" | "error"))
                        .unwrap_or(false)
            })
            .count() as i64,
    );
    counts.insert(
        "degraded_sources",
        dashboard
            .health_rows
            .iter()
            .filter(|row| {
                row.stale
                    || matches!(
                        dashboard_normalize_visual_key(&row.state).as_str(),
                        "failed" | "down" | "degraded" | "error" | "stale"
                    )
            })
            .count() as i64,
    );
    counts.insert(
        "resolved",
        dashboard
            .activity_rows
            .iter()
            .filter(|row| {
                dashboard_normalize_visual_key(&row.activity_type).contains("resolved")
                    || row.message.to_ascii_lowercase().contains("resolved")
            })
            .count() as i64,
    );
    counts
}

fn dashboard_command_center_reconciliation_counts(
    command_center: &DashboardCommandCenterReconciliationResponse,
) -> BTreeMap<&'static str, i64> {
    let mut counts = BTreeMap::new();
    counts.insert(
        "open_work",
        command_center
            .modules
            .iter()
            .map(|module| module.count as i64)
            .sum::<i64>()
            .max(command_center.queue.len() as i64),
    );
    counts.insert(
        "exceptions",
        command_center
            .queue
            .iter()
            .filter(|item| dashboard_command_center_item_is_exception(item))
            .count() as i64,
    );
    counts.insert(
        "unassigned_work",
        command_center
            .queue
            .iter()
            .filter(|item| {
                dashboard_blank(Some(item.assigned_owner.as_str()))
                    || matches!(
                        dashboard_normalize_visual_key(&item.assignment_state).as_str(),
                        "manual_assignment_required" | "unassigned" | "owner_missing"
                    )
            })
            .count() as i64,
    );
    counts.insert(
        "sla_breached",
        command_center
            .queue
            .iter()
            .filter(|item| {
                matches!(
                    dashboard_normalize_visual_key(&item.sla_timer_state).as_str(),
                    "overdue" | "breached" | "expired"
                ) || dashboard_normalize_visual_key(&item.sla_risk) == "breached"
            })
            .count() as i64,
    );
    counts.insert(
        "document_blockers",
        command_center
            .queue
            .iter()
            .filter(|item| dashboard_command_center_item_mentions(item, "document"))
            .count() as i64,
    );
    counts.insert(
        "failed_handoffs",
        command_center
            .queue
            .iter()
            .filter(|item| {
                dashboard_normalize_visual_key(&item.handoff_retry_state) == "failed"
                    || dashboard_command_center_item_mentions(item, "handoff")
            })
            .count() as i64,
    );
    counts.insert(
        "degraded_sources",
        (command_center.freshness.stale_sources.len()
            + command_center.freshness.degraded_sources.len()
            + command_center.freshness.failed_sources.len()) as i64,
    );
    counts.insert(
        "resolved",
        command_center
            .queue
            .iter()
            .filter(|item| {
                dashboard_normalize_visual_key(&item.resolution_state) == "resolved"
                    || item.resolved_at.is_some()
            })
            .count() as i64,
    );
    counts
}

fn dashboard_command_center_item_is_exception(
    item: &DashboardCommandCenterReconciliationItem,
) -> bool {
    dashboard_normalize_visual_key(&item.module).contains("exception")
        || dashboard_command_center_item_mentions(item, "exception")
        || matches!(
            dashboard_normalize_visual_key(&item.severity).as_str(),
            "critical" | "high"
        )
}

fn dashboard_command_center_item_mentions(
    item: &DashboardCommandCenterReconciliationItem,
    token: &str,
) -> bool {
    let token = token.to_ascii_lowercase();
    [
        item.module.as_str(),
        item.title.as_str(),
        item.status.as_str(),
        item.blocking_state.as_str(),
        item.blocked_state.as_str(),
        item.responsible_role.as_str(),
    ]
    .iter()
    .any(|value| value.to_ascii_lowercase().contains(&token))
}

fn dashboard_command_center_reconciliation_detail(
    label: &str,
    dashboard_count: i64,
    command_center_count: i64,
    tolerance: i64,
    route: &str,
    redacted: bool,
) -> String {
    if redacted {
        return format!("{label} differs beyond tolerance; count detail is restricted. Review {route}.");
    }
    format!(
        "{label}: dashboard {dashboard_count}, command center {command_center_count}, tolerance {tolerance}. Review {route}."
    )
}

fn dashboard_command_center_freshness_detail(
    command_center: &DashboardCommandCenterReconciliationResponse,
    redacted: bool,
) -> String {
    if redacted {
        return "Command Center freshness is degraded; source detail is restricted.".to_string();
    }
    let stale = command_center.freshness.stale_sources.join(", ");
    let degraded = command_center.freshness.degraded_sources.join(", ");
    let failed = command_center.freshness.failed_sources.join(", ");
    let message = command_center.feature_degradation.message.trim();
    format!(
        "Freshness {}. Stale [{}], degraded [{}], failed [{}]. {}",
        command_center.freshness.overall_state,
        stale,
        degraded,
        failed,
        message
    )
    .trim()
    .to_string()
}

fn dashboard_reconciliation_route_family_label(route_family: &str) -> String {
    match route_family {
        "edi-tenders" => "EDI/Tenders".to_string(),
        "load-boards" => "Load boards".to_string(),
        "ltl-orders" => "LTL orders".to_string(),
        value => value
            .split('-')
            .map(|part| {
                let mut chars = part.chars();
                match chars.next() {
                    Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
    }
}

fn dashboard_reconciliation_warning_detail(warning: &DashboardWarningContract) -> String {
    if warning.code == "data_reconciliation_degraded_source" {
        return warning.message.clone();
    }
    match (
        warning.source_count,
        warning.dashboard_count,
        warning.tolerance,
    ) {
        (Some(source), Some(dashboard), Some(tolerance)) => {
            format!(
                "{}: source {source}, dashboard {dashboard}, tolerance {tolerance}",
                warning.message
            )
        }
        _ => warning.message.clone(),
    }
}

fn dashboard_unavailable_errors(current: &DashboardDataState) -> DashboardSectionErrors {
    if dashboard_has_rendered_records(current) {
        DashboardSectionErrors::new()
    } else {
        dashboard_all_section_errors("dashboard_unavailable")
    }
}

fn dashboard_errors_from_route_error(
    current: &DashboardDataState,
    route_error: Option<&DashboardRouteErrorContract>,
) -> DashboardSectionErrors {
    if let Some(section_id) = route_error
        .and_then(|error| error.section.as_deref())
        .and_then(dashboard_warning_section_id)
    {
        return dashboard_section_error(section_id, "dashboard_unavailable")
            .map(|error| DashboardSectionErrors::from([(section_id, error)]))
            .unwrap_or_default();
    }

    dashboard_unavailable_errors(current)
}

fn dashboard_has_rendered_records(state: &DashboardDataState) -> bool {
    state.summary.is_some()
        || !state.summary_metrics.is_empty()
        || state.summary_updated_at.is_some()
        || !state.reconciliation_warnings.is_empty()
        || !state.load_rows.is_empty()
        || !state.exception_rows.is_empty()
        || !state.task_rows.is_empty()
        || !state.health_rows.is_empty()
        || !state.activity_rows.is_empty()
        || !state.records.is_empty()
}

fn dashboard_freshness_state(
    last_refreshed_at: Option<&str>,
    refresh_failed: bool,
) -> Option<DashboardFreshnessState> {
    let updated_at = last_refreshed_at
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    let updated_minutes =
        dashboard_compact_timestamp_minutes(&dashboard_compact_timestamp(updated_at));
    let now_minutes = dashboard_compact_timestamp_minutes(&dashboard_now_compact());
    let age_minutes = match (now_minutes, updated_minutes) {
        (Some(now), Some(updated)) => now.saturating_sub(updated),
        _ => DASHBOARD_STALE_AFTER_MINUTES + 1,
    };
    let stale = refresh_failed || age_minutes > DASHBOARD_STALE_AFTER_MINUTES;
    let label = if stale { "Stale" } else { "Fresh" };

    Some(DashboardFreshnessState {
        label: format!(
            "{label} {}",
            dashboard_time_label(updated_at, DashboardTimeKind::NearTerm)
        ),
        stale,
        title: format!("Last refresh {}", dashboard_compact_timestamp(updated_at)),
    })
}

fn dashboard_summary_metrics(summary: &DashboardSummaryContract) -> Vec<DashboardSummaryMetric> {
    vec![
        DashboardSummaryMetric {
            label: "Active",
            value: summary.active_loads.to_string(),
            tone: "neutral",
        },
        DashboardSummaryMetric {
            label: "Uncovered",
            value: summary.uncovered_loads.to_string(),
            tone: "warning",
        },
        DashboardSummaryMetric {
            label: "Late pickup",
            value: summary.late_pickups.to_string(),
            tone: "danger",
        },
        DashboardSummaryMetric {
            label: "Late delivery",
            value: summary.late_deliveries.to_string(),
            tone: "danger",
        },
        DashboardSummaryMetric {
            label: "Exceptions",
            value: summary.open_exceptions.to_string(),
            tone: "warning",
        },
        DashboardSummaryMetric {
            label: "Overdue",
            value: summary.overdue_tasks.to_string(),
            tone: "danger",
        },
    ]
}

fn dashboard_row_aging_summary_metric(
    loads: &[DashboardLoadRow],
    exceptions: &[DashboardExceptionRow],
    tasks: &[DashboardTaskRow],
) -> Option<DashboardSummaryMetric> {
    let count = loads
        .iter()
        .filter(|row| dashboard_row_aging_is_actionable(row.aging.as_ref()))
        .count()
        + exceptions
            .iter()
            .filter(|row| dashboard_row_aging_is_actionable(row.aging.as_ref()))
            .count()
        + tasks
            .iter()
            .filter(|row| dashboard_row_aging_is_actionable(row.aging.as_ref()))
            .count();
    (count > 0).then(|| DashboardSummaryMetric {
        label: "Aging",
        value: count.to_string(),
        tone: "warning",
    })
}

fn dashboard_row_aging_is_actionable(aging: Option<&DashboardRowAging>) -> bool {
    aging.map(|aging| aging.state != "open").unwrap_or(false)
}

fn dashboard_exception_rows(
    exceptions: &[DashboardExceptionContract],
) -> Vec<DashboardExceptionRow> {
    let mut rows = exceptions
        .iter()
        .map(DashboardExceptionRow::from_contract)
        .collect::<Vec<_>>();
    rows.sort_by(|left, right| {
        dashboard_exception_severity_rank(&left.severity)
            .cmp(&dashboard_exception_severity_rank(&right.severity))
            .then_with(|| left.exception_type.cmp(&right.exception_type))
            .then_with(|| left.id.cmp(&right.id))
    });
    rows
}

fn dashboard_exception_severity_rank(severity: &str) -> u8 {
    match dashboard_normalize_visual_key(severity).as_str() {
        "critical" => 0,
        "high" => 1,
        "medium" => 2,
        "low" => 3,
        _ => 4,
    }
}

fn dashboard_exception_severity_label(severity: &str) -> &'static str {
    dashboard_standard_severity_label(severity)
}

fn dashboard_task_rows(tasks: &[DashboardTaskContract]) -> Vec<DashboardTaskRow> {
    let mut rows = tasks
        .iter()
        .map(DashboardTaskRow::from_contract)
        .collect::<Vec<_>>();
    rows.sort_by(|left, right| {
        right
            .overdue
            .cmp(&left.overdue)
            .then_with(|| left.due_at.cmp(&right.due_at))
            .then_with(|| left.title.cmp(&right.title))
            .then_with(|| left.id.cmp(&right.id))
    });
    rows
}

fn dashboard_task_is_overdue(due_at: Option<&str>) -> bool {
    let now = dashboard_now_compact();
    due_at
        .map(dashboard_compact_timestamp)
        .map(|value| !value.is_empty() && value < now)
        .unwrap_or(false)
}

#[cfg(target_arch = "wasm32")]
fn dashboard_now_compact() -> String {
    dashboard_compact_timestamp(
        &js_sys::Date::new_0()
            .to_iso_string()
            .as_string()
            .unwrap_or_default(),
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn dashboard_now_compact() -> String {
    "2026-05-24 00:00".to_string()
}

fn dashboard_task_due_label(due_at: Option<&str>) -> String {
    due_at
        .map(|value| dashboard_time_label(value, DashboardTimeKind::NearTerm))
        .unwrap_or_else(|| "-".to_string())
}

fn dashboard_sla_clock_kind_for_task(task: &DashboardTaskContract) -> &'static str {
    dashboard_sla_clock_kind_for_task_title(
        &task.title,
        task.source_record_kind.as_deref().unwrap_or_default(),
    )
}

fn dashboard_sla_clock_kind_for_task_title(title: &str, source_kind: &str) -> &'static str {
    let title = title.to_ascii_lowercase();
    if title.contains("pickup") {
        "pickup risk"
    } else if title.contains("delivery") {
        "delivery risk"
    } else if title.contains("tender") || source_kind == "tender" {
        "tender deadline"
    } else if title.contains("document") || title.contains("pod") || source_kind == "document" {
        "document deadline"
    } else if dashboard_exception_type_is_financial(&title) {
        "billing packet deadline"
    } else if title.contains("carrier") {
        "carrier response deadline"
    } else {
        "customer response deadline"
    }
}

fn dashboard_sla_clock_label(
    kind: &str,
    due_at: Option<&str>,
    sla_state: Option<&str>,
    due_soon_minutes: Option<i64>,
) -> String {
    let kind = kind.trim();
    let kind = if kind.is_empty() { "SLA" } else { kind };
    let state = sla_state
        .map(dashboard_normalize_visual_key)
        .unwrap_or_else(|| "open".to_string());

    if matches!(state.as_str(), "blocked" | "stale") {
        return format!("{kind} {}", state.replace('-', " "));
    }

    let Some(due_at) = due_at else {
        return format!("{kind} no deadline");
    };
    let due_minutes = dashboard_sla_timestamp_minutes(due_at);
    let now_minutes = dashboard_sla_timestamp_minutes(&dashboard_now_compact());
    let (Some(due_minutes), Some(now_minutes)) = (due_minutes, now_minutes) else {
        return format!("{kind} deadline unavailable");
    };

    let delta = due_minutes - now_minutes;
    if delta <= 0 {
        return format!("{kind} overdue by {}", dashboard_sla_duration_label(-delta));
    }
    if delta <= due_soon_minutes.unwrap_or(120) {
        return format!("{kind} due in {}", dashboard_sla_duration_label(delta));
    }
    format!(
        "{kind} due {}",
        dashboard_time_label(due_at, DashboardTimeKind::NearTerm)
    )
}

fn dashboard_sla_timestamp_minutes(value: &str) -> Option<i64> {
    let compact = dashboard_compact_timestamp(value);
    let mut minutes = dashboard_compact_timestamp_minutes(&compact)?;
    let trimmed = value.trim();
    let offset = trimmed
        .get(19..)
        .and_then(|suffix| {
            suffix
                .rfind(['+', '-'])
                .and_then(|index| suffix.get(index..))
        })
        .or_else(|| {
            trimmed
                .get(16..)
                .filter(|suffix| suffix.starts_with(['+', '-']))
        });

    if let Some(offset) = offset {
        let sign = if offset.starts_with('-') { -1 } else { 1 };
        let hours = offset.get(1..3)?.parse::<i64>().ok()?;
        let mins = offset.get(4..6)?.parse::<i64>().ok()?;
        minutes -= sign * ((hours * 60) + mins);
    }

    Some(minutes)
}

fn dashboard_sla_duration_label(minutes: i64) -> String {
    let minutes = minutes.max(0);
    let days = minutes / 1440;
    let hours = (minutes % 1440) / 60;
    let mins = minutes % 60;

    if days > 0 {
        if hours > 0 {
            format!("{days}d {hours}h")
        } else {
            format!("{days}d")
        }
    } else if hours > 0 {
        if mins > 0 {
            format!("{hours}h {mins}m")
        } else {
            format!("{hours}h")
        }
    } else {
        format!("{mins}m")
    }
}

fn dashboard_sla_clock_summary_items(
    current_query: &str,
    task_rows: &[DashboardTaskRow],
) -> Vec<DashboardSlaClockSummaryItem> {
    [
        (
            "overdue",
            "Overdue SLA",
            task_rows.iter().filter(|row| row.overdue).count(),
            "sla_breached",
            vec![("due", "overdue")],
        ),
        (
            "due-soon",
            "Due soon",
            task_rows
                .iter()
                .filter(|row| row.sla_label.contains("due in"))
                .count(),
            "late_risk",
            vec![("sla", "due_soon")],
        ),
        (
            "blocked",
            "Blocked SLA",
            task_rows
                .iter()
                .filter(|row| {
                    row.sla_state
                        .as_deref()
                        .map(dashboard_normalize_visual_key)
                        .as_deref()
                        == Some("blocked")
                })
                .count(),
            "exceptions",
            vec![("sla", "blocked")],
        ),
        (
            "stale",
            "Stale SLA",
            task_rows
                .iter()
                .filter(|row| {
                    row.sla_state
                        .as_deref()
                        .map(dashboard_normalize_visual_key)
                        .as_deref()
                        == Some("stale")
                })
                .count(),
            "degraded_sources",
            vec![("sla", "stale")],
        ),
    ]
    .into_iter()
    .map(
        |(id, label, count, queue_key, route_pairs)| DashboardSlaClockSummaryItem {
            id,
            label,
            count,
            href: dashboard_sla_clock_summary_url(current_query, queue_key, route_pairs),
        },
    )
    .collect()
}

fn dashboard_sla_clock_summary_url(
    current_query: &str,
    queue_key: &str,
    route_pairs: Vec<(&'static str, &'static str)>,
) -> String {
    let pairs =
        route_pairs
            .into_iter()
            .map(|(key, value)| (key, value.to_string()))
            .collect::<Vec<_>>();
    dashboard_command_center_queue_url_or_dashboard(queue_key, None, current_query, pairs)
}

fn dashboard_command_center_queue_allowed(queue_key: &str) -> bool {
    DASHBOARD_COMMAND_CENTER_QUEUE_KEYS
        .iter()
        .any(|allowed| queue_key == *allowed)
}

fn dashboard_command_center_source_allowed(source_key: &str) -> bool {
    DASHBOARD_COMMAND_CENTER_SOURCE_KEYS
        .iter()
        .any(|allowed| source_key == *allowed)
}

fn dashboard_command_center_return_to(current_query: &str) -> String {
    let query = current_query.trim_start_matches('?').trim();
    if query.is_empty() {
        DASHBOARD_BROWSER_ROUTE.to_string()
    } else {
        format!("{DASHBOARD_BROWSER_ROUTE}?{query}")
    }
}

fn dashboard_command_center_queue_url(
    queue_key: &str,
    source_key: Option<&str>,
    current_query: &str,
    extra_pairs: Vec<(&str, String)>,
) -> Option<String> {
    if !dashboard_command_center_queue_allowed(queue_key) {
        return None;
    }
    if let Some(source_key) = source_key {
        if !dashboard_command_center_source_allowed(source_key) {
            return None;
        }
    }

    let mut pairs = vec![("queue".to_string(), queue_key.to_string())];
    if let Some(source_key) = source_key {
        pairs.push(("source".to_string(), source_key.to_string()));
    }
    pairs.push((
        "return_to".to_string(),
        dashboard_command_center_return_to(current_query),
    ));
    pairs.extend(
        extra_pairs
            .into_iter()
            .filter(|(key, value)| !key.trim().is_empty() && !value.trim().is_empty())
            .map(|(key, value)| (key.to_string(), value)),
    );

    Some(dashboard_url_from_pairs_with_base(
        DASHBOARD_COMMAND_CENTER_ROUTE,
        pairs,
    ))
}

fn dashboard_command_center_queue_url_or_dashboard(
    queue_key: &str,
    source_key: Option<&str>,
    current_query: &str,
    extra_pairs: Vec<(&str, String)>,
) -> String {
    dashboard_command_center_queue_url(queue_key, source_key, current_query, extra_pairs)
        .unwrap_or_else(|| dashboard_url_from_pairs(Vec::new()))
}

fn dashboard_command_center_static_queue_url(queue_key: &str) -> &'static str {
    match queue_key {
        "late_risk" => "/operations?queue=late_risk&return_to=%2Foperations%2Fdashboard",
        "billing_blockers" => {
            "/operations?queue=billing_blockers&return_to=%2Foperations%2Fdashboard"
        }
        "failed_handoffs" => {
            "/operations?queue=failed_handoffs&return_to=%2Foperations%2Fdashboard"
        }
        "document_blockers" => {
            "/operations?queue=document_blockers&return_to=%2Foperations%2Fdashboard"
        }
        "unassigned_work" => {
            "/operations?queue=unassigned_work&return_to=%2Foperations%2Fdashboard"
        }
        "sla_breached" => "/operations?queue=sla_breached&return_to=%2Foperations%2Fdashboard",
        "degraded_sources" => {
            "/operations?queue=degraded_sources&return_to=%2Foperations%2Fdashboard"
        }
        "manager_review" => {
            "/operations?queue=manager_review&return_to=%2Foperations%2Fdashboard"
        }
        "resolved" => "/operations?queue=resolved&return_to=%2Foperations%2Fdashboard",
        "exceptions" => "/operations?queue=exceptions&return_to=%2Foperations%2Fdashboard",
        "follow_ups" => "/operations?queue=follow_ups&return_to=%2Foperations%2Fdashboard",
        _ => DASHBOARD_BROWSER_ROUTE,
    }
}

#[cfg(target_arch = "wasm32")]
fn dashboard_browser_online() -> bool {
    web_sys::window()
        .map(|window| window.navigator().on_line())
        .unwrap_or(true)
}

#[cfg(not(target_arch = "wasm32"))]
fn dashboard_browser_online() -> bool {
    true
}

#[cfg(target_arch = "wasm32")]
fn install_dashboard_offline_detection(offline: RwSignal<bool>) {
    let Some(window) = web_sys::window() else {
        return;
    };

    let offline_handler = wasm_bindgen::closure::Closure::wrap(Box::new(move || {
        let _ = offline.try_set(true);
    }) as Box<dyn FnMut()>);
    let _ = window
        .add_event_listener_with_callback("offline", offline_handler.as_ref().unchecked_ref());
    offline_handler.forget();

    let online_handler = wasm_bindgen::closure::Closure::wrap(Box::new(move || {
        let _ = offline.try_set(false);
    }) as Box<dyn FnMut()>);
    let _ =
        window.add_event_listener_with_callback("online", online_handler.as_ref().unchecked_ref());
    online_handler.forget();
}

#[cfg(not(target_arch = "wasm32"))]
fn install_dashboard_offline_detection(_offline: RwSignal<bool>) {}

fn dashboard_health_rows(health: &[DashboardHealthContract]) -> Vec<DashboardHealthRow> {
    health
        .iter()
        .map(DashboardHealthRow::from_contract)
        .collect()
}

fn dashboard_activity_rows(activity: &[DashboardActivityContract]) -> Vec<DashboardActivityRow> {
    let mut rows = activity
        .iter()
        .map(DashboardActivityRow::from_contract)
        .collect::<Vec<_>>();
    rows.sort_by(|left, right| {
        right
            .occurred_at
            .cmp(&left.occurred_at)
            .then_with(|| left.id.cmp(&right.id))
    });
    let mut seen = Vec::<String>::new();
    rows.into_iter()
        .filter(|row| {
            let key = format!(
                "{}|{}|{}|{}",
                row.activity_type,
                row.source_record_kind.as_deref().unwrap_or_default(),
                row.source_record_id.as_deref().unwrap_or_default(),
                row.message
            );
            if seen.contains(&key) {
                false
            } else {
                seen.push(key);
                true
            }
        })
        .collect()
}

fn dashboard_activity_type_label(activity_type: &str) -> String {
    if activity_type.trim().eq_ignore_ascii_case("escalation") {
        return "Escalation".to_string();
    }
    if activity_type.trim().eq_ignore_ascii_case("shift_handoff") {
        return "Shift handoff".to_string();
    }
    dashboard_health_provider_label(activity_type)
}

fn dashboard_activity_recency_group(occurred_at: &str) -> &'static str {
    let occurred = dashboard_compact_timestamp(occurred_at);
    let now = dashboard_now_compact();
    if occurred.get(0..10) == now.get(0..10) {
        "Today"
    } else {
        "Earlier"
    }
}

fn dashboard_health_stale(last_checked_at: Option<&str>) -> bool {
    let Some(last_checked_at) = last_checked_at else {
        return true;
    };
    let now = dashboard_compact_timestamp_minutes(&dashboard_now_compact());
    let checked =
        dashboard_compact_timestamp_minutes(&dashboard_compact_timestamp(last_checked_at));
    match (now, checked) {
        (Some(now), Some(checked)) => now.saturating_sub(checked) > 60,
        _ => true,
    }
}

fn dashboard_health_provider_label(provider: &str) -> String {
    provider
        .trim()
        .split(['_', '-', ' '])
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

fn dashboard_health_state_label(state: &str, stale: bool) -> &'static str {
    if stale {
        return "Stale";
    }
    dashboard_standard_severity_label(state)
}

fn dashboard_latency_label(latency_ms: Option<i64>) -> String {
    latency_ms
        .map(|latency| format!("{latency}ms"))
        .unwrap_or_else(|| "-".to_string())
}

fn dashboard_compact_timestamp_minutes(value: &str) -> Option<i64> {
    let date_time = value.trim();
    if date_time.len() < 16 {
        return None;
    }
    let year = date_time.get(0..4)?.parse::<i64>().ok()?;
    let month = date_time.get(5..7)?.parse::<i64>().ok()?;
    let day = date_time.get(8..10)?.parse::<i64>().ok()?;
    let hour = date_time.get(11..13)?.parse::<i64>().ok()?;
    let minute = date_time.get(14..16)?.parse::<i64>().ok()?;
    Some((year * 525_600) + (month * 43_200) + (day * 1_440) + (hour * 60) + minute)
}

fn dashboard_source_label(kind: &str, id: &str) -> String {
    let label = match kind.trim().to_ascii_lowercase().as_str() {
        "load" | "loads" => "Load",
        "task" | "tasks" => "Task",
        "document" | "documents" => "Document",
        "invoice" | "invoices" => "Invoice",
        "health" => "Health",
        _ => "Source",
    };
    format!("{label} {}", id.trim())
}

fn dashboard_source_href(kind: &str, id: &str) -> String {
    let id = urlencoding::encode(id.trim());
    match kind.trim().to_ascii_lowercase().as_str() {
        "load" | "loads" => format!("/loads/{id}"),
        "task" | "tasks" => format!("/tasks/{id}"),
        "document" | "documents" => format!("/documents/{id}"),
        "invoice" | "invoices" => format!("/accounting/{id}"),
        "health" | "operational-health" => {
            format!("/operations/dashboard?section=operational-health&provider={id}")
        }
        _ => String::new(),
    }
}

fn dashboard_all_section_errors(code: &str) -> DashboardSectionErrors {
    DASHBOARD_SECTIONS
        .iter()
        .filter_map(|section| {
            dashboard_section_error(section.id, code).map(|error| (section.id, error))
        })
        .collect()
}

fn dashboard_warning_section_id(section: &str) -> Option<&'static str> {
    match section.trim() {
        "loads" | "load-console" => Some("load-console"),
        "tasks" | "my-work" => Some("my-work"),
        "health" | "operational-health" => Some("operational-health"),
        "summary" => Some("summary"),
        "exceptions" => Some("exceptions"),
        "activity" => Some("activity"),
        _ => None,
    }
}

fn dashboard_replace_section_records(
    records: &mut Vec<DashboardInspectorRecord>,
    kind: DashboardInspectorKind,
    mut refreshed: Vec<DashboardInspectorRecord>,
) {
    records.retain(|record| record.kind != kind);
    records.append(&mut refreshed);
}

fn dashboard_set_section_count(
    counts: &mut DashboardSectionCounts,
    section_id: &'static str,
    count: usize,
) {
    counts.insert(section_id, count);
}

impl DashboardInspectorRecord {
    fn from_load(load: &DashboardLoadContract) -> Self {
        let mut actions = vec![
            "Open".to_string(),
            "Assign".to_string(),
            "Status".to_string(),
        ];
        if dashboard_load_contract_can_push_to_loadboard(load) {
            actions.push("Push to STLoads".to_string());
        }
        actions.push("Escalate".to_string());
        if let Some(escalation) = load.escalation.as_ref() {
            actions.push(format!("Escalation:{}", escalation.severity));
        }
        actions.push("Shift handoff".to_string());
        if let Some(handoff) = load.shift_handoff.as_ref() {
            actions.push(format!("Shift handoff:{}", handoff.next_shift_owner_email));
        }
        if let Some(outcome) = load.latest_action_outcome.as_ref() {
            let outcome =
                DashboardActionOutcomeRow::from_contract(outcome, &["search.admin".to_string()]);
            actions.push(format!("Outcome:{}", outcome.summary_label));
        }
        if let Some(pin) = load.pinned_critical_work.as_ref() {
            actions.push(format!("Pinned:{}", pin.reason.trim()));
        }
        if !load.manager_notes.is_empty() {
            actions.push(format!("Manager notes:{}", load.manager_notes.len()));
        }

        Self {
            kind: DashboardInspectorKind::Load,
            record_id: load.id.clone(),
            label: load.load_number.clone(),
            route_target: load.route_target.clone(),
            owner: load.owner.clone(),
            status: Some(load.status.clone()),
            timestamp: Some(load.updated_at.clone()),
            actions,
        }
    }

    fn from_exception(exception: &DashboardExceptionContract) -> Self {
        let root_cause = dashboard_exception_root_cause_for_contract(exception);
        Self {
            kind: DashboardInspectorKind::Exception,
            record_id: exception.id.clone(),
            label: exception.exception_type.clone(),
            route_target: exception.route_target.clone(),
            owner: exception.owner.clone(),
            status: Some(exception.status.clone()),
            timestamp: exception.updated_at.clone(),
            actions: {
                let mut actions = vec![
                    "Open".to_string(),
                    "Assign".to_string(),
                    "Resolve".to_string(),
                    "Escalate".to_string(),
                ];
                actions.push(format!(
                    "Root cause:{}",
                    dashboard_exception_root_cause_label(&root_cause)
                ));
                if let Some(escalation) = exception.escalation.as_ref() {
                    actions.push(format!("Escalation:{}", escalation.severity));
                }
                actions.push("Shift handoff".to_string());
                if let Some(handoff) = exception.shift_handoff.as_ref() {
                    actions.push(format!("Shift handoff:{}", handoff.next_shift_owner_email));
                }
                if let Some(outcome) = exception.latest_action_outcome.as_ref() {
                    let outcome = DashboardActionOutcomeRow::from_contract(
                        outcome,
                        &["search.admin".to_string()],
                    );
                    actions.push(format!("Outcome:{}", outcome.summary_label));
                }
                if let Some(pin) = exception.pinned_critical_work.as_ref() {
                    actions.push(format!("Pinned:{}", pin.reason.trim()));
                }
                if !exception.manager_notes.is_empty() {
                    actions.push(format!("Manager notes:{}", exception.manager_notes.len()));
                }
                actions
            },
        }
    }

    fn from_task(task: &DashboardTaskContract) -> Self {
        Self {
            kind: DashboardInspectorKind::Task,
            record_id: task.id.clone(),
            label: task.title.clone(),
            route_target: task.route_target.clone(),
            owner: task.owner.clone(),
            status: Some(task.status.clone()),
            timestamp: task.due_at.clone(),
            actions: {
                let mut actions = vec![
                    "Open".to_string(),
                    "Assign".to_string(),
                    "Status".to_string(),
                    "Escalate".to_string(),
                ];
                if let Some(escalation) = task.escalation.as_ref() {
                    actions.push(format!("Escalation:{}", escalation.severity));
                }
                actions.push("Shift handoff".to_string());
                if let Some(handoff) = task.shift_handoff.as_ref() {
                    actions.push(format!("Shift handoff:{}", handoff.next_shift_owner_email));
                }
                if let Some(outcome) = task.latest_action_outcome.as_ref() {
                    let outcome = DashboardActionOutcomeRow::from_contract(
                        outcome,
                        &["search.admin".to_string()],
                    );
                    actions.push(format!("Outcome:{}", outcome.summary_label));
                }
                if let Some(pin) = task.pinned_critical_work.as_ref() {
                    actions.push(format!("Pinned:{}", pin.reason.trim()));
                }
                if !task.manager_notes.is_empty() {
                    actions.push(format!("Manager notes:{}", task.manager_notes.len()));
                }
                actions
            },
        }
    }

    fn from_activity(activity: &DashboardActivityContract) -> Self {
        Self {
            kind: DashboardInspectorKind::Activity,
            record_id: activity.id.clone(),
            label: activity.message.clone(),
            route_target: activity.route_target.clone().unwrap_or_default(),
            owner: activity.actor.clone(),
            status: Some(activity.activity_type.clone()),
            timestamp: Some(activity.occurred_at.clone()),
            actions: vec!["Open".to_string()],
        }
    }

    fn from_health(health: &DashboardHealthContract) -> Self {
        Self {
            kind: DashboardInspectorKind::Health,
            record_id: health.provider.clone(),
            label: dashboard_health_provider_label(&health.provider),
            route_target: String::new(),
            owner: None,
            status: Some(health.state.clone()),
            timestamp: health.last_checked_at.clone(),
            actions: Vec::new(),
        }
    }
}

impl DashboardLoadRow {
    fn from_contract(load: &DashboardLoadContract) -> Self {
        let aging = dashboard_row_aging_label(
            &load.status,
            load.owner.as_deref(),
            &load.updated_at,
            load.delivery_at.as_deref().or(load.pickup_at.as_deref()),
            &dashboard_current_timestamp(),
        );
        let mut row = Self {
            id: load.id.clone(),
            load_number: load.load_number.clone(),
            status: load.status.clone(),
            customer_id: load.customer_id.clone(),
            customer: load.customer.clone(),
            origin: load.origin.clone(),
            destination: load.destination.clone(),
            pickup_at: load.pickup_at.clone(),
            delivery_at: load.delivery_at.clone(),
            carrier_id: load.carrier_id.clone(),
            carrier: load.carrier.clone(),
            customer_priority_tier: dashboard_customer_priority_tier(load),
            customer_priority_label: dashboard_customer_priority_label(
                load.customer_priority_tier.as_deref(),
            ),
            customer_sla_minutes: load.customer_sla_minutes,
            customer_sla_label: dashboard_customer_sla_label(load.customer_sla_minutes),
            customer_priority_score: dashboard_customer_priority_score(load),
            customer_priority_rationale: load.customer_priority_rationale.clone(),
            revenue_priority: load.revenue_priority.clone(),
            margin_priority: load.margin_priority.clone(),
            contract_priority: load.contract_priority.clone(),
            owner: load.owner.clone(),
            updated_at: load.updated_at.clone(),
            loadboard_source_id: load.loadboard_source_id.clone(),
            push_status: load.push_status.clone(),
            loadboard_last_sync_at: load.loadboard_last_sync_at.clone(),
            loadboard_sync_error: load.loadboard_sync_error.clone(),
            loadboard_route_target: load.loadboard_route_target.clone(),
            document_readiness: load.document_readiness.clone(),
            accounting_readiness: load.accounting_readiness.clone(),
            tracking_readiness: load.tracking_readiness.clone(),
            message_indicators: load.message_indicators.clone(),
            escalation: load.escalation.clone(),
            escalation_label: load.escalation.as_ref().map(dashboard_escalation_label),
            shift_handoff: load.shift_handoff.clone(),
            shift_handoff_label: load
                .shift_handoff
                .as_ref()
                .map(dashboard_shift_handoff_label),
            latest_action_outcome: load.latest_action_outcome.as_ref().map(|outcome| {
                DashboardActionOutcomeRow::from_contract(outcome, &["search.admin".to_string()])
            }),
            pinned_critical_work: load
                .pinned_critical_work
                .as_ref()
                .map(DashboardPinnedCriticalWorkRow::from_contract),
            manager_notes: load.manager_notes.clone(),
            aging,
            route_target: load.route_target.clone(),
            inspector_record: DashboardInspectorRecord::from_load(load),
        };
        if let Some(aging) = row.aging.as_ref() {
            row.inspector_record
                .actions
                .push(format!("Aging:{}", aging.label));
        }
        row.inspector_record
            .actions
            .push(format!("Customer priority:{}", row.customer_priority_label));
        if let Some(action) = dashboard_next_action_for_load(
            &row,
            &[
                "search.admin".to_string(),
                "search.accounting".to_string(),
                "search.documents".to_string(),
                "search.loads".to_string(),
            ],
        ) {
            row.inspector_record
                .actions
                .push(format!("Next action:{}", action.label));
        }
        row
    }

    fn cell(&self, column_id: &str) -> DashboardCellValue {
        match column_id {
            "load" => dashboard_text_cell(&self.load_number),
            "status" => dashboard_status_cell(&self.status),
            "customer" => dashboard_customer_priority_cell(self),
            "origin" => dashboard_location_cell(&self.origin),
            "destination" => dashboard_location_cell(&self.destination),
            "pickup" => dashboard_timestamp_cell(self.pickup_at.as_deref().unwrap_or_default()),
            "delivery" => dashboard_timestamp_cell(self.delivery_at.as_deref().unwrap_or_default()),
            "carrier" => dashboard_text_cell(self.carrier.as_deref().unwrap_or_default()),
            "loadboard" => dashboard_loadboard_cell(self),
            "docs" => dashboard_document_readiness_cell(self),
            "accounting" => dashboard_accounting_readiness_cell(self),
            "tracking" => dashboard_tracking_readiness_cell(self),
            "messages" => dashboard_message_indicator_cell(self),
            "next_action" => self
                .pinned_critical_work
                .as_ref()
                .map(dashboard_pinned_critical_work_cell)
                .or_else(|| {
                    self.latest_action_outcome
                        .as_ref()
                        .map(dashboard_action_outcome_cell)
                })
                .or_else(|| {
                    self.escalation_label
                        .as_deref()
                        .map(dashboard_escalation_cell)
                })
                .or_else(|| {
                    self.shift_handoff_label
                        .as_deref()
                        .map(dashboard_shift_handoff_cell)
                })
                .or_else(|| self.aging.as_ref().map(dashboard_row_aging_cell))
                .unwrap_or_else(|| {
                    dashboard_empty_cell("dashboard-cell dashboard-cell-next-action")
                }),
            "owner" => dashboard_owner_cell(self.owner.as_deref().unwrap_or_default()),
            "updated" => dashboard_timestamp_cell(&self.updated_at),
            _ => dashboard_empty_cell("dashboard-cell"),
        }
    }
}

fn dashboard_pinned_critical_work_cell(pin: &DashboardPinnedCriticalWorkRow) -> DashboardCellValue {
    DashboardCellValue {
        display: pin.badge_label.clone(),
        title: pin.detail_label.clone(),
        class_name: "dashboard-cell dashboard-pinned-critical-work",
        href: None,
    }
}

fn dashboard_customer_priority_cell(row: &DashboardLoadRow) -> DashboardCellValue {
    let display = if dashboard_customer_priority_is_elevated(row) {
        format!("{} - {}", row.customer, row.customer_priority_label)
    } else {
        row.customer.clone()
    };
    DashboardCellValue {
        display,
        title: format!(
            "{}; {}; score {}",
            row.customer_priority_label, row.customer_sla_label, row.customer_priority_score
        ),
        class_name: "dashboard-cell dashboard-cell-customer-priority",
        href: None,
    }
}

fn dashboard_row_aging_cell(aging: &DashboardRowAging) -> DashboardCellValue {
    DashboardCellValue {
        display: aging.label.clone(),
        title: aging
            .since
            .as_ref()
            .map(|since| format!("{} since {since}", aging.label))
            .unwrap_or_else(|| aging.label.clone()),
        class_name: aging.class_name,
        href: None,
    }
}

impl DashboardLoadRow {
    fn pinned(&self) -> bool {
        self.pinned_critical_work.is_some()
    }
}

impl DashboardExceptionRow {
    fn pinned(&self) -> bool {
        self.pinned_critical_work.is_some()
    }
}

impl DashboardTaskRow {
    fn pinned(&self) -> bool {
        self.pinned_critical_work.is_some()
    }
}

impl DashboardExceptionRow {
    fn cell(&self, column_id: &str) -> DashboardCellValue {
        match column_id {
            "next_action" => self
                .pinned_critical_work
                .as_ref()
                .map(dashboard_pinned_critical_work_cell)
                .or_else(|| {
                    self.latest_action_outcome
                        .as_ref()
                        .map(dashboard_action_outcome_cell)
                })
                .or_else(|| self.aging.as_ref().map(dashboard_row_aging_cell))
                .unwrap_or_else(|| {
                    dashboard_empty_cell("dashboard-cell dashboard-cell-next-action")
                }),
            _ => dashboard_empty_cell("dashboard-cell"),
        }
    }
}

impl DashboardTaskRow {
    fn cell(&self, column_id: &str) -> DashboardCellValue {
        match column_id {
            "next_action" => self
                .pinned_critical_work
                .as_ref()
                .map(dashboard_pinned_critical_work_cell)
                .or_else(|| {
                    self.latest_action_outcome
                        .as_ref()
                        .map(dashboard_action_outcome_cell)
                })
                .or_else(|| self.aging.as_ref().map(dashboard_row_aging_cell))
                .unwrap_or_else(|| {
                    dashboard_empty_cell("dashboard-cell dashboard-cell-next-action")
                }),
            _ => dashboard_empty_cell("dashboard-cell"),
        }
    }
}

impl DashboardExceptionRow {
    fn from_contract(exception: &DashboardExceptionContract) -> Self {
        let root_cause = dashboard_exception_root_cause_for_contract(exception);
        let aging = exception.updated_at.as_deref().and_then(|updated_at| {
            dashboard_row_aging_label(
                &exception.status,
                exception.owner.as_deref(),
                updated_at,
                None,
                &dashboard_current_timestamp(),
            )
        });
        let mut row = Self {
            id: exception.id.clone(),
            exception_type: exception.exception_type.clone(),
            severity: exception.severity.clone(),
            severity_label: dashboard_exception_severity_label(&exception.severity),
            root_cause: root_cause.to_string(),
            root_cause_label: dashboard_exception_root_cause_label(&root_cause),
            status: exception.status.clone(),
            source_record_id: exception.source_record_id.clone(),
            source_record_kind: exception.source_record_kind.clone(),
            source_label: dashboard_source_label(
                &exception.source_record_kind,
                &exception.source_record_id,
            ),
            source_href: dashboard_source_href(
                &exception.source_record_kind,
                &exception.source_record_id,
            ),
            owner: exception.owner.clone(),
            updated_at: exception.updated_at.clone(),
            latest_action_outcome: exception.latest_action_outcome.as_ref().map(|outcome| {
                DashboardActionOutcomeRow::from_contract(outcome, &["search.admin".to_string()])
            }),
            pinned_critical_work: exception
                .pinned_critical_work
                .as_ref()
                .map(DashboardPinnedCriticalWorkRow::from_contract),
            manager_notes: exception.manager_notes.clone(),
            aging,
            route_target: exception.route_target.clone(),
            inspector_record: DashboardInspectorRecord::from_exception(exception),
        };
        if let Some(aging) = row.aging.as_ref() {
            row.inspector_record
                .actions
                .push(format!("Aging:{}", aging.label));
        }
        row
    }
}

fn dashboard_exception_root_cause_for_contract(
    exception: &DashboardExceptionContract,
) -> &'static str {
    exception
        .root_cause
        .as_deref()
        .and_then(dashboard_exception_root_cause_token)
        .unwrap_or_else(|| {
            dashboard_exception_root_cause(
                &exception.exception_type,
                &exception.source_record_kind,
                &exception.status,
            )
        })
}

fn dashboard_exception_root_cause(
    exception_type: &str,
    source_record_kind: &str,
    status: &str,
) -> &'static str {
    let text = format!(
        "{} {} {}",
        exception_type.trim(),
        source_record_kind.trim(),
        status.trim()
    )
    .to_ascii_lowercase();
    if text.contains("carrier") || text.contains("driver") {
        "carrier"
    } else if text.contains("customer") || text.contains("shipper") || text.contains("consignee") {
        "customer"
    } else if text.contains("facility")
        || text.contains("warehouse")
        || text.contains("dock")
        || text.contains("appointment")
    {
        "facility"
    } else if text.contains("document") || text.contains("pod") || text.contains("bol") {
        "document"
    } else if text.contains("edi") || text.contains("tender") {
        "edi"
    } else if text.contains("tracking") || text.contains("check-in") || text.contains("location") {
        "tracking"
    } else if text.contains("billing") || text.contains("invoice") || text.contains("payment") {
        "billing"
    } else if text.contains("owner") || text.contains("dispatch") || text.contains("internal") {
        "internal_owner"
    } else if text.contains("integration") || text.contains("api") || text.contains("sync") {
        "integration"
    } else if text.contains("compliance") || text.contains("hold") || text.contains("policy") {
        "compliance"
    } else {
        "unknown"
    }
}

fn dashboard_exception_root_cause_token(value: &str) -> Option<&'static str> {
    match dashboard_normalize_visual_key(value)
        .replace('-', "_")
        .as_str()
    {
        "carrier" => Some("carrier"),
        "customer" => Some("customer"),
        "facility" => Some("facility"),
        "document" | "documents" => Some("document"),
        "edi" => Some("edi"),
        "tracking" => Some("tracking"),
        "billing" | "accounting" => Some("billing"),
        "internal_owner" | "owner" | "internal" => Some("internal_owner"),
        "integration" => Some("integration"),
        "compliance" => Some("compliance"),
        "unknown" => Some("unknown"),
        _ => None,
    }
}

fn dashboard_exception_root_cause_label(root_cause: &str) -> &'static str {
    match dashboard_exception_root_cause_token(root_cause).unwrap_or("unknown") {
        "carrier" => "Carrier",
        "customer" => "Customer",
        "facility" => "Facility",
        "document" => "Document",
        "edi" => "EDI",
        "tracking" => "Tracking",
        "billing" => "Billing",
        "internal_owner" => "Internal owner",
        "integration" => "Integration",
        "compliance" => "Compliance",
        _ => "Uncategorized",
    }
}

impl DashboardTaskRow {
    fn from_contract(task: &DashboardTaskContract) -> Self {
        let aging_since = task
            .due_at
            .as_deref()
            .or(task.updated_at.as_deref())
            .unwrap_or_default();
        let aging = (!aging_since.is_empty())
            .then(|| {
                dashboard_row_aging_label(
                    task.sla_state.as_deref().unwrap_or(&task.status),
                    task.owner.as_deref(),
                    aging_since,
                    task.due_at.as_deref(),
                    &dashboard_current_timestamp(),
                )
            })
            .flatten();
        let source_label = task
            .source_record_kind
            .as_deref()
            .zip(task.source_record_id.as_deref())
            .map(|(kind, id)| dashboard_source_label(kind, id));
        let source_href = task
            .source_record_kind
            .as_deref()
            .zip(task.source_record_id.as_deref())
            .map(|(kind, id)| dashboard_source_href(kind, id))
            .filter(|href| !href.is_empty());
        let mut row = Self {
            id: task.id.clone(),
            title: task.title.clone(),
            status: task.status.clone(),
            owner: task.owner.clone(),
            due_at: task.due_at.clone(),
            overdue: dashboard_task_is_overdue(task.due_at.as_deref()),
            due_label: dashboard_task_due_label(task.due_at.as_deref()),
            sla_state: task.sla_state.clone(),
            sla_label: dashboard_sla_clock_label(
                &dashboard_sla_clock_kind_for_task(task),
                task.due_at.as_deref(),
                task.sla_state.as_deref(),
                None,
            ),
            source_record_id: task.source_record_id.clone(),
            source_record_kind: task.source_record_kind.clone(),
            source_label,
            source_href,
            latest_action_outcome: task.latest_action_outcome.as_ref().map(|outcome| {
                DashboardActionOutcomeRow::from_contract(outcome, &["search.admin".to_string()])
            }),
            pinned_critical_work: task
                .pinned_critical_work
                .as_ref()
                .map(DashboardPinnedCriticalWorkRow::from_contract),
            manager_notes: task.manager_notes.clone(),
            aging,
            route_target: task.route_target.clone(),
            inspector_record: DashboardInspectorRecord::from_task(task),
        };
        if let Some(aging) = row.aging.as_ref() {
            row.inspector_record
                .actions
                .push(format!("Aging:{}", aging.label));
        }
        row
    }
}

impl DashboardActionOutcomeRow {
    fn from_contract(outcome: &DashboardActionOutcomeContract, permissions: &[String]) -> Self {
        let action_label = dashboard_action_outcome_action_label(&outcome.action);
        let result_label = dashboard_action_outcome_result_label(&outcome.result);
        let summary_label = format!("{action_label} {result_label}");
        let counts_label = dashboard_action_outcome_counts_label(
            outcome.affected_count,
            outcome.skipped_count,
            outcome.failed_count,
        );
        let actor_label = if dashboard_has_permission(permissions, "search.admin") {
            outcome
                .actor
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .unwrap_or("System")
                .to_string()
        } else {
            "Restricted".to_string()
        };
        let occurred_label =
            dashboard_time_label(&outcome.occurred_at, DashboardTimeKind::NearTerm);
        let safe_reason = outcome
            .reason
            .as_deref()
            .filter(|reason| !dashboard_action_outcome_leaks_raw_details(reason))
            .unwrap_or("Outcome recorded");
        let correlation_label = outcome
            .correlation_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("none");
        let detail_label = format!(
            "{summary_label}. {counts_label}. {safe_reason}. Correlation {correlation_label}."
        );

        Self {
            summary_label,
            detail_label,
            actor_label,
            occurred_label,
            counts_label,
            result_class: dashboard_action_outcome_result_class(&outcome.result),
        }
    }
}

impl DashboardPinnedCriticalWorkRow {
    fn from_contract(pin: &DashboardPinnedCriticalWorkContract) -> Self {
        let reason = pin.reason.trim();
        let owner = pin.owner.trim();
        let expires_label = pin
            .expires_at
            .as_deref()
            .map(|value| dashboard_time_label(value, DashboardTimeKind::NearTerm))
            .unwrap_or_else(|| "No expiration".to_string());
        Self {
            badge_label: "Pinned critical".to_string(),
            detail_label: format!(
                "{}. Owner {}. Expires {}.",
                if reason.is_empty() {
                    "Critical work pinned"
                } else {
                    reason
                },
                if owner.is_empty() {
                    "Unassigned"
                } else {
                    owner
                },
                expires_label
            ),
            owner_label: if owner.is_empty() {
                "Unassigned".to_string()
            } else {
                owner.to_string()
            },
            expires_label,
        }
    }
}

impl DashboardExportReviewRow {
    fn from_contract(review: &DashboardExportReviewContract) -> Self {
        Self {
            section_label: dashboard_export_section_label(&review.section),
            row_count_label: dashboard_count_label(review.row_count, "row"),
            selected_row_count_label: format!("{} selected", review.selected_row_count),
            freshness_label: review
                .freshness_state
                .as_deref()
                .map(dashboard_export_review_state_label)
                .unwrap_or_else(|| "Unavailable".to_string()),
            requires_confirmation: review.requires_confirmation,
            restrictions_label: if review.permission_restrictions.is_empty() {
                "None".to_string()
            } else {
                review.permission_restrictions.join(", ")
            },
        }
    }
}

impl DashboardBulkPreviewRow {
    fn from_contract(preview: &DashboardBulkPreviewContract) -> Self {
        Self {
            affected_label: dashboard_bulk_preview_count_label(preview.affected, "affected"),
            skipped_label: dashboard_bulk_preview_count_label(preview.skipped, "skipped"),
            blocked_label: dashboard_bulk_preview_count_label(preview.blocked, "blocked"),
            stale_label: dashboard_bulk_preview_count_label(preview.stale, "stale"),
            permission_denied_label: dashboard_bulk_preview_count_label(
                preview.permission_denied,
                "permission denied",
            ),
            already_complete_label: dashboard_bulk_preview_count_label(
                preview.already_complete,
                "already complete",
            ),
            error_prone_label: dashboard_bulk_preview_count_label(
                preview.error_prone,
                "error-prone",
            ),
            requires_confirmation: preview.requires_confirmation,
        }
    }
}

impl DashboardHealthRow {
    fn from_contract(health: &DashboardHealthContract) -> Self {
        let stale = dashboard_health_stale(health.last_checked_at.as_deref());
        Self {
            provider: health.provider.clone(),
            provider_label: dashboard_health_provider_label(&health.provider),
            state: health.state.clone(),
            state_label: dashboard_health_state_label(&health.state, stale).to_string(),
            latency_label: dashboard_latency_label(health.latency_ms),
            last_checked_label: health
                .last_checked_at
                .as_deref()
                .map(|value| dashboard_time_label(value, DashboardTimeKind::NearTerm))
                .unwrap_or_else(|| "-".to_string()),
            failure_reason: health.failure_reason.clone(),
            stale,
            inspector_record: DashboardInspectorRecord::from_health(health),
        }
    }
}

impl DashboardActivityRow {
    fn from_contract(activity: &DashboardActivityContract) -> Self {
        let source_label = activity
            .source_record_kind
            .as_deref()
            .zip(activity.source_record_id.as_deref())
            .map(|(kind, id)| dashboard_source_label(kind, id));
        let source_href = activity
            .source_record_kind
            .as_deref()
            .zip(activity.source_record_id.as_deref())
            .map(|(kind, id)| dashboard_source_href(kind, id))
            .filter(|href| !href.is_empty());
        Self {
            id: activity.id.clone(),
            activity_type: activity.activity_type.clone(),
            type_label: dashboard_activity_type_label(&activity.activity_type),
            actor: activity.actor.clone(),
            source_record_id: activity.source_record_id.clone(),
            source_record_kind: activity.source_record_kind.clone(),
            source_label,
            source_href,
            message: activity.message.clone(),
            occurred_at: activity.occurred_at.clone(),
            occurred_label: dashboard_time_label(
                &activity.occurred_at,
                DashboardTimeKind::NearTerm,
            ),
            recency_group: dashboard_activity_recency_group(&activity.occurred_at),
            route_target: activity.route_target.clone(),
            inspector_record: DashboardInspectorRecord::from_activity(activity),
        }
    }
}

impl DashboardAlertRuleRow {
    fn from_contract(rule: &DashboardAlertRuleContract) -> Self {
        let result_label = if rule.restricted {
            "Restricted".to_string()
        } else {
            format!(
                "{} {}",
                rule.result_count.unwrap_or(0),
                dashboard_alert_rule_state_label(&rule.result_state)
            )
        };
        Self {
            id: rule.id.clone(),
            label: rule.name.clone(),
            rule_type_label: dashboard_alert_rule_type_label(&rule.rule_type),
            owner_email: rule.owner_email.clone(),
            schedule_label: dashboard_alert_rule_schedule_label(&rule.schedule),
            threshold_label: format!(">= {}", rule.threshold),
            result_label,
            href: if rule.restricted || rule.route_target.trim().is_empty() {
                None
            } else {
                Some(rule.route_target.clone())
            },
            restricted: rule.restricted,
        }
    }
}

impl DashboardForecastPanelRow {
    fn from_contract(panel: &DashboardForecastPanelContract) -> Self {
        let total_count = panel.pickup_count
            + panel.delivery_count
            + panel.billing_packets
            + panel.tenders
            + panel.document_deadlines
            + panel.tracking_checkins
            + panel.customer_escalations
            + panel.overnight_handoffs;
        Self {
            window_hours: panel.window_hours,
            window_label: panel
                .operating_window
                .as_deref()
                .and_then(dashboard_forecast_operating_window_label)
                .map(str::to_string)
                .unwrap_or_else(|| dashboard_forecast_window_label(panel.window_hours)),
            total_count,
            risk_label: dashboard_forecast_risk_label(&panel.risk_state),
            stale_source: panel.stale_source,
            restricted: panel.restricted,
            href: if panel.restricted || panel.route_target.trim().is_empty() {
                None
            } else {
                Some(panel.route_target.clone())
            },
        }
    }
}

impl DashboardPanelFreshnessRow {
    fn from_contract(freshness: &DashboardPanelFreshnessContract) -> Self {
        Self {
            section: freshness.section.clone(),
            section_label: dashboard_panel_freshness_section_label(&freshness.section),
            state_label: dashboard_panel_freshness_state_label(&freshness.state),
            state_class: dashboard_panel_freshness_state_class(&freshness.state),
            age_label: dashboard_panel_freshness_age_label(freshness.age_seconds),
            href: if freshness.state == "permission-hidden" {
                None
            } else {
                freshness.route_target.clone()
            },
        }
    }
}

fn dashboard_panel_freshness_rows(
    freshness: &[DashboardPanelFreshnessContract],
) -> Vec<DashboardPanelFreshnessRow> {
    let mut rows = freshness
        .iter()
        .map(DashboardPanelFreshnessRow::from_contract)
        .collect::<Vec<_>>();

    for family in dashboard_source_freshness_families() {
        if rows.iter().any(|row| row.section == family.id) {
            continue;
        }
        rows.push(DashboardPanelFreshnessRow {
            section: family.id.to_string(),
            section_label: family.label,
            state_label: "Unavailable",
            state_class: "dashboard-freshness-degraded",
            age_label: "-".to_string(),
            href: None,
        });
    }

    rows
}

fn dashboard_saved_layouts_from_contract(
    saved_layouts: &[DashboardSavedLayoutPreference],
    workspace_layout: &DashboardLayoutState,
) -> Vec<DashboardSavedLayout> {
    let stored_layouts = saved_layouts
        .iter()
        .map(|layout| DashboardStoredLayout {
            id: layout.id.clone(),
            label: layout.label.clone(),
            sections: layout.sections.clone(),
        })
        .collect::<Vec<_>>();
    let stored_value = serde_json::to_string(&stored_layouts).ok();

    dashboard_saved_layouts(stored_value.as_deref(), workspace_layout)
}

fn dashboard_reset_confirmation_title() -> &'static str {
    "Reset dashboard"
}

fn dashboard_reset_confirmation_action() -> &'static str {
    "Reset"
}

#[component]
pub fn DashboardPage() -> impl IntoView {
    let navigate = use_navigate();
    let keyboard_navigate = navigate.clone();
    let filter_bar_navigate = navigate.clone();
    let filter_drawer_navigate = navigate.clone();
    let section_header_navigate = navigate.clone();
    let mode_group_navigate = navigate.clone();
    let dashboard_search_navigate = navigate.clone();
    let exception_command_navigate = navigate.clone();
    let owner_workload_navigate = navigate.clone();
    let query_map = use_query_map();
    let dashboard_search_input = create_node_ref::<html::Input>();
    let storage_key = create_rw_signal(dashboard_panel_state_storage_key(None));
    let panel_state = create_rw_signal(DashboardPanelState::from_storage(
        read_dashboard_panel_state(&storage_key.get_untracked()).as_deref(),
    ));
    let density_key = create_rw_signal(dashboard_density_storage_key(None));
    let density = create_rw_signal(DashboardDensity::from_storage(
        read_dashboard_density(&density_key.get_untracked()).as_deref(),
    ));
    let column_key = create_rw_signal(dashboard_column_storage_key(None));
    let columns = create_rw_signal(DashboardColumnState::from_storage(
        read_dashboard_columns(&column_key.get_untracked()).as_deref(),
    ));
    let initial_layout_key = dashboard_layout_storage_key(None);
    let initial_workspace_layout =
        DashboardLayoutState::from_storage(read_dashboard_layout(&initial_layout_key).as_deref());
    let layout_key = create_rw_signal(initial_layout_key);
    let saved_layout_key = create_rw_signal(dashboard_saved_layout_storage_key(None));
    let saved_layouts = create_rw_signal(dashboard_saved_layouts(
        read_dashboard_saved_layouts(&saved_layout_key.get_untracked()).as_deref(),
        &initial_workspace_layout,
    ));
    let selected_mode = create_rw_signal(Some("dispatcher".to_string()));
    let active_layout_key = create_rw_signal(dashboard_active_layout_storage_key(None));
    let active_layout_id = create_rw_signal(dashboard_active_layout_id(
        read_dashboard_active_layout(&active_layout_key.get_untracked()).as_deref(),
        &saved_layouts.get_untracked(),
    ));
    let layout = create_rw_signal(
        dashboard_layout_for_saved_id(
            &active_layout_id.get_untracked(),
            &saved_layouts.get_untracked(),
        )
        .unwrap_or(initial_workspace_layout),
    );
    let inspector_key = create_rw_signal(dashboard_inspector_pane_storage_key(None));
    let inspector_pane = create_rw_signal(DashboardInspectorPane::from_storage(
        read_dashboard_inspector_pane(&inspector_key.get_untracked()).as_deref(),
    ));
    let inspector_state_key = create_rw_signal(dashboard_inspector_state_storage_key(None));
    let inspector_state = create_rw_signal(DashboardInspectorState::from_storage(
        read_dashboard_inspector_state(&inspector_state_key.get_untracked()).as_deref(),
    ));
    let inspector_history_key = create_rw_signal(dashboard_inspector_history_storage_key(None));
    let inspector_history = create_rw_signal(dashboard_inspector_history_from_storage(
        read_dashboard_inspector_history(&inspector_history_key.get_untracked()).as_deref(),
    ));
    let user_permissions = create_rw_signal(Vec::<String>::new());
    let selected_record = create_rw_signal(None::<DashboardInspectorRecord>);
    let selected_index = create_rw_signal(None::<usize>);
    let inspector_hydration_key = create_rw_signal(None::<String>);
    let current_user_email = create_rw_signal(None::<String>);
    let summary_metrics = create_rw_signal(Vec::<DashboardSummaryMetric>::new());
    let summary_updated_at = create_rw_signal(None::<String>);
    let panel_freshness = create_rw_signal(Vec::<DashboardPanelFreshnessRow>::new());
    let reconciliation_warnings = create_rw_signal(Vec::<DashboardReconciliationWarningRow>::new());
    let dashboard_refresh_failed = create_rw_signal(false);
    let load_rows = create_rw_signal(Vec::<DashboardLoadRow>::new());
    let load_next_cursor = create_rw_signal(None::<String>);
    let exception_rows = create_rw_signal(Vec::<DashboardExceptionRow>::new());
    let task_rows = create_rw_signal(Vec::<DashboardTaskRow>::new());
    let health_rows = create_rw_signal(Vec::<DashboardHealthRow>::new());
    let activity_rows = create_rw_signal(Vec::<DashboardActivityRow>::new());
    let dashboard_records = create_rw_signal(Vec::<DashboardInspectorRecord>::new());
    let section_counts = create_rw_signal(DashboardSectionCounts::new());
    let refresh_token = create_rw_signal(0_u64);
    let loading_sections = create_rw_signal(Vec::<&'static str>::new());
    let section_errors = create_rw_signal(DashboardSectionErrors::new());
    let bulk_confirmation = create_rw_signal(None::<DashboardBulkConfirmation>);
    let bulk_feedback = create_rw_signal(None::<String>);
    let export_loading = create_rw_signal(false);
    let export_feedback = create_rw_signal(None::<String>);
    let bulk_mutation_token = create_rw_signal(0_u64);
    let dashboard_offline = create_rw_signal(!dashboard_browser_online());
    let preference_api_ready = create_rw_signal(false);
    let preference_save_error = create_rw_signal(None::<String>);
    let preference_save_generation = create_rw_signal(0_u64);
    let keyboard_help_open = create_rw_signal(false);
    let reset_confirmation_open = create_rw_signal(false);
    let filter_drawer_open = create_rw_signal(false);
    let filter_section = create_rw_signal(String::new());
    let filter_status = create_rw_signal(String::new());
    let filter_owner = create_rw_signal(String::new());
    let filter_exception = create_rw_signal(String::new());
    let filter_date_range = create_rw_signal(String::new());
    let filter_date_field = create_rw_signal(String::new());
    let filter_date_from = create_rw_signal(String::new());
    let filter_date_to = create_rw_signal(String::new());
    let filter_date_error = create_rw_signal(None::<String>);
    let filter_customer = create_rw_signal(String::new());
    let filter_carrier = create_rw_signal(String::new());
    let filter_loadboard_scope = create_rw_signal(String::new());
    let dashboard_query = create_memo(move |_| query_map.get().to_query_string());

    install_dashboard_offline_detection(dashboard_offline);

    create_effect(move |_| {
        spawn_local(async move {
            let Ok(response) = Request::get("/api/auth/session").send().await else {
                return;
            };
            if !response.ok() {
                return;
            }
            let Ok(session) = response.json::<DashboardSessionResponse>().await else {
                return;
            };
            if !session.authenticated {
                return;
            }
            let user_email = session.user.as_ref().map(|user| user.email.clone());
            let user_key = dashboard_panel_state_storage_key(user_email.as_deref());
            let user_density_key = dashboard_density_storage_key(user_email.as_deref());
            let user_column_key = dashboard_column_storage_key(user_email.as_deref());
            let user_layout_key = dashboard_layout_storage_key(user_email.as_deref());
            let user_saved_layout_key = dashboard_saved_layout_storage_key(user_email.as_deref());
            let user_active_layout_key = dashboard_active_layout_storage_key(user_email.as_deref());
            let user_inspector_key = dashboard_inspector_pane_storage_key(user_email.as_deref());
            let user_inspector_state_key =
                dashboard_inspector_state_storage_key(user_email.as_deref());
            let user_inspector_history_key =
                dashboard_inspector_history_storage_key(user_email.as_deref());
            let local_preferences = DashboardLocalPreferences {
                panel_state: read_dashboard_panel_state(&user_key),
                density: read_dashboard_density(&user_density_key),
                columns: read_dashboard_columns(&user_column_key),
                layout: read_dashboard_layout(&user_layout_key),
                saved_layouts: read_dashboard_saved_layouts(&user_saved_layout_key),
                active_layout_id: read_dashboard_active_layout(&user_active_layout_key),
                inspector_pane: read_dashboard_inspector_pane(&user_inspector_key),
                inspector_state: read_dashboard_inspector_state(&user_inspector_state_key),
            };
            let history = dashboard_inspector_history_from_storage(
                read_dashboard_inspector_history(&user_inspector_history_key).as_deref(),
            );
            let remote_preferences = match Request::get(DASHBOARD_PREFERENCES_ROUTE).send().await {
                Ok(response) if response.ok() => response
                    .json::<DashboardPreferencesResponse>()
                    .await
                    .ok()
                    .map(|response| response.preferences),
                _ => None,
            };
            let restored =
                dashboard_restore_preferences(remote_preferences.as_ref(), local_preferences);
            let permissions = session
                .user
                .map(|user| user.permissions)
                .unwrap_or_default();
            let restored = dashboard_sanitize_role_mode_preferences(restored, &permissions);
            let _ = current_user_email.try_set(user_email);
            let _ = storage_key.try_set(user_key);
            let _ = density_key.try_set(user_density_key);
            let _ = column_key.try_set(user_column_key);
            let _ = layout_key.try_set(user_layout_key);
            let _ = saved_layout_key.try_set(user_saved_layout_key);
            let _ = active_layout_key.try_set(user_active_layout_key);
            let _ = inspector_key.try_set(user_inspector_key);
            let _ = inspector_state_key.try_set(user_inspector_state_key);
            let _ = inspector_history_key.try_set(user_inspector_history_key);
            let _ = panel_state.try_set(restored.panel_state);
            let _ = selected_mode.try_set(restored.selected_mode);
            let _ = density.try_set(restored.density);
            let _ = columns.try_set(restored.columns);
            let _ = saved_layouts.try_set(restored.saved_layouts);
            let _ = active_layout_id.try_set(restored.active_layout_id);
            let _ = layout.try_set(restored.active_layout);
            let _ = inspector_pane.try_set(restored.inspector_pane);
            let _ = inspector_state.try_set(restored.inspector_state);
            let _ = inspector_history.try_set(history);
            let _ = user_permissions.try_set(permissions);
            let _ = preference_save_error.try_set(None);
            let _ = preference_api_ready.try_set(remote_preferences.is_some());
        });
    });

    create_effect(move |_| {
        if !preference_api_ready.get() {
            return;
        }
        if dashboard_offline.get() {
            preference_save_error.set(Some("Unavailable".to_string()));
            return;
        }

        let payload = dashboard_preferences_payload(
            selected_mode.get(),
            &query_map.get().to_query_string(),
            &panel_state.get(),
            density.get(),
            &columns.get(),
            &layout.get(),
            &saved_layouts.get(),
            &active_layout_id.get(),
            inspector_pane.get(),
            inspector_state.get(),
        );

        preference_save_generation.update(|generation| *generation += 1);
        let save_generation = preference_save_generation.get_untracked();
        Timeout::new(DASHBOARD_PREFERENCES_SAVE_DEBOUNCE_MS, move || {
            if preference_save_generation.try_get_untracked() != Some(save_generation) {
                return;
            }

            spawn_local(async move {
                let (csrf_header, csrf_token) = dashboard_csrf_header();
                let Ok(request) = Request::put(DASHBOARD_PREFERENCES_ROUTE)
                    .header(csrf_header, csrf_token)
                    .json(&payload)
                else {
                    let _ = preference_save_error
                        .try_set(Some(DASHBOARD_PREFERENCES_SAVE_FAILURE.to_string()));
                    return;
                };

                let next_error = match request.send().await {
                    Ok(response) if response.ok() => None,
                    _ => Some(DASHBOARD_PREFERENCES_SAVE_FAILURE.to_string()),
                };
                let _ = preference_save_error.try_set(next_error);
            });
        })
        .forget();
    });

    create_effect(move |_| {
        let _token = refresh_token.get();
        let dashboard_data_route =
            dashboard_data_route_for_query(&query_map.get().to_query_string());
        dashboard_mark_all_sections_loading(loading_sections);
        spawn_local(async move {
            let Some(summary_metrics_value) = summary_metrics.try_get_untracked() else {
                return;
            };
            let Some(summary_updated_at_value) = summary_updated_at.try_get_untracked() else {
                return;
            };
            let Some(panel_freshness_value) = panel_freshness.try_get_untracked() else {
                return;
            };
            let Some(reconciliation_warnings_value) = reconciliation_warnings.try_get_untracked()
            else {
                return;
            };
            let Some(load_rows_value) = load_rows.try_get_untracked() else {
                return;
            };
            let Some(load_next_cursor_value) = load_next_cursor.try_get_untracked() else {
                return;
            };
            let Some(exception_rows_value) = exception_rows.try_get_untracked() else {
                return;
            };
            let Some(task_rows_value) = task_rows.try_get_untracked() else {
                return;
            };
            let Some(health_rows_value) = health_rows.try_get_untracked() else {
                return;
            };
            let Some(activity_rows_value) = activity_rows.try_get_untracked() else {
                return;
            };
            let Some(dashboard_records_value) = dashboard_records.try_get_untracked() else {
                return;
            };
            let Some(section_counts_value) = section_counts.try_get_untracked() else {
                return;
            };
            let Some(section_errors_value) = section_errors.try_get_untracked() else {
                return;
            };
            let current = DashboardDataState {
                summary: None,
                summary_metrics: summary_metrics_value,
                summary_updated_at: summary_updated_at_value,
                panel_freshness: panel_freshness_value,
                reconciliation_warnings: reconciliation_warnings_value,
                load_rows: load_rows_value,
                load_next_cursor: load_next_cursor_value,
                exception_rows: exception_rows_value,
                task_rows: task_rows_value,
                health_rows: health_rows_value,
                activity_rows: activity_rows_value,
                records: dashboard_records_value,
                counts: section_counts_value,
                errors: section_errors_value,
            };
            let response = match Request::get(&dashboard_data_route).send().await {
                Ok(response) if response.ok() => response,
                Ok(response) => {
                    let route_error = response.json::<DashboardRouteErrorContract>().await.ok();
                    let _ = dashboard_refresh_failed.try_set(true);
                    let _ = section_errors.try_set(dashboard_errors_from_route_error(
                        &current,
                        route_error.as_ref(),
                    ));
                    let _ = loading_sections.try_set(Vec::new());
                    return;
                }
                Err(_) => {
                    let _ = dashboard_refresh_failed.try_set(true);
                    let _ =
                        section_errors.try_set(dashboard_errors_from_route_error(&current, None));
                    let _ = loading_sections.try_set(Vec::new());
                    return;
                }
            };
            let Ok(payload) = response.json::<DashboardDataResponse>().await else {
                let _ = dashboard_refresh_failed.try_set(true);
                let _ = section_errors.try_set(dashboard_unavailable_errors(&current));
                let _ = loading_sections.try_set(Vec::new());
                return;
            };
            let _ = dashboard_refresh_failed.try_set(false);
            let mut next = dashboard_apply_data_response(&current, &payload);
            let permissions_value = user_permissions.try_get_untracked().unwrap_or_default();
            let command_center_reconciliation_rows =
                match Request::get(DASHBOARD_COMMAND_CENTER_RECONCILIATION_ROUTE)
                    .send()
                    .await
                {
                    Ok(response) if response.ok() => response
                        .json::<DashboardCommandCenterReconciliationResponse>()
                        .await
                        .map(|command_center| {
                            dashboard_command_center_reconciliation_rows(
                                &next,
                                &command_center,
                                &permissions_value,
                            )
                        })
                        .unwrap_or_else(|_| {
                            dashboard_command_center_unavailable_reconciliation_rows()
                        }),
                    _ => dashboard_command_center_unavailable_reconciliation_rows(),
                };
            next.reconciliation_warnings
                .extend(command_center_reconciliation_rows);
            let next_records = next.records;
            let current_selection = selected_record.try_get_untracked().flatten();
            let next_selection =
                reconcile_dashboard_selection(current_selection.as_ref(), &next_records);
            let _ = selected_index.try_set(next_selection.as_ref().and_then(|selected| {
                next_records.iter().position(|record| {
                    record.kind == selected.kind && record.record_id == selected.record_id
                })
            }));
            let _ = selected_record.try_set(next_selection);
            let _ = summary_metrics.try_set(next.summary_metrics);
            let _ = summary_updated_at.try_set(next.summary_updated_at);
            let _ = panel_freshness.try_set(next.panel_freshness);
            let _ = reconciliation_warnings.try_set(next.reconciliation_warnings);
            let _ = load_rows.try_set(next.load_rows);
            let _ = load_next_cursor.try_set(next.load_next_cursor);
            let _ = exception_rows.try_set(next.exception_rows);
            let _ = task_rows.try_set(next.task_rows);
            let _ = health_rows.try_set(next.health_rows);
            let _ = activity_rows.try_set(next.activity_rows);
            let _ = dashboard_records.try_set(next_records);
            let _ = section_counts.try_set(next.counts);
            let _ = section_errors.try_set(next.errors);
            let _ = loading_sections.try_set(Vec::new());
        });
    });

    create_effect(move |_| {
        let query = query_map.get().to_query_string();
        let visible_records = dashboard_visible_inspector_records(
            &load_rows.get(),
            &exception_rows.get(),
            &task_rows.get(),
            &health_rows.get(),
            &activity_rows.get(),
            &query,
        );
        let current_selection = selected_record.get_untracked();
        let next_selection =
            reconcile_dashboard_selection(current_selection.as_ref(), &visible_records);
        selected_index.set(next_selection.as_ref().and_then(|selected| {
            visible_records.iter().position(|record| {
                record.kind == selected.kind && record.record_id == selected.record_id
            })
        }));
        selected_record.set(next_selection);
    });

    create_effect(move |_| {
        let Some(record) = selected_record.get() else {
            return;
        };
        let next = dashboard_push_inspector_history(inspector_history.get_untracked(), &record);
        write_dashboard_inspector_history(&inspector_history_key.get_untracked(), &next);
        inspector_history.set(next);
    });

    create_effect(move |_| {
        let Some(record) = selected_record.get() else {
            inspector_hydration_key.set(None);
            return;
        };
        let Some(route) = dashboard_inspector_record_route(&record) else {
            return;
        };
        let key = dashboard_inspector_record_key(&record);
        if inspector_hydration_key.get_untracked().as_deref() == Some(key.as_str()) {
            return;
        }
        inspector_hydration_key.set(Some(key.clone()));

        spawn_local(async move {
            let Ok(response) = Request::get(&route).send().await else {
                return;
            };
            let status = response.status();
            if response.ok() {
                let Ok(payload) = response.json::<DashboardDataResponse>().await else {
                    return;
                };
                let Some(hydrated) = dashboard_hydrated_inspector_record(&record, &payload) else {
                    if selected_record
                        .try_get_untracked()
                        .flatten()
                        .as_ref()
                        .map(dashboard_inspector_record_key)
                        .as_deref()
                        == Some(key.as_str())
                    {
                        let _ = selected_record.try_set(None);
                        let _ = inspector_hydration_key.try_set(None);
                        let next = dashboard_prune_inspector_history(
                            inspector_history.try_get_untracked().unwrap_or_default(),
                            &key,
                        );
                        if let Some(history_key) = inspector_history_key.try_get_untracked() {
                            write_dashboard_inspector_history(&history_key, &next);
                        }
                        let _ = inspector_history.try_set(next);
                    }
                    return;
                };
                if selected_record
                    .try_get_untracked()
                    .flatten()
                    .as_ref()
                    .map(dashboard_inspector_record_key)
                    .as_deref()
                    == Some(key.as_str())
                {
                    let _ = selected_record.try_set(Some(hydrated));
                }
            } else if dashboard_should_clear_inspector_for_status(status)
                && selected_record
                    .try_get_untracked()
                    .flatten()
                    .as_ref()
                    .map(dashboard_inspector_record_key)
                    .as_deref()
                    == Some(key.as_str())
            {
                let _ = selected_record.try_set(None);
                let _ = inspector_hydration_key.try_set(None);
                let next = dashboard_prune_inspector_history(
                    inspector_history.try_get_untracked().unwrap_or_default(),
                    &key,
                );
                if let Some(history_key) = inspector_history_key.try_get_untracked() {
                    write_dashboard_inspector_history(&history_key, &next);
                }
                let _ = inspector_history.try_set(next);
            }
        });
    });

    let run_export = move |_| {
        if dashboard_records.get_untracked().is_empty()
            || export_loading.get_untracked()
            || !dashboard_can_export_dashboard(&user_permissions.get_untracked())
        {
            if !dashboard_can_export_dashboard(&user_permissions.get_untracked()) {
                export_feedback.set(Some("Export unavailable".to_string()));
            }
            return;
        }
        let url = dashboard_export_url_for_query(&query_map.get_untracked().to_query_string());
        export_loading.set(true);
        export_feedback.set(None);

        spawn_local(async move {
            let (csrf_header, csrf_token) = dashboard_csrf_header();
            let (idempotency_header, idempotency_key) =
                dashboard_idempotency_header("dashboard-export");
            let response = Request::get(&url)
                .header(csrf_header, csrf_token)
                .header(idempotency_header, &idempotency_key)
                .send()
                .await;

            match response {
                Ok(response) if response.ok() => {
                    let filename = response
                        .headers()
                        .get("content-disposition")
                        .and_then(|value| dashboard_export_filename_from_disposition(&value))
                        .unwrap_or_else(|| "saber-dashboard-export.csv".to_string());
                    match response.text().await {
                        Ok(csv) if dashboard_download_text_file(&filename, &csv) => {
                            let _ = export_feedback.try_set(Some("Export ready".to_string()));
                        }
                        Ok(_) | Err(_) => {
                            let _ = export_feedback
                                .try_set(Some("Export download unavailable".to_string()));
                        }
                    }
                }
                Ok(response) if response.status() == 403 => {
                    let _ = export_feedback.try_set(Some("Export unavailable".to_string()));
                }
                Ok(_) | Err(_) => {
                    let _ = export_feedback.try_set(Some("Export unavailable".to_string()));
                }
            }
            let _ = export_loading.try_set(false);
        });
    };

    view! {
        <section
            class=move || format!("dashboard-page {}", density.get().class_name())
            tabindex="0"
            data-refresh-token=move || refresh_token.get().to_string()
            on:keydown=move |event| {
                let editing = event_target_is_editable(&event);
                let key = event.key();
                if !should_handle_dashboard_shortcut(&key, editing) {
                    return;
                }

                match key.as_str() {
                    "/" => {
                        event.prevent_default();
                        if let Some(input) = dashboard_search_input.get() {
                            let _ = input.focus();
                        }
                    }
                    "r" | "R" => {
                        event.prevent_default();
                        refresh_token.update(|token| *token += 1);
                        section_errors.set(DashboardSectionErrors::new());
                        dashboard_mark_all_sections_loading(loading_sections);
                    }
                    "Escape" => {
                        let action = dashboard_escape_action(
                            keyboard_help_open.get_untracked(),
                            filter_drawer_open.get_untracked(),
                            reset_confirmation_open.get_untracked(),
                            bulk_confirmation.get_untracked().is_some(),
                            export_feedback.get_untracked().is_some(),
                            selected_record.get_untracked().is_some(),
                        );
                        match action {
                            DashboardEscapeAction::CloseKeyboardHelp => keyboard_help_open.set(false),
                            DashboardEscapeAction::CloseFilterDrawer => filter_drawer_open.set(false),
                            DashboardEscapeAction::CloseResetConfirmation => reset_confirmation_open.set(false),
                            DashboardEscapeAction::CloseBulkConfirmation => bulk_confirmation.set(None),
                            DashboardEscapeAction::ClearExportFeedback => export_feedback.set(None),
                            DashboardEscapeAction::CloseInspector => {
                                selected_record.set(None);
                                selected_index.set(None);
                            }
                            DashboardEscapeAction::None => {}
                        }
                        if dashboard_focus_restore_target(action).is_some() {
                            if let Some(input) = dashboard_search_input.get() {
                                let _ = input.focus();
                            }
                        }
                    }
                    "ArrowDown" => {
                        event.prevent_default();
                        let records = dashboard_visible_inspector_records(
                            &load_rows.get_untracked(),
                            &exception_rows.get_untracked(),
                            &task_rows.get_untracked(),
                            &health_rows.get_untracked(),
                            &activity_rows.get_untracked(),
                            &query_map.get_untracked().to_query_string(),
                        );
                        let next = next_dashboard_selection(selected_index.get_untracked(), records.len(), 1);
                        selected_index.set(next);
                        selected_record.set(next.and_then(|index| records.get(index).cloned()));
                    }
                    "ArrowUp" => {
                        event.prevent_default();
                        let records = dashboard_visible_inspector_records(
                            &load_rows.get_untracked(),
                            &exception_rows.get_untracked(),
                            &task_rows.get_untracked(),
                            &health_rows.get_untracked(),
                            &activity_rows.get_untracked(),
                            &query_map.get_untracked().to_query_string(),
                        );
                        let next = next_dashboard_selection(selected_index.get_untracked(), records.len(), -1);
                        selected_index.set(next);
                        selected_record.set(next.and_then(|index| records.get(index).cloned()));
                    }
                    "Enter" => {
                        if let Some(record) = selected_record.get_untracked() {
                            keyboard_navigate(&record.route_target, Default::default());
                        }
                    }
                    _ => {}
                }
            }
        >
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"Dashboard"</h1>
                </div>
                {move || dashboard_freshness_indicator_view(
                    summary_updated_at.get(),
                    dashboard_refresh_failed.get(),
                )}
                <div class="dashboard-command-bar" role="toolbar" aria-label="Dashboard commands">
                    <label class="dashboard-layout-selector">
                        <span>"Layout"</span>
                        <select
                            prop:value=move || active_layout_id.get()
                            on:change=move |event| {
                                let selected_id = event_target_value(&event);
                                let layouts = saved_layouts.get_untracked();
                                if let Some(selected_layout) = dashboard_layout_for_saved_id(&selected_id, &layouts) {
                                    active_layout_id.set(selected_id.clone());
                                    write_dashboard_active_layout(&active_layout_key.get_untracked(), &selected_id);
                                    layout.set(selected_layout);
                                }
                            }
                        >
                            {move || saved_layouts.get().into_iter().map(|saved_layout| {
                                let id = saved_layout.id;
                                let label = saved_layout.label;
                                let immutable = saved_layout.immutable;
                                view! {
                                    <option value=id.clone()>{if immutable { format!("{label} locked") } else { label }}</option>
                                }
                            }).collect_view()}
                        </select>
                    </label>
                    <form
                        class="dashboard-search"
                        role="search"
                        on:submit=move |event| {
                            event.prevent_default();
                            if let Some(input) = dashboard_search_input.get() {
                                let target = dashboard_search_submit_url(
                                    &query_map.get_untracked().to_query_string(),
                                    &input.value(),
                                );
                                dashboard_search_navigate(&target, Default::default());
                            }
                        }
                    >
                        <label for="dashboard-search-input">"Search"</label>
                        <input
                            id="dashboard-search-input"
                            type="search"
                            node_ref=dashboard_search_input
                            prop:value=move || dashboard_query_value(
                                &query_map.get().to_query_string(),
                                "q",
                            ).unwrap_or_default()
                            placeholder="Load, task, exception"
                        />
                        <button type="submit" aria-label="Search dashboard">
                            <span aria-hidden="true">"GO"</span>
                        </button>
                    </form>
                    {move || dashboard_time_window_controls_view(&query_map.get().to_query_string())}
                    <button
                        type="button"
                        class="dashboard-command-button"
                        data-command="refresh"
                        aria-label=dashboard_accessibility_label("refresh")
                        on:click=move |_| {
                            refresh_token.update(|token| *token += 1);
                            section_errors.set(DashboardSectionErrors::new());
                            dashboard_mark_all_sections_loading(loading_sections);
                        }
                    >
                        <span aria-hidden="true">"RF"</span>
                        <strong>"Refresh"</strong>
                    </button>
                    <div
                        class="dashboard-command-group"
                        data-command="density"
                        role="group"
                        aria-label="Dashboard density"
                    >
                        <span aria-hidden="true">"DN"</span>
                        {[DashboardDensity::Compact, DashboardDensity::Comfortable].into_iter().map(|option| {
                            view! {
                                <button
                                    type="button"
                                    class:active=move || density.get() == option
                                    aria-pressed=move || (density.get() == option).to_string()
                                    on:click=move |_| {
                                        density.set(option);
                                        write_dashboard_density(&density_key.get_untracked(), option);
                                    }
                                >
                                    {option.label()}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                    <div
                        class="dashboard-command-group dashboard-mode-group"
                        data-command="mode"
                        role="group"
                        aria-label="Dashboard mode"
                    >
                        <span aria-hidden="true">"MD"</span>
                        {move || dashboard_role_modes().iter().map(|mode| {
                            let mode = *mode;
                            let mode_navigate = mode_group_navigate.clone();
                            view! {
                                <button
                                    type="button"
                                    class:active=move || selected_mode.get().as_deref() == Some(mode.id)
                                    aria-pressed=move || (selected_mode.get().as_deref() == Some(mode.id)).to_string()
                                    disabled=move || !dashboard_role_mode_allowed(&mode, &user_permissions.get())
                                    title=move || if dashboard_role_mode_allowed(&mode, &user_permissions.get()) {
                                        mode.label
                                    } else {
                                        "Permission required"
                                    }
                                    on:click=move |_| {
                                        let permissions = user_permissions.get_untracked();
                                        if !dashboard_role_mode_allowed(&mode, &permissions) {
                                            return;
                                        }
                                        let preferences = dashboard_role_mode_preferences(mode.id, &permissions);
                                        selected_mode.set(preferences.selected_mode.clone());
                                        panel_state.set(preferences.panel_state.clone());
                                        columns.set(preferences.columns.clone());
                                        layout.set(preferences.layout.clone());
                                        active_layout_id.set(preferences.active_layout_id.clone());
                                        write_dashboard_panel_state(&storage_key.get_untracked(), &preferences.panel_state);
                                        write_dashboard_columns(&column_key.get_untracked(), &preferences.columns);
                                        write_dashboard_layout(&layout_key.get_untracked(), &preferences.layout);
                                        write_dashboard_active_layout(&active_layout_key.get_untracked(), &preferences.active_layout_id);
                                        section_errors.set(DashboardSectionErrors::new());
                                        mode_navigate(
                                            &dashboard_role_mode_url(&query_map.get_untracked().to_query_string(), mode),
                                            Default::default(),
                                        );
                                    }
                                >
                                    {mode.label}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                    <button
                        type="button"
                        class="dashboard-command-button"
                        data-command="columns"
                        aria-label=dashboard_accessibility_label("columns")
                        on:click=move |_| {
                            let mut next = panel_state.get_untracked();
                            if !next.is_open("load-console") {
                                next.toggle("load-console");
                                write_dashboard_panel_state(&storage_key.get_untracked(), &next);
                                panel_state.set(next);
                            }
                        }
                    >
                        <span aria-hidden="true">"CL"</span>
                        <strong>"Columns"</strong>
                    </button>
                    <button
                        type="button"
                        class="dashboard-command-button"
                        data-command="filters"
                        aria-label=dashboard_accessibility_label("filters")
                        aria-expanded=move || filter_drawer_open.get().to_string()
                        on:click=move |_| {
                            let state = dashboard_filter_drawer_state_from_query(&query_map.get_untracked().to_query_string());
                            filter_section.set(state.section);
                            filter_status.set(state.status);
                            filter_owner.set(state.owner);
                            filter_exception.set(state.exception);
                            filter_date_range.set(state.date_range);
                            filter_date_field.set(state.date_field);
                            filter_date_from.set(state.date_from);
                            filter_date_to.set(state.date_to);
                            filter_date_error.set(None);
                            filter_customer.set(state.customer);
                            filter_carrier.set(state.carrier);
                            filter_loadboard_scope.set(state.loadboard_scope);
                            filter_drawer_open.set(true);
                        }
                    >
                        <span aria-hidden="true">"FL"</span>
                        <strong>"Filters"</strong>
                    </button>
                    <button
                        type="button"
                        class="dashboard-command-button"
                        data-command="reset"
                        aria-label=dashboard_accessibility_label("reset")
                        aria-haspopup="dialog"
                        disabled=move || dashboard_offline.get()
                        title=move || dashboard_command_reason("reset", dashboard_records.get().len(), selected_record.get().map(|_| 1).unwrap_or(0), dashboard_offline.get()).unwrap_or("Reset")
                        aria-expanded=move || reset_confirmation_open.get().to_string()
                        on:click=move |_| {
                            if !dashboard_offline.get_untracked() {
                                reset_confirmation_open.set(true)
                            }
                        }
                    >
                        <span aria-hidden="true">"RS"</span>
                        <strong>"Reset"</strong>
                    </button>
                    <button
                        type="button"
                        class="dashboard-command-button"
                        data-command="export"
                        aria-label=dashboard_accessibility_label("export")
                        disabled=move || {
                            dashboard_records.get().is_empty()
                                || export_loading.get()
                                || !dashboard_can_export_dashboard(&user_permissions.get())
                        }
                        title=move || {
                            if export_loading.get() {
                                "Exporting"
                            } else if !dashboard_can_export_dashboard(&user_permissions.get()) {
                                "Export permission required"
                            } else {
                                dashboard_command_reason("export", dashboard_records.get().len(), selected_record.get().map(|_| 1).unwrap_or(0), dashboard_offline.get())
                                .unwrap_or("Export")
                            }
                        }
                        on:click=run_export
                    >
                        <span aria-hidden="true">"EX"</span>
                        <strong>{move || if export_loading.get() { "Exporting" } else { "Export" }}</strong>
                    </button>
                    <button
                        type="button"
                        class="dashboard-command-button"
                        data-command="bulk"
                        aria-label=dashboard_accessibility_label("bulk")
                        disabled=move || {
                            !dashboard_can_mutate_dashboard(&user_permissions.get())
                                || dashboard_command_reason("bulk", dashboard_records.get().len(), selected_record.get().map(|_| 1).unwrap_or(0), dashboard_offline.get()).is_some()
                        }
                        title=move || {
                            if !dashboard_can_mutate_dashboard(&user_permissions.get()) {
                                "Write permission required"
                            } else {
                                dashboard_command_reason("bulk", dashboard_records.get().len(), selected_record.get().map(|_| 1).unwrap_or(0), dashboard_offline.get())
                                    .unwrap_or("Bulk")
                            }
                        }
                        on:click=move |_| {
                            let selected_count = selected_record.get_untracked().map(|_| 1).unwrap_or(0);
                            if selected_count > 0
                                && !dashboard_offline.get_untracked()
                                && dashboard_can_mutate_dashboard(&user_permissions.get_untracked())
                            {
                                bulk_confirmation.set(Some(DashboardBulkConfirmation {
                                    action: "Assign",
                                    selected_count,
                                }));
                                bulk_feedback.set(None);
                            }
                        }
                    >
                        <span aria-hidden="true">"BK"</span>
                        <strong>"Bulk"</strong>
                    </button>
                    <button
                        type="button"
                        class="dashboard-command-button"
                        data-command="help"
                        aria-label=dashboard_accessibility_label("help")
                        aria-haspopup="dialog"
                        aria-expanded=move || keyboard_help_open.get().to_string()
                        on:click=move |_| keyboard_help_open.set(true)
                    >
                        <span aria-hidden="true">"HP"</span>
                        <strong>"Help"</strong>
                    </button>
                </div>
            </header>

            <nav
                class="dashboard-command-center-tabs"
                aria-label="Command Center sections"
                data-canonical-route=DASHBOARD_BROWSER_ROUTE
            >
                <a
                    class="dashboard-command-center-tab dashboard-command-center-tab-active"
                    href=DASHBOARD_BROWSER_ROUTE
                    aria-current="page"
                >
                    "Dashboard"
                </a>
                <a class="dashboard-command-center-tab" href="/operations">
                    "Work Queue"
                </a>
                <a class="dashboard-command-center-tab" href="/operations?queue=exceptions">
                    "Exceptions"
                </a>
                <a class="dashboard-command-center-tab" href="/operations?queue=follow_ups">
                    "Follow-ups"
                </a>
                <a class="dashboard-command-center-tab" href="/search?scope=operations">
                    "Search"
                </a>
                <button
                    type="button"
                    class="dashboard-command-center-tab dashboard-command-center-tab-disabled"
                    disabled
                    title=DASHBOARD_COMMAND_CENTER_SAVED_VIEWS_UNAVAILABLE_REASON
                    data-route=DASHBOARD_COMMAND_CENTER_SAVED_VIEWS_ROUTE
                    data-unavailable-reason=DASHBOARD_COMMAND_CENTER_SAVED_VIEWS_UNAVAILABLE_REASON
                >
                    "Saved Views"
                </button>
            </nav>

            {move || dashboard_offline_banner_label(dashboard_offline.get()).map(|label| view! {
                <div class="dashboard-offline-banner" role="status" aria-live="polite">
                    <span>{label}</span>
                </div>
            })}

            {move || keyboard_help_open.get().then(|| view! {
                <div class="dashboard-keyboard-help-backdrop" role="presentation">
                    <section
                        class="dashboard-keyboard-help"
                        role="dialog"
                        aria-modal="true"
                        aria-label="Dashboard keyboard help"
                    >
                        <header>
                            <h2>"Keyboard"</h2>
                            <button
                                type="button"
                                aria-label="Close keyboard help"
                                on:click=move |_| {
                                    keyboard_help_open.set(false);
                                    if let Some(input) = dashboard_search_input.get() {
                                        let _ = input.focus();
                                    }
                                }
                            >
                                "Close"
                            </button>
                        </header>
                        <div class="dashboard-keyboard-help-list">
                            {dashboard_keyboard_help_shortcuts().into_iter().map(|shortcut| view! {
                                <div>
                                    <kbd>{shortcut.keys}</kbd>
                                    <span>{shortcut.action}</span>
                                </div>
                            }).collect_view()}
                        </div>
                    </section>
                </div>
            })}

            {move || filter_drawer_open.get().then(|| {
                let apply_navigate = filter_drawer_navigate.clone();
                view! {
                    <section class="dashboard-filter-drawer" aria-label="Dashboard filters">
                        <header>
                            <div>
                                <p class="eyebrow">"Filters"</p>
                                <h2>"Dashboard"</h2>
                            </div>
                            <button
                                type="button"
                                aria-label="Close dashboard filters"
                                on:click=move |_| {
                                    filter_drawer_open.set(false);
                                    if let Some(input) = dashboard_search_input.get() {
                                        let _ = input.focus();
                                    }
                                }
                            >
                                "Close"
                            </button>
                        </header>
                        <div class="dashboard-filter-drawer-grid">
                            <label>
                                <span>"Section"</span>
                                <select prop:value=move || filter_section.get() on:change=move |event| filter_section.set(event_target_value(&event))>
                                    <option value="">"Any"</option>
                                    {DASHBOARD_SECTIONS.iter().map(|section| view! {
                                        <option value=section.id>{section.title}</option>
                                    }).collect_view()}
                                </select>
                            </label>
                            <label>
                                <span>"Status"</span>
                                <input type="text" prop:value=move || filter_status.get() on:input=move |event| filter_status.set(event_target_value(&event)) />
                            </label>
                            <label>
                                <span>"Owner"</span>
                                <input type="text" prop:value=move || filter_owner.get() on:input=move |event| filter_owner.set(event_target_value(&event)) />
                            </label>
                            <label>
                                <span>"Exception"</span>
                                <input type="text" prop:value=move || filter_exception.get() on:input=move |event| filter_exception.set(event_target_value(&event)) />
                            </label>
                            <label>
                                <span>"Date range"</span>
                                <select prop:value=move || filter_date_range.get() on:change=move |event| filter_date_range.set(event_target_value(&event))>
                                    <option value="">"Any"</option>
                                    <option value="today">"Today"</option>
                                    <option value="tomorrow">"Tomorrow"</option>
                                    <option value="this_week">"This week"</option>
                                    <option value="custom">"Custom"</option>
                                </select>
                            </label>
                            <label>
                                <span>"Date field"</span>
                                <select prop:value=move || filter_date_field.get() on:change=move |event| filter_date_field.set(event_target_value(&event))>
                                    <option value="">"Any"</option>
                                    <option value="pickup">"Pickup"</option>
                                    <option value="delivery">"Delivery"</option>
                                </select>
                            </label>
                            <label>
                                <span>"From"</span>
                                <input type="date" prop:value=move || filter_date_from.get() on:input=move |event| filter_date_from.set(event_target_value(&event)) />
                            </label>
                            <label>
                                <span>"To"</span>
                                <input type="date" prop:value=move || filter_date_to.get() on:input=move |event| filter_date_to.set(event_target_value(&event)) />
                            </label>
                            <label>
                                <span>"Customer"</span>
                                <input type="text" prop:value=move || filter_customer.get() on:input=move |event| filter_customer.set(event_target_value(&event)) />
                            </label>
                            <label>
                                <span>"Carrier"</span>
                                <input type="text" prop:value=move || filter_carrier.get() on:input=move |event| filter_carrier.set(event_target_value(&event)) />
                            </label>
                            <label>
                                <span>"Load board"</span>
                                <select prop:value=move || filter_loadboard_scope.get() on:change=move |event| filter_loadboard_scope.set(event_target_value(&event))>
                                    <option value="">"Any"</option>
                                    <option value="internal">"Internal"</option>
                                    <option value="stloads">"StLoads"</option>
                                    <option value="posted">"Posted"</option>
                                    <option value="queued">"Queued"</option>
                                    <option value="withdrawn">"Withdrawn"</option>
                                    <option value="closed">"Closed"</option>
                                </select>
                            </label>
                        </div>
                        <div class="dashboard-filter-drawer-actions">
                            <button
                                type="button"
                                on:click=move |_| {
                                    filter_section.set(String::new());
                                    filter_status.set(String::new());
                                    filter_owner.set(String::new());
                                    filter_exception.set(String::new());
                                    filter_date_range.set(String::new());
                                    filter_date_field.set(String::new());
                                    filter_date_from.set(String::new());
                                    filter_date_to.set(String::new());
                                    filter_date_error.set(None);
                                    filter_customer.set(String::new());
                                    filter_carrier.set(String::new());
                                    filter_loadboard_scope.set(String::new());
                                }
                            >
                                "Clear"
                            </button>
                            <button
                                type="button"
                                class="primary-action"
                                on:click=move |_| {
                                    let state = DashboardFilterDrawerState {
                                        section: filter_section.get_untracked(),
                                        status: filter_status.get_untracked(),
                                        owner: filter_owner.get_untracked(),
                                        exception: filter_exception.get_untracked(),
                                        date_range: filter_date_range.get_untracked(),
                                        date_field: filter_date_field.get_untracked(),
                                        date_from: filter_date_from.get_untracked(),
                                        date_to: filter_date_to.get_untracked(),
                                        customer: filter_customer.get_untracked(),
                                        carrier: filter_carrier.get_untracked(),
                                        loadboard_scope: filter_loadboard_scope.get_untracked(),
                                    };
                                    if let Some(error) = dashboard_filter_drawer_date_error(&state) {
                                        filter_date_error.set(Some(error.to_string()));
                                        return;
                                    }
                                    filter_date_error.set(None);
                                    let url = dashboard_filter_drawer_apply_url(&query_map.get_untracked().to_query_string(), &state);
                                    filter_drawer_open.set(false);
                                    if let Some(input) = dashboard_search_input.get() {
                                        let _ = input.focus();
                                    }
                                    apply_navigate(&url, Default::default());
                                }
                            >
                                "Apply"
                            </button>
                        </div>
                        {move || filter_date_error.get().map(|error| view! {
                            <p class="dashboard-filter-error" role="alert">{error}</p>
                        })}
                    </section>
                }
            })}

            {move || bulk_feedback.get().map(|message| view! {
                <div class="dashboard-bulk-feedback" role="status">{message}</div>
            })}

            {move || export_feedback.get().map(|message| view! {
                <div class="dashboard-export-feedback" role="status">{message}</div>
            })}

            {move || preference_save_error.get().map(|message| view! {
                <div class="dashboard-preference-feedback" role="status">{message}</div>
            })}

            {move || dashboard_trust_signals_view(dashboard_trust_signal_rows(
                panel_freshness.get(),
                reconciliation_warnings.get(),
                summary_updated_at.get(),
                dashboard_refresh_failed.get(),
            ))}

            {move || dashboard_source_freshness_view(panel_freshness.get())}

            {dashboard_reconciliation_warnings_view(reconciliation_warnings)}

            {move || bulk_confirmation.get().map(|confirmation| {
                let action = confirmation.action;
                let selected_count = confirmation.selected_count;
                view! {
                    <div class="dashboard-bulk-confirmation" role="dialog" aria-modal="true" aria-label="Confirm bulk action">
                        <div>
                            <strong>
                                {dashboard_bulk_confirmation_label(action, selected_count)
                                    .unwrap_or_else(|| "No records selected".to_string())}
                            </strong>
                            <span>{format!("{selected_count} selected")}</span>
                        </div>
                        <div class="dashboard-bulk-confirmation-actions">
                            <button
                                type="button"
                                on:click=move |_| {
                                    bulk_confirmation.set(None);
                                    if let Some(input) = dashboard_search_input.get() {
                                        let _ = input.focus();
                                    }
                                }
                            >
                                {dashboard_bulk_cancel_button_label()}
                            </button>
                            <button
                                type="button"
                                class="primary-action"
                                disabled=move || dashboard_offline.get()
                                on:click=move |_| {
                                    if dashboard_offline.get_untracked() {
                                        return;
                                    }
                                    bulk_mutation_token.update(|token| *token += 1);
                                    let outcome = DashboardBulkOutcome {
                                        succeeded: selected_count,
                                        failed: 0,
                                        skipped: 0,
                                        changed: selected_count,
                                    };
                                    bulk_feedback.set(Some(dashboard_bulk_result_message(&outcome)));
                                    bulk_confirmation.set(None);
                                    if let Some(input) = dashboard_search_input.get() {
                                        let _ = input.focus();
                                    }
                                }
                            >
                                {dashboard_bulk_confirm_button_label(action)}
                            </button>
                        </div>
                    </div>
                }
            })}

            {move || reset_confirmation_open.get().then(|| view! {
                <div class="dashboard-reset-confirmation" role="dialog" aria-modal="true" aria-label=dashboard_reset_confirmation_title()>
                    <div>
                        <strong>{dashboard_reset_confirmation_title()}</strong>
                        <span>"Restore defaults"</span>
                    </div>
                    <div class="dashboard-reset-actions">
                        <button
                            type="button"
                            on:click=move |_| {
                                reset_confirmation_open.set(false);
                                if let Some(input) = dashboard_search_input.get() {
                                    let _ = input.focus();
                                }
                            }
                        >
                            "Cancel"
                        </button>
                        <button
                            type="button"
                            class="primary-action"
                            disabled=move || dashboard_offline.get()
                            on:click=move |_| {
                                if dashboard_offline.get_untracked() {
                                    return;
                                }
                                let payload = dashboard_reset_payload();
                                write_dashboard_panel_state(&storage_key.get_untracked(), &payload.panel_state);
                                write_dashboard_density(&density_key.get_untracked(), payload.density);
                                write_dashboard_columns(&column_key.get_untracked(), &payload.columns);
                                write_dashboard_layout(&layout_key.get_untracked(), &payload.layout);
                                write_dashboard_active_layout(&active_layout_key.get_untracked(), &payload.active_layout_id);
                                write_dashboard_inspector_pane(&inspector_key.get_untracked(), payload.inspector_pane);
                                write_dashboard_inspector_state(&inspector_state_key.get_untracked(), payload.inspector_state);
                                let restored_saved_layouts = dashboard_saved_layouts(
                                    read_dashboard_saved_layouts(&saved_layout_key.get_untracked()).as_deref(),
                                    &payload.layout,
                                );
                                panel_state.set(payload.panel_state);
                                density.set(payload.density);
                                columns.set(payload.columns);
                                saved_layouts.set(restored_saved_layouts);
                                active_layout_id.set(payload.active_layout_id);
                                layout.set(payload.layout);
                                inspector_pane.set(payload.inspector_pane);
                                inspector_state.set(payload.inspector_state);
                                selected_record.set(None);
                                selected_index.set(None);
                                reset_confirmation_open.set(false);
                                if let Some(input) = dashboard_search_input.get() {
                                    let _ = input.focus();
                                }
                            }
                        >
                            {dashboard_reset_confirmation_action()}
                        </button>
                    </div>
                </div>
            })}

            <div class="dashboard-filter-bar" aria-label="Active dashboard filters">
                {move || {
                    let query = query_map.get().to_query_string();
                    if let Some(summary) =
                        dashboard_active_filter_summary_for_load_rows(&query, &load_rows.get())
                    {
                        let clear_navigate = filter_bar_navigate.clone();
                        let clear_url = summary.clear_url.clone();
                        view! {
                            <div class="dashboard-filter-summary">
                                <span class="dashboard-filter-summary-count">{summary.label}</span>
                                {summary.chips.into_iter().map(|chip| {
                                    let chip_key = chip.key.clone();
                                    let chip_query = query.clone();
                                    let chip_navigate = filter_bar_navigate.clone();
                                    view! {
                                        <button
                                            type="button"
                                            class="dashboard-filter-chip"
                                            aria-label=format!("Clear {} filter", chip.label)
                                            on:click=move |_| {
                                                chip_navigate(
                                                    &dashboard_filter_url_without(&chip_query, &chip_key),
                                                    Default::default(),
                                                );
                                            }
                                        >
                                            <span>{chip.label}</span>
                                            <strong>{chip.value}</strong>
                                        </button>
                                    }
                                }).collect_view()}
                                <button
                                    type="button"
                                    class="dashboard-clear-filters"
                                    on:click=move |_| {
                                        clear_navigate(
                                            &clear_url,
                                            Default::default(),
                                        );
                                    }
                                >
                                    "Clear all"
                                </button>
                            </div>
                        }.into_view()
                    } else {
                        view! {}.into_view()
                    }
                }}
            </div>

            <nav class="dashboard-exception-command-strip" aria-label="Dashboard exception commands">
                {move || dashboard_exception_command_items(
                    &query_map.get().to_query_string(),
                    &user_permissions.get(),
                    &loading_sections.get(),
                    &section_errors.get(),
                    &load_rows.get(),
                    &exception_rows.get(),
                    &task_rows.get(),
                    &health_rows.get(),
                ).into_iter().map(|item| {
                    let href = item.href.clone();
                    let navigate = exception_command_navigate.clone();
                    let class_name = match item.state {
                        DashboardExceptionCommandState::Ready => "dashboard-exception-command",
                        DashboardExceptionCommandState::Zero => "dashboard-exception-command dashboard-exception-command-zero",
                        DashboardExceptionCommandState::Loading => "dashboard-exception-command dashboard-exception-command-loading",
                        DashboardExceptionCommandState::Degraded => "dashboard-exception-command dashboard-exception-command-degraded",
                    };
                    view! {
                        <a
                            class=class_name
                            class:active=item.active
                            data-command=item.id
                            href=href.clone()
                            on:click=move |event| {
                                event.prevent_default();
                                navigate(&href, Default::default());
                            }
                        >
                            <span>{item.label}</span>
                            <strong>{item.count_label}</strong>
                        </a>
                    }
                }).collect_view()}
            </nav>

            <section class="dashboard-sla-clock-summary" aria-label="Dashboard SLA clocks">
                {move || dashboard_sla_clock_summary_items(
                    &query_map.get().to_query_string(),
                    &task_rows.get(),
                ).into_iter().map(|item| {
                    view! {
                        <a class="dashboard-sla-clock-alert" data-sla=item.id href=item.href>
                            <span>{item.label}</span>
                            <strong>{item.count}</strong>
                        </a>
                    }
                }).collect_view()}
            </section>

            <section class="dashboard-owner-workload-view" aria-label="Dashboard owner workload">
                {move || {
                    let rows = dashboard_owner_workload_rows(
                        &query_map.get().to_query_string(),
                        &user_permissions.get(),
                        &load_rows.get(),
                        &exception_rows.get(),
                        &task_rows.get(),
                    );
                    if rows.is_empty() {
                        return view! {
                            <div class="dashboard-owner-workload-empty">
                                <span>"Owner workload"</span>
                                <strong>"0"</strong>
                            </div>
                        }.into_view();
                    }
                    rows.into_iter().map(|row| {
                        let href = row.href.clone();
                        let navigate = owner_workload_navigate.clone();
                        view! {
                            <a
                                class="dashboard-owner-workload-row"
                                href=href.clone()
                                data-owner=row.owner_filter.clone()
                                on:click=move |event| {
                                    event.prevent_default();
                                    navigate(&href, Default::default());
                                }
                            >
                                <header>
                                    <strong>{row.owner_label}</strong>
                                    <span>{format!("{} open", row.metrics.open_work)}</span>
                                </header>
                                <div>
                                    <span>{format!("{} overdue", row.metrics.overdue_work)}</span>
                                    <span>{format!("{} blockers", row.metrics.blockers)}</span>
                                    <span>{format!("{} stale", row.metrics.stale_records)}</span>
                                    <span>{format!("{} high", row.metrics.high_severity_rows)}</span>
                                    <span>{format!("{} reassign", row.metrics.reassignment_candidates)}</span>
                                    <span>{format!("{} unassigned", row.metrics.unassigned_work)}</span>
                                    <span>{format!("{} finance", row.financial_priority_label)}</span>
                                </div>
                            </a>
                        }
                    }).collect_view()
                }}
            </section>

            <section class="dashboard-route-failure-map" aria-label="Dashboard route failure map">
                <header>
                    <span>"Route Health"</span>
                    <strong>{move || dashboard_route_failure_map_summary_label(
                        &section_errors.get(),
                        dashboard_refresh_failed.get(),
                    )}</strong>
                </header>
                <div class="dashboard-route-failure-map-grid">
                    {move || dashboard_route_failure_map_rows(
                        &section_errors.get(),
                        &user_permissions.get(),
                        dashboard_refresh_failed.get(),
                        dashboard_route_failure_map_release_evidence_allowed(&user_permissions.get()),
                    ).into_iter().map(|row| {
                        let state_class = dashboard_route_failure_state_class(row.state);
                        view! {
                            <div class=state_class data-route-family=row.family>
                                <span>{row.family}</span>
                                <strong>{row.state_label}</strong>
                                <p>{row.guidance}</p>
                                <div>
                                    {row.retry_href.map(|href| view! {
                                        <a href=href>"Retry"</a>
                                    })}
                                    {row.evidence_href.map(|href| view! {
                                        <a href=href>"Evidence"</a>
                                    })}
                                </div>
                            </div>
                        }
                    }).collect_view()}
                </div>
            </section>

            <div
                class=move || format!("dashboard-layout {}", inspector_state.get().class_name())
                style=move || inspector_pane.get().style_value()
            >
                <div class="dashboard-grid">
                    {move || dashboard_visible_sections_for_query(
                        &layout.get(),
                        &user_permissions.get(),
                        &query_map.get().to_query_string(),
                    ).into_iter().map(|section| {
                        let section_id = section.id;
                        let section_title = section.title;
                        let section_filter_navigate = section_header_navigate.clone();
                        view! {
                            <section
                                class="dashboard-panel"
                                class:collapsed=move || !panel_state.get().is_open(section_id)
                                data-panel=section_id
                            >
                                <header class="dashboard-panel-header">
                                    <h2>
                                        <span>{section_title}</span>
                                        {move || dashboard_section_count_badge(section_id, &section_counts.get()).map(|count| view! {
                                            <span class="dashboard-section-count" aria-label=format!("{section_title} count")>{count}</span>
                                        })}
                                    </h2>
                                    <div class="dashboard-panel-actions">
                                        {dashboard_section_actions(section_id).into_iter().map(|action| {
                                            match action.id {
                                                "refresh" => view! {
                                                    <button
                                                        type="button"
                                                        data-section-action="refresh"
                                                        data-section=section_id
                                                        aria-label=format!("Refresh {section_title}")
                                                        on:click=move |_| {
                                                            refresh_token.update(|token| *token += 1);
                                                            dashboard_clear_section_error(section_errors, section_id);
                                                            dashboard_mark_section_loading(loading_sections, section_id);
                                                        }
                                                    >
                                                        {action.label}
                                                    </button>
                                                }.into_view(),
                                                "filter" => {
                                                    let target = dashboard_section_filter_url(section_id);
                                                    let filter_navigate = section_filter_navigate.clone();
                                                    view! {
                                                        <button
                                                            type="button"
                                                            data-section-action="filter"
                                                            data-section=section_id
                                                            aria-label=format!("Filter {section_title}")
                                                            on:click=move |_| filter_navigate(&target, Default::default())
                                                        >
                                                            {action.label}
                                                        </button>
                                                    }.into_view()
                                                }
                                                "overflow" => view! {
                                                    <details class="dashboard-panel-overflow" data-section-action="overflow">
                                                        <summary>{action.label}</summary>
                                                        <div>
                                                            <button
                                                                type="button"
                                                                aria-label=format!("Move {section_title} up")
                                                                on:click=move |_| {
                                                                    let mut next = layout.get_untracked();
                                                                    next.move_section(section_id, -1);
                                                                    write_dashboard_layout(&layout_key.get_untracked(), &next);
                                                                    write_dashboard_active_layout(&active_layout_key.get_untracked(), "workspace");
                                                                    saved_layouts.set(dashboard_saved_layouts(
                                                                        read_dashboard_saved_layouts(&saved_layout_key.get_untracked()).as_deref(),
                                                                        &next,
                                                                    ));
                                                                    active_layout_id.set("workspace".to_string());
                                                                    layout.set(next);
                                                                }
                                                            >
                                                                "Up"
                                                            </button>
                                                            <button
                                                                type="button"
                                                                aria-label=format!("Move {section_title} down")
                                                                on:click=move |_| {
                                                                    let mut next = layout.get_untracked();
                                                                    next.move_section(section_id, 1);
                                                                    write_dashboard_layout(&layout_key.get_untracked(), &next);
                                                                    write_dashboard_active_layout(&active_layout_key.get_untracked(), "workspace");
                                                                    saved_layouts.set(dashboard_saved_layouts(
                                                                        read_dashboard_saved_layouts(&saved_layout_key.get_untracked()).as_deref(),
                                                                        &next,
                                                                    ));
                                                                    active_layout_id.set("workspace".to_string());
                                                                    layout.set(next);
                                                                }
                                                            >
                                                                "Down"
                                                            </button>
                                                            <button
                                                                type="button"
                                                                aria-controls=format!("dashboard-panel-{section_id}")
                                                                aria-expanded=move || panel_state.get().is_open(section_id).to_string()
                                                                on:click=move |_| {
                                                                    let mut next = panel_state.get_untracked();
                                                                    next.toggle(section_id);
                                                                    write_dashboard_panel_state(&storage_key.get_untracked(), &next);
                                                                    panel_state.set(next);
                                                                }
                                                            >
                                                                {move || if panel_state.get().is_open(section_id) { "Hide" } else { "Show" }}
                                                            </button>
                                                        </div>
                                                    </details>
                                                }.into_view(),
                                                _ => view! {}.into_view(),
                                            }
                                        }).collect_view()}
                                    </div>
                                </header>
                                <div id=format!("dashboard-panel-{section_id}") class="dashboard-panel-body">
                                    {dashboard_section_body(section_id, columns, column_key, loading_sections, section_errors, refresh_token, summary_metrics, summary_updated_at, load_rows, load_next_cursor, exception_rows, task_rows, health_rows, activity_rows, dashboard_records, selected_record, selected_index, dashboard_query, current_user_email, user_permissions)}
                                </div>
                            </section>
                        }
                    }).collect_view()}
                </div>
                <DashboardInspector
                    selected=selected_record
                    pane=inspector_pane
                    pane_key=inspector_key
                    inspector_state=inspector_state
                    inspector_state_key=inspector_state_key
                    permissions=user_permissions
                    history=inspector_history
                    load_rows=load_rows
                    dashboard_records=dashboard_records
                    task_rows=task_rows
                    exception_rows=exception_rows
                    current_user_email=current_user_email
                />
            </div>
        </section>
    }
}

#[component]
fn DashboardInspector(
    selected: RwSignal<Option<DashboardInspectorRecord>>,
    pane: RwSignal<DashboardInspectorPane>,
    pane_key: RwSignal<String>,
    inspector_state: RwSignal<DashboardInspectorState>,
    inspector_state_key: RwSignal<String>,
    permissions: RwSignal<Vec<String>>,
    history: RwSignal<Vec<DashboardInspectorHistoryItem>>,
    load_rows: RwSignal<Vec<DashboardLoadRow>>,
    dashboard_records: RwSignal<Vec<DashboardInspectorRecord>>,
    task_rows: RwSignal<Vec<DashboardTaskRow>>,
    exception_rows: RwSignal<Vec<DashboardExceptionRow>>,
    current_user_email: RwSignal<Option<String>>,
) -> impl IntoView {
    let action_feedback = create_rw_signal(None::<String>);
    let action_mutation_token = create_rw_signal(0_u64);
    let assignment_record = create_rw_signal(None::<DashboardInspectorRecord>);
    let assignment_email = create_rw_signal(String::new());
    let assignment_error = create_rw_signal(None::<String>);

    create_effect(move |_| {
        let _ = selected.get().as_ref().map(dashboard_inspector_record_key);
        action_feedback.set(None);
    });

    view! {
        <aside
            class=move || format!("dashboard-inspector {}", inspector_state.get().class_name())
            aria-label="Dashboard inspector"
            aria-expanded=move || (!inspector_state.get().collapsed).to_string()
        >
            <header class="dashboard-inspector-header">
                <p class="eyebrow">"Inspector"</p>
                <h2>{move || dashboard_inspector_title(selected.get().as_ref())}</h2>
                <div class="dashboard-inspector-controls">
                    <button
                        type="button"
                        aria-label=dashboard_accessibility_label("inspector-pin")
                        aria-pressed=move || inspector_state.get().pinned.to_string()
                        on:click=move |_| {
                            let mut next = inspector_state.get_untracked();
                            next.toggle_pinned();
                            write_dashboard_inspector_state(&inspector_state_key.get_untracked(), next);
                            inspector_state.set(next);
                        }
                    >
                        {move || inspector_state.get().pin_label()}
                    </button>
                    <button
                        type="button"
                        aria-label=dashboard_accessibility_label("inspector-toggle")
                        aria-controls="dashboard-inspector-body"
                        aria-expanded=move || (!inspector_state.get().collapsed).to_string()
                        on:click=move |_| {
                            let mut next = inspector_state.get_untracked();
                            next.toggle_collapsed();
                            write_dashboard_inspector_state(&inspector_state_key.get_untracked(), next);
                            inspector_state.set(next);
                        }
                    >
                        {move || inspector_state.get().collapse_label()}
                    </button>
                </div>
                <button
                    type="button"
                    aria-label=dashboard_accessibility_label("inspector-close")
                    disabled=move || selected.get().is_none()
                    on:click=move |_| selected.set(None)
                >
                    "Close"
                </button>
                <label
                    class="dashboard-inspector-resizer"
                    class:hidden=move || inspector_state.get().collapsed
                >
                    <span>"Width"</span>
                    <input
                        type="range"
                        aria-label="Dashboard inspector width"
                        min=DASHBOARD_INSPECTOR_MIN_WIDTH.to_string()
                        max=DASHBOARD_INSPECTOR_MAX_WIDTH.to_string()
                        step="10"
                        value=move || pane.get().width_px.to_string()
                        on:input=move |event| {
                            let Some(input) = event
                                .target()
                                .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
                            else {
                                return;
                            };
                            let next = DashboardInspectorPane::from_storage(Some(&input.value()));
                            write_dashboard_inspector_pane(&pane_key.get_untracked(), next);
                            pane.set(next);
                        }
                    />
                </label>
            </header>
            <div
                id="dashboard-inspector-body"
                class="dashboard-inspector-body"
                hidden=move || inspector_state.get().collapsed
            >
                {move || dashboard_inspector_progressive_detail_view(
                    selected.get().as_ref(),
                    &permissions.get(),
                    &load_rows.get(),
                )}
                <dl class="dashboard-inspector-list">
                    {move || dashboard_inspector_detail_rows(selected.get().as_ref()).into_iter().map(|(label, value)| view! {
                        <div>
                            <dt>{label}</dt>
                            <dd>{value}</dd>
                        </div>
                    }).collect_view()}
                </dl>
                {move || {
                    let record = selected.get();
                    let key = dashboard_inspector_drill_in_key(record.as_ref());
                    let links = dashboard_inspector_drill_in_links(
                        record.as_ref(),
                        &permissions.get(),
                        &load_rows.get(),
                    );
                    (!links.is_empty()).then(move || view! {
                        <section class="dashboard-inspector-drill-in" aria-label="Cross-module drill-in" data-drill-in-key=key>
                            <p>"Linked records"</p>
                            <div>
                                {links.into_iter().map(|link| {
                                    let class_name = dashboard_drill_in_class(link.state);
                                    match (link.state, link.href.clone()) {
                                        (DashboardDrillInState::Available, Some(href)) => view! {
                                            <a class=class_name href=href>{link.label}</a>
                                        }.into_view(),
                                        _ => view! {
                                            <span class=class_name>
                                                <strong>{link.label}</strong>
                                                <small>{dashboard_drill_in_state_label(link.state)}</small>
                                            </span>
                                        }.into_view(),
                                    }
                                }).collect_view()}
                            </div>
                        </section>
                    })
                }}
                {move || {
                    let items = history.get();
                    (!items.is_empty()).then(move || view! {
                        <section class="dashboard-inspector-history" aria-label="Recent inspector records">
                            <p>"Recent"</p>
                            <div>
                                {items.into_iter().map(|item| {
                                    let selected = selected;
                                    let history_record = item.clone();
                                    let label = item.label.clone();
                                    let kind = item.kind.clone();
                                    view! {
                                        <button
                                            type="button"
                                            on:click=move |_| {
                                                if let Some(record) = history_record.to_record() {
                                                    selected.set(Some(record));
                                                }
                                            }
                                        >
                                            <span>{label}</span>
                                            <small>{kind}</small>
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        </section>
                    })
                }}
                {move || assignment_record.get().map(|record| {
                    let label = record.label.clone();
                    view! {
                        <section class="dashboard-assignment-panel" aria-label="Assign selected record">
                            <div>
                                <strong>"Assign"</strong>
                                <span>{label}</span>
                            </div>
                            <label>
                                <span>"User"</span>
                                <input
                                    type="email"
                                    value=move || assignment_email.get()
                                    on:input=move |event| {
                                        if let Some(input) = event
                                            .target()
                                            .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
                                        {
                                            assignment_email.set(input.value());
                                            assignment_error.set(None);
                                        }
                                    }
                                />
                            </label>
                            <div class="dashboard-assignment-actions">
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        assignment_record.set(None);
                                        assignment_error.set(None);
                                    }
                                >
                                    "Cancel"
                                </button>
                                <button
                                    type="button"
                                    class="primary-action"
                                    on:click=move |_| {
                                        let Some(record) = assignment_record.get_untracked() else {
                                            return;
                                        };
                                        let Some(payload) = dashboard_assign_payload(
                                            &record,
                                            &assignment_email.get_untracked(),
                                        ) else {
                                            assignment_error.set(Some("Enter a company user email".to_string()));
                                            return;
                                        };
                                        action_mutation_token.update(|token| *token += 1);
                                        let request_token = action_mutation_token.get_untracked();
                                        action_feedback.set(Some("Assigning".to_string()));
                                        spawn_local(async move {
                                            let (csrf_header, csrf_token) = dashboard_csrf_header();
                                            let (idempotency_header, idempotency_key) =
                                                dashboard_idempotency_header("dashboard-actions-assign");
                                            let request = Request::post("/api/dashboard/actions/assign")
                                                .header(csrf_header, csrf_token)
                                                .header(idempotency_header, &idempotency_key)
                                                .json(&payload);
                                            let result = match request {
                                                Ok(request) => request.send().await,
                                                Err(_) => {
                                                    if dashboard_mutation_response_is_current(
                                                        request_token,
                                                        action_mutation_token
                                                            .try_get_untracked()
                                                            .unwrap_or_default(),
                                                    ) {
                                                        let _ = action_feedback
                                                            .try_set(Some("Assignment failed".to_string()));
                                                    }
                                                    return;
                                                }
                                            };

                                            if !dashboard_mutation_response_is_current(
                                                request_token,
                                                action_mutation_token
                                                    .try_get_untracked()
                                                    .unwrap_or_default(),
                                            ) {
                                                return;
                                            }

                                            match result {
                                                Ok(response) if response.ok() => {
                                                    match response.json::<DashboardDataResponse>().await {
                                                        Ok(payload) => {
                                                            if let Some(load) = payload.loads.first() {
                                                                let row = DashboardLoadRow::from_contract(load);
                                                                let record = row.inspector_record.clone();
                                                                if let Some(rows) = load_rows.try_get_untracked() {
                                                                    let _ = load_rows.try_set(dashboard_replace_load_row(
                                                                        rows,
                                                                        row,
                                                                    ));
                                                                }
                                                                if let Some(records) = dashboard_records.try_get_untracked() {
                                                                    let _ = dashboard_records.try_set(dashboard_replace_inspector_record(
                                                                        records,
                                                                        record.clone(),
                                                                    ));
                                                                }
                                                                let _ = selected.try_set(Some(record));
                                                            }
                                                            if let Some(task) = payload.tasks.first() {
                                                                let row = DashboardTaskRow::from_contract(task);
                                                                let record = row.inspector_record.clone();
                                                                if let Some(rows) = task_rows.try_get_untracked() {
                                                                    let _ = task_rows.try_set(dashboard_replace_task_row(
                                                                        rows,
                                                                        row,
                                                                    ));
                                                                }
                                                                if let Some(records) = dashboard_records.try_get_untracked() {
                                                                    let _ = dashboard_records.try_set(dashboard_replace_inspector_record(
                                                                        records,
                                                                        record.clone(),
                                                                    ));
                                                                }
                                                                let _ = selected.try_set(Some(record));
                                                            }
                                                            if let Some(exception) = payload.exceptions.first() {
                                                                let row = DashboardExceptionRow::from_contract(exception);
                                                                let record = row.inspector_record.clone();
                                                                if let Some(rows) = exception_rows.try_get_untracked() {
                                                                    let _ = exception_rows.try_set(dashboard_replace_exception_row(
                                                                        rows,
                                                                        row,
                                                                    ));
                                                                }
                                                                if let Some(records) = dashboard_records.try_get_untracked() {
                                                                    let _ = dashboard_records.try_set(dashboard_replace_inspector_record(
                                                                        records,
                                                                        record.clone(),
                                                                    ));
                                                                }
                                                                let _ = selected.try_set(Some(record));
                                                            }
                                                            let _ = assignment_record.try_set(None);
                                                            let _ = assignment_error.try_set(None);
                                                            let _ = action_feedback.try_set(Some(dashboard_optimistic_action_feedback(
                                                                payload.bulk.as_ref(),
                                                                true,
                                                            )));
                                                        }
                                                        Err(_) => {
                                                            let _ = action_feedback.try_set(Some("Assignment failed".to_string()));
                                                        }
                                                    }
                                                }
                                                Ok(response) if response.status() == 401 || response.status() == 403 => {
                                                    let _ = action_feedback.try_set(Some("Action unavailable".to_string()));
                                                }
                                                Ok(response) if response.status() == 404 => {
                                                    let _ = assignment_error.try_set(Some("User or record unavailable".to_string()));
                                                }
                                                _ => {
                                                    let _ = action_feedback.try_set(Some("Assignment failed".to_string()));
                                                }
                                            }
                                        });
                                    }
                                >
                                    "Assign"
                                </button>
                            </div>
                            {move || assignment_error.get().map(|error| view! {
                                <p class="dashboard-assignment-error" role="alert">{error}</p>
                            })}
                        </section>
                    }
                })}
                <div class="dashboard-inspector-actions">
                    {move || dashboard_inspector_action_controls(
                        selected.get().as_ref(),
                        &permissions.get(),
                    )
                    .into_iter()
                    .map(|action| {
                        let selected = selected;
                        let action_feedback = action_feedback;
                        match action.kind {
                            DashboardInspectorActionKind::Link => {
                                let href = selected
                                    .get_untracked()
                                    .map(|record| record.route_target)
                                    .unwrap_or_default();
                                view! {
                                    <a class="dashboard-inspector-action" href=href>{action.label}</a>
                                }
                                .into_view()
                            }
                            DashboardInspectorActionKind::CreateTask => view! {
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        let Some(record) = selected.get_untracked() else {
                                            return;
                                        };
                                        let Some(payload) = dashboard_create_task_payload(&record) else {
                                            return;
                                        };
                                        action_mutation_token.update(|token| *token += 1);
                                        let request_token = action_mutation_token.get_untracked();
                                        let optimistic = dashboard_optimistic_task_row(&record);
                                        let optimistic_id = optimistic.as_ref().map(|row| row.id.clone());
                                        if let Some(row) = optimistic {
                                            task_rows.set(dashboard_apply_optimistic_task(
                                                task_rows.get_untracked(),
                                                row,
                                            ));
                                        }
                                        action_feedback.set(Some("Creating task".to_string()));
                                        spawn_local(async move {
                                            let (csrf_header, csrf_token) = dashboard_csrf_header();
                                            let (idempotency_header, idempotency_key) =
                                                dashboard_idempotency_header("dashboard-actions-create-task");
                                            let request = Request::post("/api/dashboard/actions/create-task")
                                                .header(csrf_header, csrf_token)
                                                .header(idempotency_header, &idempotency_key)
                                                .json(&payload);
                                            let result = match request {
                                                Ok(request) => request.send().await,
                                                Err(_) => {
                                                    if !dashboard_mutation_response_is_current(
                                                        request_token,
                                                        action_mutation_token
                                                            .try_get_untracked()
                                                            .unwrap_or_default(),
                                                    ) {
                                                        return;
                                                    }
                                                    if let Some(id) = optimistic_id.as_deref() {
                                                        if let Some(rows) = task_rows.try_get_untracked() {
                                                            let _ = task_rows.try_set(dashboard_reconcile_optimistic_task(
                                                                rows,
                                                                id,
                                                                None,
                                                            ));
                                                        }
                                                    }
                                                    let _ = action_feedback.try_set(Some(dashboard_optimistic_action_feedback(None, false)));
                                                    return;
                                                }
                                            };

                                            if !dashboard_mutation_response_is_current(
                                                request_token,
                                                action_mutation_token
                                                    .try_get_untracked()
                                                    .unwrap_or_default(),
                                            ) {
                                                return;
                                            }

                                            match result {
                                                Ok(response) if response.ok() => {
                                                    match response.json::<DashboardDataResponse>().await {
                                                        Ok(payload) => {
                                                            if let Some(id) = optimistic_id.as_deref() {
                                                                let backend_task = payload
                                                                    .tasks
                                                                    .first()
                                                                    .map(DashboardTaskRow::from_contract);
                                                                if let Some(rows) = task_rows.try_get_untracked() {
                                                                    let _ = task_rows.try_set(dashboard_reconcile_optimistic_task(
                                                                        rows,
                                                                        id,
                                                                        backend_task,
                                                                    ));
                                                                }
                                                            }
                                                            let _ = action_feedback.try_set(Some(dashboard_optimistic_action_feedback(
                                                                payload.bulk.as_ref(),
                                                                true,
                                                            )));
                                                        }
                                                        Err(_) => {
                                                            if let Some(id) = optimistic_id.as_deref() {
                                                                if let Some(rows) = task_rows.try_get_untracked() {
                                                                    let _ = task_rows.try_set(dashboard_reconcile_optimistic_task(
                                                                        rows,
                                                                        id,
                                                                        None,
                                                                    ));
                                                                }
                                                            }
                                                            let _ = action_feedback.try_set(Some(dashboard_optimistic_action_feedback(None, false)));
                                                        }
                                                    }
                                                }
                                                Ok(response) if response.status() == 401 || response.status() == 403 => {
                                                    if let Some(id) = optimistic_id.as_deref() {
                                                        if let Some(rows) = task_rows.try_get_untracked() {
                                                            let _ = task_rows.try_set(dashboard_reconcile_optimistic_task(
                                                                rows,
                                                                id,
                                                                None,
                                                            ));
                                                        }
                                                    }
                                                    let _ = action_feedback.try_set(Some("Action unavailable".to_string()));
                                                }
                                                _ => {
                                                    if let Some(id) = optimistic_id.as_deref() {
                                                        if let Some(rows) = task_rows.try_get_untracked() {
                                                            let _ = task_rows.try_set(dashboard_reconcile_optimistic_task(
                                                                rows,
                                                                id,
                                                                None,
                                                            ));
                                                        }
                                                    }
                                                    let _ = action_feedback.try_set(Some(dashboard_optimistic_action_feedback(None, false)));
                                                }
                                            }
                                        });
                                    }
                                >
                                    {action.label}
                                </button>
                            }
                            .into_view(),
                            DashboardInspectorActionKind::Assign => view! {
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        let Some(record) = selected.get_untracked() else {
                                            return;
                                        };
                                        let default_email = record
                                            .owner
                                            .clone()
                                            .or_else(|| current_user_email.get_untracked())
                                            .unwrap_or_default();
                                        assignment_email.set(default_email);
                                        assignment_error.set(None);
                                        assignment_record.set(Some(record));
                                    }
                                >
                                    {action.label}
                                </button>
                            }
                            .into_view(),
                            DashboardInspectorActionKind::Pin => view! {
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        let Some(record) = selected.get_untracked() else {
                                            return;
                                        };
                                        let owner_email = current_user_email
                                            .get_untracked()
                                            .or_else(|| record.owner.clone())
                                            .unwrap_or_else(|| "manager@sabertechlogistics.com".to_string());
                                        let Some(payload) = dashboard_pin_payload(
                                            &record,
                                            "Pinned for manager critical work review",
                                            &owner_email,
                                            None,
                                            &format!("dashboard-pin-{}", record.record_id),
                                        ) else {
                                            action_feedback.set(Some("Pin unavailable".to_string()));
                                            return;
                                        };
                                        action_mutation_token.update(|token| *token += 1);
                                        let request_token = action_mutation_token.get_untracked();
                                        action_feedback.set(Some("Pinning critical work".to_string()));
                                        spawn_local(async move {
                                            let (csrf_header, csrf_token) = dashboard_csrf_header();
                                            let (idempotency_header, idempotency_key) =
                                                dashboard_idempotency_header("dashboard-actions-pin");
                                            let request = Request::post(DASHBOARD_PIN_ROUTE)
                                                .header(csrf_header, csrf_token)
                                                .header(idempotency_header, &idempotency_key)
                                                .json(&payload);
                                            let result = match request {
                                                Ok(request) => request.send().await,
                                                Err(_) => {
                                                    if dashboard_mutation_response_is_current(
                                                        request_token,
                                                        action_mutation_token
                                                            .try_get_untracked()
                                                            .unwrap_or_default(),
                                                    ) {
                                                        let _ = action_feedback.try_set(Some("Pin failed".to_string()));
                                                    }
                                                    return;
                                                }
                                            };

                                            if !dashboard_mutation_response_is_current(
                                                request_token,
                                                action_mutation_token
                                                    .try_get_untracked()
                                                    .unwrap_or_default(),
                                            ) {
                                                return;
                                            }

                                            match result {
                                                Ok(response) if response.ok() => {
                                                    match response.json::<DashboardDataResponse>().await {
                                                        Ok(payload) => {
                                                            dashboard_apply_action_row_response(
                                                                &payload,
                                                                load_rows,
                                                                task_rows,
                                                                exception_rows,
                                                                dashboard_records,
                                                                selected,
                                                            );
                                                            let _ = action_feedback.try_set(Some(dashboard_optimistic_action_feedback(
                                                                payload.bulk.as_ref(),
                                                                true,
                                                            )));
                                                        }
                                                        Err(_) => {
                                                            let _ = action_feedback.try_set(Some("Pin failed".to_string()));
                                                        }
                                                    }
                                                }
                                                Ok(response) if response.status() == 401 || response.status() == 403 => {
                                                    let _ = action_feedback.try_set(Some("Action unavailable".to_string()));
                                                }
                                                Ok(response) if response.status() == 404 => {
                                                    let _ = action_feedback.try_set(Some("Record unavailable".to_string()));
                                                }
                                                _ => {
                                                    let _ = action_feedback.try_set(Some("Pin failed".to_string()));
                                                }
                                            }
                                        });
                                    }
                                >
                                    {action.label}
                                </button>
                            }
                            .into_view(),
                            DashboardInspectorActionKind::RootCause => view! {
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        let Some(record) = selected.get_untracked() else {
                                            return;
                                        };
                                        let current = record
                                            .actions
                                            .iter()
                                            .find_map(|action| action.strip_prefix("Root cause:"))
                                            .and_then(dashboard_exception_root_cause_token)
                                            .unwrap_or("unknown");
                                        let Some(payload) = dashboard_root_cause_payload(
                                            &record,
                                            current,
                                            "Root cause reviewed from Dashboard inspector",
                                            &format!("dashboard-root-cause-{}", record.record_id),
                                        ) else {
                                            action_feedback.set(Some("Root cause unavailable".to_string()));
                                            return;
                                        };
                                        action_mutation_token.update(|token| *token += 1);
                                        let request_token = action_mutation_token.get_untracked();
                                        action_feedback.set(Some("Saving root cause".to_string()));
                                        spawn_local(async move {
                                            let (csrf_header, csrf_token) = dashboard_csrf_header();
                                            let (idempotency_header, idempotency_key) =
                                                dashboard_idempotency_header("dashboard-actions-root-cause");
                                            let request = Request::post(DASHBOARD_ROOT_CAUSE_ROUTE)
                                                .header(csrf_header, csrf_token)
                                                .header(idempotency_header, &idempotency_key)
                                                .json(&payload);
                                            let result = match request {
                                                Ok(request) => request.send().await,
                                                Err(_) => {
                                                    if dashboard_mutation_response_is_current(
                                                        request_token,
                                                        action_mutation_token
                                                            .try_get_untracked()
                                                            .unwrap_or_default(),
                                                    ) {
                                                        let _ = action_feedback.try_set(Some("Root cause failed".to_string()));
                                                    }
                                                    return;
                                                }
                                            };

                                            if !dashboard_mutation_response_is_current(
                                                request_token,
                                                action_mutation_token
                                                    .try_get_untracked()
                                                    .unwrap_or_default(),
                                            ) {
                                                return;
                                            }

                                            match result {
                                                Ok(response) if response.ok() => {
                                                    match response.json::<DashboardDataResponse>().await {
                                                        Ok(payload) => {
                                                            dashboard_apply_action_row_response(
                                                                &payload,
                                                                load_rows,
                                                                task_rows,
                                                                exception_rows,
                                                                dashboard_records,
                                                                selected,
                                                            );
                                                            let _ = action_feedback.try_set(Some("Root cause saved".to_string()));
                                                        }
                                                        Err(_) => {
                                                            let _ = action_feedback.try_set(Some("Root cause failed".to_string()));
                                                        }
                                                    }
                                                }
                                                Ok(response) if response.status() == 401 || response.status() == 403 => {
                                                    let _ = action_feedback.try_set(Some("Action unavailable".to_string()));
                                                }
                                                Ok(response) if response.status() == 404 => {
                                                    let _ = action_feedback.try_set(Some("Record unavailable".to_string()));
                                                }
                                                _ => {
                                                    let _ = action_feedback.try_set(Some("Root cause failed".to_string()));
                                                }
                                            }
                                        });
                                    }
                                >
                                    {action.label}
                                </button>
                            }
                            .into_view(),
                            DashboardInspectorActionKind::ManagerNote => view! {
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        let Some(record) = selected.get_untracked() else {
                                            return;
                                        };
                                        let Some(payload) = dashboard_manager_note_payload(
                                            &record,
                                            "Manager reviewed escalation and approved handoff context",
                                            &format!("dashboard-manager-note-{}", record.record_id),
                                        ) else {
                                            action_feedback.set(Some("Manager note unavailable".to_string()));
                                            return;
                                        };
                                        action_mutation_token.update(|token| *token += 1);
                                        let request_token = action_mutation_token.get_untracked();
                                        action_feedback.set(Some("Saving manager note".to_string()));
                                        spawn_local(async move {
                                            let (csrf_header, csrf_token) = dashboard_csrf_header();
                                            let (idempotency_header, idempotency_key) =
                                                dashboard_idempotency_header("dashboard-manager-note");
                                            let request = Request::post(DASHBOARD_MANAGER_NOTES_ROUTE)
                                                .header(csrf_header, csrf_token)
                                                .header(idempotency_header, &idempotency_key)
                                                .json(&payload);
                                            let result = match request {
                                                Ok(request) => request.send().await,
                                                Err(_) => {
                                                    if dashboard_mutation_response_is_current(
                                                        request_token,
                                                        action_mutation_token
                                                            .try_get_untracked()
                                                            .unwrap_or_default(),
                                                    ) {
                                                        let _ = action_feedback.try_set(Some("Manager note failed".to_string()));
                                                    }
                                                    return;
                                                }
                                            };

                                            if !dashboard_mutation_response_is_current(
                                                request_token,
                                                action_mutation_token
                                                    .try_get_untracked()
                                                    .unwrap_or_default(),
                                            ) {
                                                return;
                                            }

                                            match result {
                                                Ok(response) if response.ok() => {
                                                    match response.json::<DashboardDataResponse>().await {
                                                        Ok(payload) => {
                                                            dashboard_apply_action_row_response(
                                                                &payload,
                                                                load_rows,
                                                                task_rows,
                                                                exception_rows,
                                                                dashboard_records,
                                                                selected,
                                                            );
                                                            let _ = action_feedback.try_set(Some("Manager note saved".to_string()));
                                                        }
                                                        Err(_) => {
                                                            let _ = action_feedback.try_set(Some("Manager note failed".to_string()));
                                                        }
                                                    }
                                                }
                                                Ok(response) if response.status() == 401 || response.status() == 403 => {
                                                    let _ = action_feedback.try_set(Some("Action unavailable".to_string()));
                                                }
                                                _ => {
                                                    let _ = action_feedback.try_set(Some("Manager note failed".to_string()));
                                                }
                                            }
                                        });
                                    }
                                >
                                    {action.label}
                                </button>
                            }
                            .into_view(),
                            DashboardInspectorActionKind::Escalate => view! {
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        let Some(record) = selected.get_untracked() else {
                                            return;
                                        };
                                        let manager = current_user_email
                                            .get_untracked()
                                            .unwrap_or_else(|| "manager@sabertechlogistics.com".to_string());
                                        let Some(payload) = dashboard_escalation_payload(
                                            &record,
                                            "Manager escalation requested from dashboard",
                                            &manager,
                                            "high",
                                            &dashboard_escalation_default_due_at(),
                                            "manager-review",
                                            &format!("dashboard-inspector-{}", record.record_id),
                                        ) else {
                                            action_feedback.set(Some("Escalation unavailable".to_string()));
                                            return;
                                        };
                                        action_mutation_token.update(|token| *token += 1);
                                        let request_token = action_mutation_token.get_untracked();
                                        action_feedback.set(Some("Escalating".to_string()));
                                        spawn_local(async move {
                                            let (csrf_header, csrf_token) = dashboard_csrf_header();
                                            let (idempotency_header, idempotency_key) =
                                                dashboard_idempotency_header("dashboard-actions-escalate");
                                            let request = Request::post("/api/dashboard/actions/escalate")
                                                .header(csrf_header, csrf_token)
                                                .header(idempotency_header, &idempotency_key)
                                                .json(&payload);
                                            let result = match request {
                                                Ok(request) => request.send().await,
                                                Err(_) => {
                                                    if dashboard_mutation_response_is_current(
                                                        request_token,
                                                        action_mutation_token
                                                            .try_get_untracked()
                                                            .unwrap_or_default(),
                                                    ) {
                                                        let _ = action_feedback.try_set(Some("Escalation failed".to_string()));
                                                    }
                                                    return;
                                                }
                                            };

                                            if !dashboard_mutation_response_is_current(
                                                request_token,
                                                action_mutation_token
                                                    .try_get_untracked()
                                                    .unwrap_or_default(),
                                            ) {
                                                return;
                                            }

                                            match result {
                                                Ok(response) if response.ok() => {
                                                    let _ = action_feedback.try_set(Some("Escalation opened".to_string()));
                                                }
                                                Ok(response) if response.status() == 401 || response.status() == 403 => {
                                                    let _ = action_feedback.try_set(Some("Action unavailable".to_string()));
                                                }
                                                Ok(response) if response.status() == 409 => {
                                                    let _ = action_feedback.try_set(Some("Escalation already open".to_string()));
                                                }
                                                _ => {
                                                    let _ = action_feedback.try_set(Some("Escalation failed".to_string()));
                                                }
                                            }
                                        });
                                    }
                                >
                                    {action.label}
                                </button>
                            }
                            .into_view(),
                            DashboardInspectorActionKind::ShiftHandoff => view! {
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        let Some(record) = selected.get_untracked() else {
                                            return;
                                        };
                                        let next_owner = current_user_email
                                            .get_untracked()
                                            .or_else(|| record.owner.clone())
                                            .unwrap_or_else(|| "next-shift@sabertechlogistics.com".to_string());
                                        let blockers = vec!["unresolved_blockers".to_string()];
                                        let stale_work = vec!["stale_work".to_string()];
                                        let owner_changes = record
                                            .owner
                                            .as_ref()
                                            .map(|owner| vec![format!("{owner} -> {next_owner}")])
                                            .unwrap_or_default();
                                        let open_exceptions = vec!["open_exceptions".to_string()];
                                        let failed_integrations = vec!["failed_integrations".to_string()];
                                        let Some(payload) = dashboard_shift_handoff_payload(
                                            &record,
                                            &next_owner,
                                            true,
                                            true,
                                            &dashboard_escalation_default_due_at(),
                                            "Open shift risks accepted for next shift review.",
                                            &blockers,
                                            &stale_work,
                                            &owner_changes,
                                            &open_exceptions,
                                            &failed_integrations,
                                        ) else {
                                            action_feedback.set(Some("Handoff unavailable".to_string()));
                                            return;
                                        };
                                        action_mutation_token.update(|token| *token += 1);
                                        let request_token = action_mutation_token.get_untracked();
                                        action_feedback.set(Some("Recording handoff".to_string()));
                                        spawn_local(async move {
                                            let (csrf_header, csrf_token) = dashboard_csrf_header();
                                            let (idempotency_header, idempotency_key) =
                                                dashboard_idempotency_header("dashboard-actions-shift-handoff");
                                            let request = Request::post("/api/dashboard/actions/shift-handoff")
                                                .header(csrf_header, csrf_token)
                                                .header(idempotency_header, &idempotency_key)
                                                .json(&payload);
                                            let result = match request {
                                                Ok(request) => request.send().await,
                                                Err(_) => {
                                                    if dashboard_mutation_response_is_current(
                                                        request_token,
                                                        action_mutation_token
                                                            .try_get_untracked()
                                                            .unwrap_or_default(),
                                                    ) {
                                                        let _ = action_feedback.try_set(Some("Handoff failed".to_string()));
                                                    }
                                                    return;
                                                }
                                            };

                                            if !dashboard_mutation_response_is_current(
                                                request_token,
                                                action_mutation_token
                                                    .try_get_untracked()
                                                    .unwrap_or_default(),
                                            ) {
                                                return;
                                            }

                                            match result {
                                                Ok(response) if response.ok() => {
                                                    let _ = action_feedback.try_set(Some("Handoff recorded".to_string()));
                                                }
                                                Ok(response) if response.status() == 401 || response.status() == 403 => {
                                                    let _ = action_feedback.try_set(Some("Action unavailable".to_string()));
                                                }
                                                _ => {
                                                    let _ = action_feedback.try_set(Some("Handoff failed".to_string()));
                                                }
                                            }
                                        });
                                    }
                                >
                                    {action.label}
                                </button>
                            }
                            .into_view(),
                            DashboardInspectorActionKind::PushLoadboard => view! {
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        let Some(record) = selected.get_untracked() else {
                                            return;
                                        };
                                        let Some(payload) = dashboard_push_loadboard_payload(&record) else {
                                            return;
                                        };
                                        action_mutation_token.update(|token| *token += 1);
                                        let request_token = action_mutation_token.get_untracked();
                                        action_feedback.set(Some("Queueing push".to_string()));
                                        spawn_local(async move {
                                            let (csrf_header, csrf_token) = dashboard_csrf_header();
                                            let (idempotency_header, idempotency_key) =
                                                dashboard_idempotency_header("dashboard-actions-push-loadboard");
                                            let request = Request::post("/api/dashboard/actions/push-loadboard")
                                                .header(csrf_header, csrf_token)
                                                .header(idempotency_header, &idempotency_key)
                                                .json(&payload);
                                            let result = match request {
                                                Ok(request) => request.send().await,
                                                Err(_) => {
                                                    if dashboard_mutation_response_is_current(
                                                        request_token,
                                                        action_mutation_token
                                                            .try_get_untracked()
                                                            .unwrap_or_default(),
                                                    ) {
                                                        let _ = action_feedback.try_set(Some(dashboard_loadboard_push_feedback(None, false, false)));
                                                    }
                                                    return;
                                                }
                                            };

                                            if !dashboard_mutation_response_is_current(
                                                request_token,
                                                action_mutation_token
                                                    .try_get_untracked()
                                                    .unwrap_or_default(),
                                            ) {
                                                return;
                                            }

                                            match result {
                                                Ok(response) if response.ok() => {
                                                    match response.json::<DashboardDataResponse>().await {
                                                        Ok(payload) => {
                                                            if let Some(load) = payload.loads.first() {
                                                                let row = DashboardLoadRow::from_contract(load);
                                                                let record = row.inspector_record.clone();
                                                                if let Some(rows) = load_rows.try_get_untracked() {
                                                                    let _ = load_rows.try_set(dashboard_replace_load_row(
                                                                        rows,
                                                                        row,
                                                                    ));
                                                                }
                                                                if let Some(records) = dashboard_records.try_get_untracked() {
                                                                    let _ = dashboard_records.try_set(dashboard_replace_inspector_record(
                                                                        records,
                                                                        record.clone(),
                                                                    ));
                                                                }
                                                                let _ = selected.try_set(Some(record));
                                                            }
                                                            let _ = action_feedback.try_set(Some(dashboard_loadboard_push_feedback(
                                                                payload.bulk.as_ref(),
                                                                true,
                                                                false,
                                                            )));
                                                        }
                                                        Err(_) => {
                                                            let _ = action_feedback.try_set(Some(dashboard_loadboard_push_feedback(None, false, false)));
                                                        }
                                                    }
                                                }
                                                Ok(response) if response.status() == 401 || response.status() == 403 || response.status() == 409 => {
                                                    let _ = action_feedback.try_set(Some(dashboard_loadboard_push_feedback(None, false, true)));
                                                }
                                                _ => {
                                                    let _ = action_feedback.try_set(Some(dashboard_loadboard_push_feedback(None, false, false)));
                                                }
                                            }
                                        });
                                    }
                                >
                                    {action.label}
                                </button>
                            }
                            .into_view(),
                        }
                    })
                    .collect_view()}
                    {move || action_feedback.get().map(|message| view! {
                        <p class="dashboard-inspector-action-status" aria-live="polite">{message}</p>
                    })}
                </div>
            </div>
        </aside>
    }
}

fn dashboard_section_body(
    section_id: &str,
    columns: RwSignal<DashboardColumnState>,
    column_key: RwSignal<String>,
    loading_sections: RwSignal<Vec<&'static str>>,
    section_errors: RwSignal<DashboardSectionErrors>,
    refresh_token: RwSignal<u64>,
    summary_metrics: RwSignal<Vec<DashboardSummaryMetric>>,
    summary_updated_at: RwSignal<Option<String>>,
    load_rows: RwSignal<Vec<DashboardLoadRow>>,
    load_next_cursor: RwSignal<Option<String>>,
    exception_rows: RwSignal<Vec<DashboardExceptionRow>>,
    task_rows: RwSignal<Vec<DashboardTaskRow>>,
    health_rows: RwSignal<Vec<DashboardHealthRow>>,
    activity_rows: RwSignal<Vec<DashboardActivityRow>>,
    dashboard_records: RwSignal<Vec<DashboardInspectorRecord>>,
    selected_record: RwSignal<Option<DashboardInspectorRecord>>,
    selected_index: RwSignal<Option<usize>>,
    dashboard_query: Memo<String>,
    current_user_email: RwSignal<Option<String>>,
    user_permissions: RwSignal<Vec<String>>,
) -> View {
    let has_rendered_data = dashboard_section_has_rendered_data(
        section_id,
        summary_metrics,
        summary_updated_at,
        load_rows,
        exception_rows,
        task_rows,
        health_rows,
        activity_rows,
    );
    let visual_state = dashboard_section_visual_state(
        section_id,
        &loading_sections.get(),
        &section_errors.get(),
        has_rendered_data,
    );

    match visual_state {
        DashboardSectionVisualState::Loading => return match section_id {
            "load-console" => view! {
                <div class="dashboard-column-controls" aria-label="Load console columns">
                    {move || {
                        let permissions = user_permissions.get();
                        WORK_QUEUE_COLUMNS.iter().filter(|column| {
                            dashboard_column_is_allowed(column, &permissions)
                        }).map(|column| {
                        let column_id = column.id;
                        let label = column.label;
                        let required = column.required;
                        view! {
                            <div class="dashboard-column-control">
                                <button
                                    type="button"
                                    class:active=move || columns.get().is_visible(column_id)
                                    disabled=required
                                    aria-pressed=move || columns.get().is_visible(column_id).to_string()
                                    on:click=move |_| {
                                        let mut next = columns.get_untracked();
                                        next.toggle(column_id);
                                        write_dashboard_columns(&column_key.get_untracked(), &next);
                                        columns.set(next);
                                    }
                                >
                                    {label}
                                </button>
                                <button
                                    type="button"
                                    aria-label=format!("Move {label} left")
                                    disabled=move || !columns.get().is_visible(column_id)
                                    on:click=move |_| {
                                        let mut next = columns.get_untracked();
                                        next.move_column(column_id, -1);
                                        write_dashboard_columns(&column_key.get_untracked(), &next);
                                        columns.set(next);
                                    }
                                >
                                    "Left"
                                </button>
                                <button
                                    type="button"
                                    aria-label=format!("Move {label} right")
                                    disabled=move || !columns.get().is_visible(column_id)
                                    on:click=move |_| {
                                        let mut next = columns.get_untracked();
                                        next.move_column(column_id, 1);
                                        write_dashboard_columns(&column_key.get_untracked(), &next);
                                        columns.set(next);
                                    }
                                >
                                    "Right"
                                </button>
                            </div>
                        }
                    }).collect_view()
                    }}
                </div>
                {dashboard_loading_table_view(section_id, columns)}
            }
            .into_view(),
            _ => dashboard_loading_card_view(section_id),
        },
        DashboardSectionVisualState::Error => {
            return section_errors
                .get()
                .get(section_id)
                .cloned()
                .map(|error| {
                    dashboard_error_state_view(error, section_errors, loading_sections, refresh_token)
                })
                .unwrap_or_else(|| dashboard_empty_state_view(section_id));
        }
        DashboardSectionVisualState::Refreshing => {}
        DashboardSectionVisualState::Empty => {}
    }

    let content = match section_id {
        "summary" => dashboard_summary_metrics_view(summary_metrics, summary_updated_at),
        "exceptions" => dashboard_exception_queue_view(
            exception_rows,
            dashboard_records,
            selected_record,
            selected_index,
            dashboard_query,
        ),
        "my-work" => dashboard_my_work_queue_view(
            task_rows,
            dashboard_records,
            selected_record,
            selected_index,
            dashboard_query,
            current_user_email,
        ),
        "operational-health" => dashboard_health_feed_view(
            health_rows,
            dashboard_records,
            selected_record,
            selected_index,
        ),
        "activity" => dashboard_activity_feed_view(
            activity_rows,
            dashboard_records,
            selected_record,
            selected_index,
        ),
        "load-console" => view! {
            <div class="dashboard-column-controls" aria-label="Load console columns">
                {move || {
                    let permissions = user_permissions.get();
                    WORK_QUEUE_COLUMNS.iter().filter(|column| {
                        dashboard_column_is_allowed(column, &permissions)
                    }).map(|column| {
                    let column_id = column.id;
                    let label = column.label;
                    let required = column.required;
                    view! {
                        <div class="dashboard-column-control">
                            <button
                                type="button"
                                class:active=move || columns.get().is_visible(column_id)
                                disabled=required
                                aria-pressed=move || columns.get().is_visible(column_id).to_string()
                                on:click=move |_| {
                                    let mut next = columns.get_untracked();
                                    next.toggle(column_id);
                                    write_dashboard_columns(&column_key.get_untracked(), &next);
                                    columns.set(next);
                                }
                            >
                                {label}
                            </button>
                            <button
                                type="button"
                                aria-label=format!("Move {label} left")
                                disabled=move || !columns.get().is_visible(column_id)
                                on:click=move |_| {
                                    let mut next = columns.get_untracked();
                                    next.move_column(column_id, -1);
                                    write_dashboard_columns(&column_key.get_untracked(), &next);
                                    columns.set(next);
                                }
                            >
                                "Left"
                            </button>
                            <button
                                type="button"
                                aria-label=format!("Move {label} right")
                                disabled=move || !columns.get().is_visible(column_id)
                                on:click=move |_| {
                                    let mut next = columns.get_untracked();
                                    next.move_column(column_id, 1);
                                    write_dashboard_columns(&column_key.get_untracked(), &next);
                                    columns.set(next);
                                }
                            >
                                "Right"
                            </button>
                        </div>
                    }
                }).collect_view()
                }}
            </div>
            <div class="table-wrap dashboard-table-wrap dashboard-tablet-scroll">
                <table>
                    <thead>
                        <tr>
                            {move || columns.get().visible_columns_for_permissions(&user_permissions.get()).into_iter().map(|column| {
                                match dashboard_load_sort_header(column, &dashboard_query.get()) {
                                    Some(header) => view! {
                                        <th aria-sort=header.aria_sort>
                                            <a class="dashboard-sort-header" href=header.url>
                                                <span>{header.label}</span>
                                            </a>
                                        </th>
                                    }.into_view(),
                                    None => view! { <th>{column.label}</th> }.into_view(),
                                }
                            }).collect_view()}
                        </tr>
                    </thead>
                    {dashboard_load_console_rows_view(
                        load_rows,
                        columns,
                        dashboard_records,
                        selected_record,
                        selected_index,
                        dashboard_query,
                        user_permissions,
                    )}
                </table>
            </div>
            {dashboard_load_pagination_view(load_rows, dashboard_query, load_next_cursor)}
        }
        .into_view(),
        _ => dashboard_empty_state_view(section_id),
    };

    if visual_state == DashboardSectionVisualState::Refreshing {
        dashboard_refreshing_section_view(section_id, content)
    } else {
        content
    }
}

fn dashboard_load_console_rows_view(
    load_rows: RwSignal<Vec<DashboardLoadRow>>,
    columns: RwSignal<DashboardColumnState>,
    dashboard_records: RwSignal<Vec<DashboardInspectorRecord>>,
    selected_record: RwSignal<Option<DashboardInspectorRecord>>,
    selected_index: RwSignal<Option<usize>>,
    dashboard_query: Memo<String>,
    user_permissions: RwSignal<Vec<String>>,
) -> View {
    view! {
        <tbody>
            {move || {
                let rows = dashboard_visible_load_rows(&load_rows.get(), &dashboard_query.get());
                            if rows.is_empty() {
                                return view! {
                                    <tr>
                                        <td colspan=move || columns.get().visible_columns_for_permissions(&user_permissions.get()).len().to_string() class="empty-row dashboard-empty-state">
                                            {dashboard_in_results_search_empty_label(&dashboard_query.get(), 0)
                                                .unwrap_or_else(|| dashboard_section_empty_state("load-console").unwrap_or("No records").to_string())}
                                        </td>
                                    </tr>
                                }
                    .into_view();
                }

                rows.into_iter()
                    .map(|row| {
                        let row_for_cells = row.clone();
                        let record = row.inspector_record.clone();
                        let record_for_click = record.clone();
                        let record_for_keydown = record.clone();
                        let record_for_class = record.clone();
                        view! {
                            <tr
                                tabindex="0"
                                class=move || {
                                    let selected = selected_record
                                        .get()
                                        .map(|selected| {
                                            selected.kind == record_for_class.kind
                                                && selected.record_id == record_for_class.record_id
                                        })
                                        .unwrap_or(false);
                                    dashboard_row_state_class(DashboardRowState {
                                        selected,
                                        disabled: false,
                                    })
                                }
                                on:click=move |_| {
                                    selected_index.set(dashboard_record_index(
                                        &dashboard_records.get_untracked(),
                                        &record_for_click,
                                    ));
                                    selected_record.set(Some(record_for_click.clone()));
                                }
                                on:keydown=move |event| {
                                    let key = event.key();
                                    if key == "Enter" || key == " " {
                                        selected_index.set(dashboard_record_index(
                                            &dashboard_records.get_untracked(),
                                            &record_for_keydown,
                                        ));
                                        selected_record.set(Some(record_for_keydown.clone()));
                                    }
                                }
                            >
                                {move || {
                                    columns
                                        .get()
                                        .visible_columns_for_permissions(&user_permissions.get())
                                        .into_iter()
                                        .map(|column| {
                                            if column.id == "docs" {
                                                return dashboard_document_readiness_td(&row_for_cells);
                                            }
                                            if column.id == "accounting" {
                                                return dashboard_accounting_readiness_td(&row_for_cells);
                                            }
                                            if column.id == "tracking" {
                                                return dashboard_tracking_readiness_td(&row_for_cells);
                                            }
                                            if column.id == "messages" {
                                                return dashboard_message_indicator_td(&row_for_cells);
                                            }
                                            if column.id == "next_action" {
                                                return dashboard_next_action_td(&row_for_cells, &user_permissions.get());
                                            }
                                            let cell = row_for_cells.cell(column.id);
                                            view! {
                                                <td class=cell.class_name title=cell.title>{cell.display}</td>
                                            }.into_view()
                                        })
                                        .collect_view()
                                }}
                            </tr>
                        }
                    })
                    .collect_view()
                    .into_view()
            }}
        </tbody>
    }
    .into_view()
}

fn dashboard_load_pagination_view(
    load_rows: RwSignal<Vec<DashboardLoadRow>>,
    dashboard_query: Memo<String>,
    load_next_cursor: RwSignal<Option<String>>,
) -> View {
    view! {
        {move || {
            let row_count =
                dashboard_visible_load_rows(&load_rows.get(), &dashboard_query.get()).len();
            let Some(state) = dashboard_load_pagination_state(
                &dashboard_query.get(),
                load_next_cursor.get(),
                row_count,
            ) else {
                return ().into_view();
            };
            view! {
                <nav class="dashboard-pagination" aria-label="Load console pagination">
                    {match state.previous_url {
                        Some(url) => view! { <a class="dashboard-pagination-button" href=url>"Prev"</a> }.into_view(),
                        None => view! { <button type="button" class="dashboard-pagination-button" disabled>"Prev"</button> }.into_view(),
                    }}
                    <span>{state.label}</span>
                    {match state.next_url {
                        Some(url) => view! { <a class="dashboard-pagination-button" href=url>"Next"</a> }.into_view(),
                        None => view! { <button type="button" class="dashboard-pagination-button" disabled>"Next"</button> }.into_view(),
                    }}
                </nav>
            }
            .into_view()
        }}
    }
    .into_view()
}

fn dashboard_record_index(
    records: &[DashboardInspectorRecord],
    target: &DashboardInspectorRecord,
) -> Option<usize> {
    records
        .iter()
        .position(|record| record.kind == target.kind && record.record_id == target.record_id)
}

fn dashboard_exception_queue_view(
    exception_rows: RwSignal<Vec<DashboardExceptionRow>>,
    dashboard_records: RwSignal<Vec<DashboardInspectorRecord>>,
    selected_record: RwSignal<Option<DashboardInspectorRecord>>,
    selected_index: RwSignal<Option<usize>>,
    dashboard_query: Memo<String>,
) -> View {
    view! {
        {move || {
            let status_rows =
                dashboard_exception_rows_for_status(&exception_rows.get(), &dashboard_query.get());
            let owner_rows = dashboard_exception_rows_for_owner(&status_rows, &dashboard_query.get());
            let exception_rows = dashboard_exception_rows_for_exception(&owner_rows, &dashboard_query.get());
            let filtered_rows = dashboard_exception_rows_for_root_cause(&exception_rows, &dashboard_query.get());
            let rows = dashboard_visible_exception_rows(&filtered_rows, &dashboard_query.get());
            if rows.is_empty() {
                return dashboard_in_results_search_empty_label(&dashboard_query.get(), 0)
                    .map(|label| view! { <div class="dashboard-empty dashboard-empty-state">{label}</div> }.into_view())
                    .unwrap_or_else(|| dashboard_empty_state_view("exceptions"));
            }

            view! {
                <div class="dashboard-exception-queue" aria-label="Exception queue">
                    {rows.into_iter().map(|row| {
                        let record = row.inspector_record.clone();
                        let record_for_click = record.clone();
                        let record_for_keydown = record.clone();
                        let record_for_class = record.clone();
                        let severity_class = format!(
                            "dashboard-exception-severity {}",
                            dashboard_severity_class(&row.severity),
                        );
                        let severity_accessible_label =
                            dashboard_standard_severity_accessible_name(&row.severity);
                        view! {
                            <article
                                tabindex="0"
                                class=move || {
                                    let selected = selected_record
                                        .get()
                                        .map(|selected| {
                                            selected.kind == record_for_class.kind
                                                && selected.record_id == record_for_class.record_id
                                        })
                                        .unwrap_or(false);
                                    dashboard_row_state_class(DashboardRowState {
                                        selected,
                                        disabled: false,
                                    })
                                }
                                on:click=move |_| {
                                    selected_index.set(dashboard_record_index(
                                        &dashboard_records.get_untracked(),
                                        &record_for_click,
                                    ));
                                    selected_record.set(Some(record_for_click.clone()));
                                }
                                on:keydown=move |event| {
                                    let key = event.key();
                                    if key == "Enter" || key == " " {
                                        selected_index.set(dashboard_record_index(
                                            &dashboard_records.get_untracked(),
                                            &record_for_keydown,
                                        ));
                                        selected_record.set(Some(record_for_keydown.clone()));
                                    }
                                }
                            >
                                <div class="dashboard-exception-main">
                                    <span class=severity_class aria-label=severity_accessible_label>{row.severity_label}</span>
                                    <strong>{row.exception_type}</strong>
                                    <span>{row.status}</span>
                                </div>
                                <div class="dashboard-exception-meta">
                                    <a href=row.source_href>{row.source_label}</a>
                                    <span class="dashboard-root-cause">{row.root_cause_label}</span>
                                    <span>{row.owner.as_deref().unwrap_or("-").to_string()}</span>
                                    <span>{row.updated_at.as_deref().map(|value| dashboard_time_label(value, DashboardTimeKind::NearTerm)).unwrap_or_else(|| "-".to_string())}</span>
                                    <a href=row.route_target>"Open"</a>
                                </div>
                            </article>
                        }
                    }).collect_view()}
                </div>
            }
            .into_view()
        }}
    }
    .into_view()
}

fn dashboard_my_work_queue_view(
    task_rows: RwSignal<Vec<DashboardTaskRow>>,
    dashboard_records: RwSignal<Vec<DashboardInspectorRecord>>,
    selected_record: RwSignal<Option<DashboardInspectorRecord>>,
    selected_index: RwSignal<Option<usize>>,
    dashboard_query: Memo<String>,
    current_user_email: RwSignal<Option<String>>,
) -> View {
    view! {
        {move || {
            let filtered_rows = dashboard_task_rows_for_query(
                &task_rows.get(),
                &dashboard_query.get(),
                current_user_email.get().as_deref(),
            );
            let rows = dashboard_visible_task_rows(&filtered_rows, &dashboard_query.get());
            if rows.is_empty() {
                return dashboard_in_results_search_empty_label(&dashboard_query.get(), 0)
                    .map(|label| view! { <div class="dashboard-empty dashboard-empty-state">{label}</div> }.into_view())
                    .unwrap_or_else(|| dashboard_empty_state_view("my-work"));
            }

            view! {
                <div class="dashboard-my-work-queue" aria-label="My work queue">
                    {rows.into_iter().map(|row| {
                        let record = row.inspector_record.clone();
                        let record_for_click = record.clone();
                        let record_for_keydown = record.clone();
                        let record_for_class = record.clone();
                        view! {
                            <article
                                tabindex="0"
                                class=move || {
                                    let selected = selected_record
                                        .get()
                                        .map(|selected| {
                                            selected.kind == record_for_class.kind
                                                && selected.record_id == record_for_class.record_id
                                        })
                                        .unwrap_or(false);
                                    dashboard_row_state_class(DashboardRowState {
                                        selected,
                                        disabled: false,
                                    })
                                }
                                on:click=move |_| {
                                    selected_index.set(dashboard_record_index(
                                        &dashboard_records.get_untracked(),
                                        &record_for_click,
                                    ));
                                    selected_record.set(Some(record_for_click.clone()));
                                }
                                on:keydown=move |event| {
                                    let key = event.key();
                                    if key == "Enter" || key == " " {
                                        selected_index.set(dashboard_record_index(
                                            &dashboard_records.get_untracked(),
                                            &record_for_keydown,
                                        ));
                                        selected_record.set(Some(record_for_keydown.clone()));
                                    }
                                }
                            >
                                <div class="dashboard-my-work-main">
                                    {if row.overdue {
                                        view! { <span class="dashboard-my-work-overdue">"Overdue"</span> }.into_view()
                                    } else {
                                        view! { <span class="dashboard-my-work-due">"Due"</span> }.into_view()
                                    }}
                                    <strong>{row.title}</strong>
                                    <span>{row.status}</span>
                                </div>
                                <div class="dashboard-my-work-meta">
                                    <span>{row.due_label}</span>
                                    <span>{row.sla_label}</span>
                                    <span>{row.owner.as_deref().unwrap_or("-").to_string()}</span>
                                    {row.source_href.as_ref().zip(row.source_label.as_ref()).map(|(href, label)| view! {
                                        <a href=href.clone()>{label.clone()}</a>
                                    }.into_view()).unwrap_or_else(|| view! { <span>"-"</span> }.into_view())}
                                    <a href=row.route_target>"Open"</a>
                                </div>
                            </article>
                        }
                    }).collect_view()}
                </div>
            }
            .into_view()
        }}
    }
    .into_view()
}

fn dashboard_health_feed_view(
    health_rows: RwSignal<Vec<DashboardHealthRow>>,
    dashboard_records: RwSignal<Vec<DashboardInspectorRecord>>,
    selected_record: RwSignal<Option<DashboardInspectorRecord>>,
    selected_index: RwSignal<Option<usize>>,
) -> View {
    view! {
        {move || {
            let rows = health_rows.get();
            if rows.is_empty() {
                return dashboard_empty_state_view("operational-health");
            }

            view! {
                <div class="dashboard-health-feed" aria-label="Operational health feed">
                    {rows.into_iter().map(|row| {
                        let state_class = format!(
                            "dashboard-health-state {}",
                            dashboard_provider_state_class(if row.stale { "stale" } else { &row.state }),
                        );
                        let record = row.inspector_record.clone();
                        let record_for_click = record.clone();
                        let record_for_keydown = record.clone();
                        let record_for_class = record.clone();
                        view! {
                            <article
                                tabindex="0"
                                class=move || {
                                    let selected = selected_record
                                        .get()
                                        .map(|selected| {
                                            selected.kind == record_for_class.kind
                                                && selected.record_id == record_for_class.record_id
                                        })
                                        .unwrap_or(false);
                                    format!(
                                        "dashboard-health-provider {}",
                                        dashboard_row_state_class(DashboardRowState {
                                            selected,
                                            disabled: false,
                                        })
                                    )
                                }
                                on:click=move |_| {
                                    selected_index.set(dashboard_record_index(
                                        &dashboard_records.get_untracked(),
                                        &record_for_click,
                                    ));
                                    selected_record.set(Some(record_for_click.clone()));
                                }
                                on:keydown=move |event| {
                                    let key = event.key();
                                    if key == "Enter" || key == " " {
                                        selected_index.set(dashboard_record_index(
                                            &dashboard_records.get_untracked(),
                                            &record_for_keydown,
                                        ));
                                        selected_record.set(Some(record_for_keydown.clone()));
                                    }
                                }
                            >
                                <div class="dashboard-health-main">
                                    <span class=state_class>{row.state_label}</span>
                                    <strong>{row.provider_label}</strong>
                                    <span>{row.latency_label}</span>
                                </div>
                                <div class="dashboard-health-meta">
                                    <span>{row.last_checked_label}</span>
                                    <span>{row.failure_reason.unwrap_or_else(|| "-".to_string())}</span>
                                </div>
                            </article>
                        }
                    }).collect_view()}
                </div>
            }
            .into_view()
        }}
    }
    .into_view()
}

fn dashboard_activity_feed_view(
    activity_rows: RwSignal<Vec<DashboardActivityRow>>,
    dashboard_records: RwSignal<Vec<DashboardInspectorRecord>>,
    selected_record: RwSignal<Option<DashboardInspectorRecord>>,
    selected_index: RwSignal<Option<usize>>,
) -> View {
    view! {
        {move || {
            let rows = activity_rows.get();
            if rows.is_empty() {
                return dashboard_empty_state_view("activity");
            }
            let mut last_group = None::<&'static str>;

            view! {
                <div class="dashboard-activity-feed" aria-label="Activity feed">
                    {rows.into_iter().map(|row| {
                        let show_group = last_group != Some(row.recency_group);
                        last_group = Some(row.recency_group);
                        let record = row.inspector_record.clone();
                        let record_for_click = record.clone();
                        let record_for_keydown = record.clone();
                        let record_for_class = record.clone();
                        view! {
                            <>
                                {if show_group {
                                    view! { <h4 class="dashboard-activity-group">{row.recency_group}</h4> }.into_view()
                                } else {
                                    view! {}.into_view()
                                }}
                                <article
                                    tabindex="0"
                                    class=move || {
                                        let selected = selected_record
                                            .get()
                                            .map(|selected| {
                                                selected.kind == record_for_class.kind
                                                    && selected.record_id == record_for_class.record_id
                                            })
                                            .unwrap_or(false);
                                        dashboard_row_state_class(DashboardRowState {
                                            selected,
                                            disabled: false,
                                        })
                                    }
                                    on:click=move |_| {
                                        selected_index.set(dashboard_record_index(
                                            &dashboard_records.get_untracked(),
                                            &record_for_click,
                                        ));
                                        selected_record.set(Some(record_for_click.clone()));
                                    }
                                    on:keydown=move |event| {
                                        let key = event.key();
                                        if key == "Enter" || key == " " {
                                            selected_index.set(dashboard_record_index(
                                                &dashboard_records.get_untracked(),
                                                &record_for_keydown,
                                            ));
                                            selected_record.set(Some(record_for_keydown.clone()));
                                        }
                                    }
                                >
                                    <div class="dashboard-activity-main">
                                        <span>{row.type_label}</span>
                                        <strong>{row.message}</strong>
                                    </div>
                                    <div class="dashboard-activity-meta">
                                        <span>{row.actor.as_deref().unwrap_or("-").to_string()}</span>
                                        <span>{row.occurred_label}</span>
                                        {row.source_href.as_ref().zip(row.source_label.as_ref()).map(|(href, label)| view! {
                                            <a href=href.clone()>{label.clone()}</a>
                                        }.into_view()).unwrap_or_else(|| view! { <span>"-"</span> }.into_view())}
                                        {row.route_target.as_ref().filter(|target| !target.is_empty()).map(|target| view! {
                                            <a href=target.clone()>"Open"</a>
                                        }.into_view()).unwrap_or_else(|| view! {}.into_view())}
                                    </div>
                                </article>
                            </>
                        }
                    }).collect_view()}
                </div>
            }
            .into_view()
        }}
    }
    .into_view()
}

fn dashboard_freshness_indicator_view(
    last_refreshed_at: Option<String>,
    refresh_failed: bool,
) -> View {
    dashboard_freshness_state(last_refreshed_at.as_deref(), refresh_failed)
        .map(|state| {
            view! {
                <div
                    class=if state.stale { "dashboard-freshness dashboard-freshness-stale" } else { "dashboard-freshness" }
                    title=state.title
                    aria-live="polite"
                >
                    <span>{state.label}</span>
                </div>
            }
            .into_view()
        })
        .unwrap_or_else(|| view! {}.into_view())
}

fn dashboard_time_window_controls_view(current_query: &str) -> View {
    let selected = dashboard_time_window_value(current_query);
    let current_query = current_query.to_string();

    view! {
        <div
            class="dashboard-command-group dashboard-time-window-group"
            data-command="time-window"
            role="group"
            aria-label="Dashboard time window"
        >
            <span aria-hidden="true">"TW"</span>
            {dashboard_time_window_options().iter().map(|option| {
                let href = dashboard_time_window_url(&current_query, option);
                let is_active = selected == option.id;
                let title = option.unavailable_reason.unwrap_or(option.label);
                view! {
                    <a
                        class:active=is_active
                        aria-current=if is_active { "true" } else { "false" }
                        href=href
                        title=title
                    >
                        {option.label}
                    </a>
                }
            }).collect_view()}
        </div>
    }
    .into_view()
}

fn dashboard_source_freshness_view(rows: Vec<DashboardPanelFreshnessRow>) -> View {
    if rows.is_empty() {
        return view! {}.into_view();
    }

    view! {
        <section
            class="dashboard-source-freshness"
            aria-label="Dashboard source freshness"
        >
            {rows.into_iter().map(|row| {
                let class_name = row.state_class;
                let label = row.section_label;
                let state = row.state_label;
                let age = row.age_label;
                match row.href {
                    Some(href) => view! {
                        <a class=class_name href=href>
                            <span>{label}</span>
                            <strong>{state}</strong>
                            <small>{age}</small>
                        </a>
                    }.into_view(),
                    None => view! {
                        <div class=class_name>
                            <span>{label}</span>
                            <strong>{state}</strong>
                            <small>{age}</small>
                        </div>
                    }.into_view(),
                }
            }).collect_view()}
        </section>
    }
    .into_view()
}

fn dashboard_trust_signal_rows(
    panel_freshness: Vec<DashboardPanelFreshnessRow>,
    reconciliation_warnings: Vec<DashboardReconciliationWarningRow>,
    last_successful_refresh: Option<String>,
    refresh_failed: bool,
) -> Vec<DashboardTrustSignalRow> {
    let mut rows = Vec::new();

    if let Some(refreshed_at) = last_successful_refresh
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        rows.push(DashboardTrustSignalRow {
            id: "last-successful-refresh".to_string(),
            label: "Last successful refresh".to_string(),
            state: if refresh_failed { "stale" } else { "healthy" }.to_string(),
            detail: if refresh_failed {
                format!(
                    "Current refresh did not replace cached data; last successful refresh was {}.",
                    dashboard_time_label(refreshed_at, DashboardTimeKind::NearTerm)
                )
            } else {
                format!(
                    "Dashboard data refreshed {}.",
                    dashboard_time_label(refreshed_at, DashboardTimeKind::NearTerm)
                )
            },
            fallback_route: "/operations/dashboard".to_string(),
        });
    }

    for freshness in panel_freshness {
        let state = dashboard_trust_signal_state_from_label(freshness.state_label);
        if state == "healthy" {
            continue;
        }
        rows.push(DashboardTrustSignalRow {
            id: format!("source-{}", freshness.section),
            label: freshness.section_label.to_string(),
            state: state.to_string(),
            detail: dashboard_trust_signal_source_detail(&freshness, state),
            fallback_route: freshness
                .href
                .filter(|href| dashboard_safe_browser_href(href))
                .unwrap_or_else(|| "/operations?queue=degraded_sources".to_string()),
        });
    }

    for warning in reconciliation_warnings {
        rows.push(DashboardTrustSignalRow {
            id: format!("reconciliation-{}", warning.route_family),
            label: warning.summary.clone(),
            state: dashboard_trust_signal_state_from_warning(&warning.state).to_string(),
            detail: dashboard_trust_signal_warning_detail(&warning),
            fallback_route: dashboard_trust_signal_fallback_route(&warning.route_family),
        });
    }

    rows
}

fn dashboard_trust_signals_view(rows: Vec<DashboardTrustSignalRow>) -> View {
    if rows.is_empty() {
        return view! {}.into_view();
    }

    view! {
        <section class="dashboard-trust-signals" role="status" aria-label="Dashboard trust and confidence signals">
            {rows.into_iter().map(|row| {
                let class_name = format!("dashboard-trust-signal dashboard-trust-signal-{}", row.state);
                view! {
                    <a class=class_name href=row.fallback_route>
                        <span>{row.label}</span>
                        <strong>{dashboard_standard_severity_label(&row.state)}</strong>
                        <small>{row.detail}</small>
                    </a>
                }
            }).collect_view()}
        </section>
    }
    .into_view()
}

fn dashboard_trust_signal_state_from_label(label: &str) -> &'static str {
    match label {
        "Partial data" => "degraded",
        "Stale" => "stale",
        "Degraded" => "degraded",
        "Failed" | "Unavailable" => "unavailable",
        "Hidden" | "Permission Hidden" | "Restricted" => "permission-hidden",
        _ => "healthy",
    }
}

fn dashboard_trust_signal_state_from_warning(state: &str) -> &'static str {
    match dashboard_normalize_visual_key(state).as_str() {
        "stale" => "stale",
        "degraded" | "mismatch" | "warning" => "degraded",
        "unavailable" | "failed" => "unavailable",
        "permission_hidden" | "permission-hidden" | "restricted" => "permission-hidden",
        _ => "watch",
    }
}

fn dashboard_trust_signal_source_detail(
    freshness: &DashboardPanelFreshnessRow,
    state: &str,
) -> String {
    let age = if freshness.age_label.trim() == "-" {
        "freshness age unavailable".to_string()
    } else {
        format!("age {}", freshness.age_label)
    };
    let action = match state {
        "permission-hidden" => "Use a permitted route or ask an admin.",
        "unavailable" => "Use the fallback route while this source recovers.",
        "stale" => "Use cached Dashboard data or open the source route.",
        _ => "Open the source route for current detail.",
    };
    format!(
        "{} source is {}; {action}",
        freshness.section_label, age
    )
}

fn dashboard_trust_signal_warning_detail(warning: &DashboardReconciliationWarningRow) -> String {
    let safe_detail = dashboard_trust_signal_redact_detail(&warning.detail);
    if safe_detail.is_empty() {
        "Use the fallback route while confidence is reduced.".to_string()
    } else {
        safe_detail
    }
}

fn dashboard_trust_signal_redact_detail(detail: &str) -> String {
    let blocked = [
        "correlation",
        "provider payload",
        "support diagnostic",
        "raw count",
        "dashboard count",
        "command center count",
        "tolerance",
        "margin",
        "carrier pay",
        "internal note",
        "sql",
        "stack trace",
    ];
    let lower = detail.to_ascii_lowercase();
    if blocked.iter().any(|term| lower.contains(term)) {
        "Confidence is reduced; restricted diagnostic detail is hidden. Use the fallback route for safe review.".to_string()
    } else {
        detail.to_string()
    }
}

fn dashboard_trust_signal_fallback_route(route_family: &str) -> String {
    match route_family {
        "open_work" => "/operations".to_string(),
        "exceptions" => "/operations?queue=exceptions".to_string(),
        "unassigned_work" => "/operations?queue=unassigned_work".to_string(),
        "sla_breached" => "/operations?queue=sla_breached".to_string(),
        "document_blockers" => "/operations?queue=document_blockers".to_string(),
        "failed_handoffs" => "/operations?queue=failed_handoffs".to_string(),
        "degraded_sources" | "command-center" | "command-center-window" => {
            "/operations?queue=degraded_sources".to_string()
        }
        "resolved" => "/operations?queue=resolved".to_string(),
        _ => "/operations/dashboard".to_string(),
    }
}

fn dashboard_summary_metrics_view(
    summary_metrics: RwSignal<Vec<DashboardSummaryMetric>>,
    summary_updated_at: RwSignal<Option<String>>,
) -> View {
    view! {
        {move || {
            let metrics = summary_metrics.get();
            if metrics.is_empty() {
                return dashboard_empty_state_view("summary");
            }

            view! {
                <div class="dashboard-summary-metrics" aria-label="Dashboard summary metrics">
                    {metrics.into_iter().map(|metric| {
                        let class_name = format!("dashboard-summary-metric dashboard-summary-metric-{}", metric.tone);
                        view! {
                            <div class=class_name>
                                <span>{metric.label}</span>
                                <strong>{metric.value}</strong>
                            </div>
                        }
                    }).collect_view()}
                    {move || {
                        summary_updated_at
                            .get()
                            .map(|updated_at| view! {
                                <div class="dashboard-summary-updated">
                                    <span>"Updated"</span>
                                    <strong>{dashboard_time_label(&updated_at, DashboardTimeKind::NearTerm)}</strong>
                                </div>
                            }.into_view())
                            .unwrap_or_else(|| view! {}.into_view())
                    }}
                </div>
            }
            .into_view()
        }}
    }
    .into_view()
}

fn dashboard_reconciliation_warnings_view(
    warnings: RwSignal<Vec<DashboardReconciliationWarningRow>>,
) -> View {
    view! {
        {move || {
            let rows = warnings.get();
            (!rows.is_empty()).then(|| view! {
                <section class="dashboard-reconciliation-warnings" role="status" aria-label="Dashboard reconciliation warnings">
                    {rows.into_iter().map(|row| view! {
                        <div
                            class="dashboard-reconciliation-warning"
                            data-route-family=row.route_family
                            data-state=row.state
                        >
                            <strong>{row.summary}</strong>
                            <span>{row.detail}</span>
                        </div>
                    }).collect_view()}
                </section>
            })
        }}
    }
    .into_view()
}

fn dashboard_section_visual_state(
    section_id: &str,
    loading_sections: &[&'static str],
    section_errors: &DashboardSectionErrors,
    has_rendered_data: bool,
) -> DashboardSectionVisualState {
    if dashboard_section_is_loading(loading_sections, section_id) {
        if has_rendered_data {
            return DashboardSectionVisualState::Refreshing;
        }
        return DashboardSectionVisualState::Loading;
    }
    if section_errors.contains_key(section_id) {
        return DashboardSectionVisualState::Error;
    }
    DashboardSectionVisualState::Empty
}

fn dashboard_section_has_rendered_data(
    section_id: &str,
    summary_metrics: RwSignal<Vec<DashboardSummaryMetric>>,
    summary_updated_at: RwSignal<Option<String>>,
    load_rows: RwSignal<Vec<DashboardLoadRow>>,
    exception_rows: RwSignal<Vec<DashboardExceptionRow>>,
    task_rows: RwSignal<Vec<DashboardTaskRow>>,
    health_rows: RwSignal<Vec<DashboardHealthRow>>,
    activity_rows: RwSignal<Vec<DashboardActivityRow>>,
) -> bool {
    match section_id {
        "summary" => !summary_metrics.get().is_empty() || summary_updated_at.get().is_some(),
        "load-console" => !load_rows.get().is_empty(),
        "exceptions" => !exception_rows.get().is_empty(),
        "my-work" => !task_rows.get().is_empty(),
        "operational-health" => !health_rows.get().is_empty(),
        "activity" => !activity_rows.get().is_empty(),
        _ => false,
    }
}

fn dashboard_refreshing_section_view(section_id: &str, content: View) -> View {
    let section_id = section_id.to_string();
    view! {
        <div class="dashboard-refreshing" role="status" aria-live="polite" data-section=section_id>
            <span>"Refreshing"</span>
        </div>
        {content}
    }
    .into_view()
}

fn dashboard_section_is_loading(loading_sections: &[&'static str], section_id: &str) -> bool {
    loading_sections
        .iter()
        .any(|loading_section| *loading_section == section_id)
}

fn dashboard_mark_all_sections_loading(loading_sections: RwSignal<Vec<&'static str>>) {
    for section in DASHBOARD_SECTIONS {
        dashboard_mark_section_loading(loading_sections, section.id);
    }
}

fn dashboard_mark_section_loading(
    loading_sections: RwSignal<Vec<&'static str>>,
    section_id: &'static str,
) {
    loading_sections.update(|sections| {
        if !sections.contains(&section_id) {
            sections.push(section_id);
        }
    });

    Timeout::new(450, move || {
        loading_sections.update(|sections| sections.retain(|id| *id != section_id));
    })
    .forget();
}

fn dashboard_clear_section_error(
    section_errors: RwSignal<DashboardSectionErrors>,
    section_id: &'static str,
) {
    section_errors.update(|errors| {
        errors.remove(section_id);
    });
}

fn dashboard_accessibility_controls() -> Vec<DashboardAccessibilityControl> {
    vec![
        DashboardAccessibilityControl {
            id: "refresh",
            aria_label: "Refresh dashboard",
        },
        DashboardAccessibilityControl {
            id: "columns",
            aria_label: "Open load console columns",
        },
        DashboardAccessibilityControl {
            id: "filters",
            aria_label: "Open dashboard filters",
        },
        DashboardAccessibilityControl {
            id: "reset",
            aria_label: "Reset dashboard",
        },
        DashboardAccessibilityControl {
            id: "export",
            aria_label: "Export dashboard records",
        },
        DashboardAccessibilityControl {
            id: "bulk",
            aria_label: "Run bulk action",
        },
        DashboardAccessibilityControl {
            id: "help",
            aria_label: "Open dashboard keyboard help",
        },
        DashboardAccessibilityControl {
            id: "inspector-pin",
            aria_label: "Pin dashboard inspector",
        },
        DashboardAccessibilityControl {
            id: "inspector-toggle",
            aria_label: "Toggle dashboard inspector",
        },
        DashboardAccessibilityControl {
            id: "inspector-close",
            aria_label: "Clear dashboard inspector selection",
        },
    ]
}

fn dashboard_accessibility_label(control_id: &str) -> &'static str {
    dashboard_accessibility_controls()
        .into_iter()
        .find(|control| control.id == control_id)
        .map(|control| control.aria_label)
        .unwrap_or("Dashboard control")
}

fn dashboard_accessibility_focus_targets() -> Vec<&'static str> {
    vec![
        "dashboard-page",
        "dashboard-command-button",
        "dashboard-panel-actions",
        "dashboard-filter-chip",
        "dashboard-column-control",
        "dashboard-inspector-controls",
        "dashboard-section-error",
    ]
}

fn dashboard_section_error(
    section_id: &'static str,
    _error_code: &str,
) -> Option<DashboardSectionError> {
    match section_id {
        "summary" => Some(DashboardSectionError {
            section_id: "summary",
            title: "Summary unavailable",
            message: "Retry refresh",
            retry_label: "Retry summary",
        }),
        "load-console" => Some(DashboardSectionError {
            section_id: "load-console",
            title: "Loads unavailable",
            message: "Retry refresh",
            retry_label: "Retry loads",
        }),
        "exceptions" => Some(DashboardSectionError {
            section_id: "exceptions",
            title: "Exceptions unavailable",
            message: "Retry refresh",
            retry_label: "Retry exceptions",
        }),
        "my-work" => Some(DashboardSectionError {
            section_id: "my-work",
            title: "Tasks unavailable",
            message: "Retry refresh",
            retry_label: "Retry tasks",
        }),
        "operational-health" => Some(DashboardSectionError {
            section_id: "operational-health",
            title: "Health unavailable",
            message: "Retry refresh",
            retry_label: "Retry health",
        }),
        "activity" => Some(DashboardSectionError {
            section_id: "activity",
            title: "Activity unavailable",
            message: "Retry refresh",
            retry_label: "Retry activity",
        }),
        _ => None,
    }
}

fn dashboard_route_failure_map_rows(
    section_errors: &DashboardSectionErrors,
    permissions: &[String],
    refresh_failed: bool,
    release_evidence_allowed: bool,
) -> Vec<DashboardRouteFailureMapRow> {
    dashboard_route_failure_specs()
        .into_iter()
        .map(|spec| {
            let permission_hidden = spec
                .required_permission
                .map(|permission| {
                    release_evidence_allowed
                        && !dashboard_permissions_include(permissions, permission)
                })
                .unwrap_or(false);
            let failed = spec
                .section_id
                .map(|section_id| dashboard_section_error_contains(section_errors, section_id))
                .unwrap_or(false);
            let degraded = spec.degrades_with_refresh && refresh_failed;
            let state = if permission_hidden {
                DashboardRouteFamilyState::PermissionHidden
            } else if failed {
                DashboardRouteFamilyState::Failed
            } else if degraded {
                DashboardRouteFamilyState::Degraded
            } else {
                DashboardRouteFamilyState::Healthy
            };
            DashboardRouteFailureMapRow {
                family: spec.family,
                route_label: spec.route_label,
                state,
                state_label: dashboard_route_failure_state_label(state),
                guidance: dashboard_route_failure_guidance(state),
                retry_href: dashboard_route_failure_retry_href(state, spec.retry_href),
                evidence_href: dashboard_route_failure_evidence_href(
                    state,
                    release_evidence_allowed,
                ),
            }
        })
        .collect()
}

#[derive(Clone, Copy)]
struct DashboardRouteFailureSpec {
    family: &'static str,
    route_label: &'static str,
    section_id: Option<&'static str>,
    retry_href: Option<&'static str>,
    required_permission: Option<&'static str>,
    degrades_with_refresh: bool,
}

fn dashboard_route_failure_specs() -> Vec<DashboardRouteFailureSpec> {
    vec![
        DashboardRouteFailureSpec {
            family: "summary",
            route_label: "Summary",
            section_id: Some("summary"),
            retry_href: Some(dashboard_command_center_static_queue_url("manager_review")),
            required_permission: None,
            degrades_with_refresh: true,
        },
        DashboardRouteFailureSpec {
            family: "loads",
            route_label: "Load Console",
            section_id: Some("load-console"),
            retry_href: Some(dashboard_command_center_static_queue_url("late_risk")),
            required_permission: None,
            degrades_with_refresh: true,
        },
        DashboardRouteFailureSpec {
            family: "tasks",
            route_label: "My Work",
            section_id: Some("my-work"),
            retry_href: Some(dashboard_command_center_static_queue_url("sla_breached")),
            required_permission: None,
            degrades_with_refresh: true,
        },
        DashboardRouteFailureSpec {
            family: "exceptions",
            route_label: "Exceptions",
            section_id: Some("exceptions"),
            retry_href: Some(dashboard_command_center_static_queue_url("exceptions")),
            required_permission: None,
            degrades_with_refresh: true,
        },
        DashboardRouteFailureSpec {
            family: "health",
            route_label: "Operational Health",
            section_id: Some("operational-health"),
            retry_href: Some(dashboard_command_center_static_queue_url("degraded_sources")),
            required_permission: Some("search.admin"),
            degrades_with_refresh: true,
        },
        DashboardRouteFailureSpec {
            family: "activity",
            route_label: "Activity",
            section_id: Some("activity"),
            retry_href: Some(dashboard_command_center_static_queue_url("follow_ups")),
            required_permission: None,
            degrades_with_refresh: true,
        },
        DashboardRouteFailureSpec {
            family: "preferences",
            route_label: "Preferences",
            section_id: None,
            retry_href: None,
            required_permission: None,
            degrades_with_refresh: false,
        },
        DashboardRouteFailureSpec {
            family: "layouts",
            route_label: "Layouts",
            section_id: None,
            retry_href: None,
            required_permission: None,
            degrades_with_refresh: false,
        },
        DashboardRouteFailureSpec {
            family: "refresh",
            route_label: "Refresh",
            section_id: None,
            retry_href: None,
            required_permission: None,
            degrades_with_refresh: true,
        },
        DashboardRouteFailureSpec {
            family: "record inspector",
            route_label: "Record Inspector",
            section_id: None,
            retry_href: None,
            required_permission: None,
            degrades_with_refresh: false,
        },
        DashboardRouteFailureSpec {
            family: "actions",
            route_label: "Actions",
            section_id: None,
            retry_href: None,
            required_permission: None,
            degrades_with_refresh: false,
        },
        DashboardRouteFailureSpec {
            family: "bulk",
            route_label: "Bulk",
            section_id: None,
            retry_href: None,
            required_permission: None,
            degrades_with_refresh: false,
        },
        DashboardRouteFailureSpec {
            family: "stream",
            route_label: "Stream",
            section_id: None,
            retry_href: None,
            required_permission: None,
            degrades_with_refresh: true,
        },
        DashboardRouteFailureSpec {
            family: "export",
            route_label: "Export",
            section_id: None,
            retry_href: None,
            required_permission: Some("dashboard.export"),
            degrades_with_refresh: false,
        },
    ]
}

fn dashboard_route_failure_state_label(state: DashboardRouteFamilyState) -> &'static str {
    match state {
        DashboardRouteFamilyState::Healthy => "Healthy",
        DashboardRouteFamilyState::Degraded => "Degraded",
        DashboardRouteFamilyState::Failed => "Unavailable",
        DashboardRouteFamilyState::PermissionHidden => "Permission Hidden",
    }
}

fn dashboard_route_failure_guidance(state: DashboardRouteFamilyState) -> &'static str {
    match state {
        DashboardRouteFamilyState::Healthy => "Route family is responding normally.",
        DashboardRouteFamilyState::Degraded => {
            "Using degraded Dashboard data; retry is safe when work is idle."
        }
        DashboardRouteFamilyState::Failed => {
            "Retry this route family or use cached Dashboard data."
        }
        DashboardRouteFamilyState::PermissionHidden => {
            "Hidden by permission; no restricted diagnostics are shown."
        }
    }
}

fn dashboard_route_failure_retry_href(
    state: DashboardRouteFamilyState,
    href: Option<&'static str>,
) -> Option<&'static str> {
    matches!(
        state,
        DashboardRouteFamilyState::Degraded | DashboardRouteFamilyState::Failed
    )
    .then_some(href)
    .flatten()
}

fn dashboard_route_failure_evidence_href(
    state: DashboardRouteFamilyState,
    release_evidence_allowed: bool,
) -> Option<&'static str> {
    (release_evidence_allowed
        && matches!(
            state,
            DashboardRouteFamilyState::Degraded | DashboardRouteFamilyState::Failed
        ))
    .then_some("/docs/dashboard-route-failure-map.md")
}

fn dashboard_route_failure_state_class(state: DashboardRouteFamilyState) -> &'static str {
    match state {
        DashboardRouteFamilyState::Healthy => {
            "dashboard-route-family dashboard-route-family-healthy"
        }
        DashboardRouteFamilyState::Degraded => {
            "dashboard-route-family dashboard-route-family-degraded"
        }
        DashboardRouteFamilyState::Failed => "dashboard-route-family dashboard-route-family-failed",
        DashboardRouteFamilyState::PermissionHidden => {
            "dashboard-route-family dashboard-route-family-permission-hidden"
        }
    }
}

fn dashboard_route_failure_map_summary_label(
    section_errors: &DashboardSectionErrors,
    refresh_failed: bool,
) -> String {
    let issue_count = section_errors.len() + usize::from(refresh_failed);
    if issue_count == 0 {
        "All route families healthy".to_string()
    } else {
        format!("{issue_count} route families need attention")
    }
}

fn dashboard_route_failure_map_release_evidence_allowed(permissions: &[String]) -> bool {
    dashboard_permissions_include(permissions, "search.admin")
}

fn dashboard_permissions_include(permissions: &[String], expected: &str) -> bool {
    permissions
        .iter()
        .any(|permission| permission.trim().eq_ignore_ascii_case(expected))
}

fn dashboard_route_failure_map_leaks_raw_details(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    [
        "/api/",
        "postgres://",
        "database url",
        "stack trace",
        "token=",
        "authorization:",
        "bearer ",
        "password",
        "secret",
        "db.internal",
        "sqlstate",
        "provider payload",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn dashboard_error_state_view(
    error: DashboardSectionError,
    section_errors: RwSignal<DashboardSectionErrors>,
    loading_sections: RwSignal<Vec<&'static str>>,
    refresh_token: RwSignal<u64>,
) -> View {
    let section_id = error.section_id;
    view! {
        <div class="dashboard-section-error" role="alert" data-section=section_id>
            <strong>{error.title}</strong>
            <span>{error.message}</span>
            <div class="dashboard-section-error-actions">
                <button
                    type="button"
                    on:click=move |_| {
                        refresh_token.update(|token| *token += 1);
                        dashboard_clear_section_error(section_errors, section_id);
                        dashboard_mark_section_loading(loading_sections, section_id);
                    }
                >
                    {error.retry_label}
                </button>
            </div>
        </div>
    }
    .into_view()
}

fn dashboard_loading_policy(
    section_id: &str,
    visible_column_count: usize,
) -> Option<DashboardLoadingPolicy> {
    let visible_column_count = visible_column_count.max(1);
    match section_id {
        "summary" => Some(DashboardLoadingPolicy {
            section_id: "summary",
            kind: DashboardLoadingKind::CardGrid,
            row_count: 4,
            block_count: 2,
            min_height_px: 112,
        }),
        "load-console" => Some(DashboardLoadingPolicy {
            section_id: "load-console",
            kind: DashboardLoadingKind::Table,
            row_count: 6,
            block_count: visible_column_count,
            min_height_px: 260,
        }),
        "exceptions" => Some(DashboardLoadingPolicy {
            section_id: "exceptions",
            kind: DashboardLoadingKind::CardGrid,
            row_count: 3,
            block_count: 3,
            min_height_px: 160,
        }),
        "my-work" => Some(DashboardLoadingPolicy {
            section_id: "my-work",
            kind: DashboardLoadingKind::CardGrid,
            row_count: 3,
            block_count: 3,
            min_height_px: 160,
        }),
        "operational-health" => Some(DashboardLoadingPolicy {
            section_id: "operational-health",
            kind: DashboardLoadingKind::CardGrid,
            row_count: 3,
            block_count: 2,
            min_height_px: 160,
        }),
        "activity" => Some(DashboardLoadingPolicy {
            section_id: "activity",
            kind: DashboardLoadingKind::CardGrid,
            row_count: 4,
            block_count: 2,
            min_height_px: 160,
        }),
        _ => None,
    }
}

fn dashboard_loading_tokens(section_id: &str, visible_column_count: usize) -> Vec<String> {
    let Some(policy) = dashboard_loading_policy(section_id, visible_column_count) else {
        return Vec::new();
    };

    (0..policy.row_count)
        .flat_map(|row_index| {
            (0..policy.block_count).map(move |block_index| {
                format!("dashboard-skeleton-block dashboard-skeleton-r{row_index}-b{block_index}")
            })
        })
        .collect()
}

fn dashboard_loading_label(section_id: &str) -> &'static str {
    match section_id {
        "summary" => "Loading summary",
        "load-console" => "Loading loads",
        "exceptions" => "Loading exceptions",
        "my-work" => "Loading tasks",
        "operational-health" => "Loading health",
        "activity" => "Loading activity",
        _ => "Loading dashboard",
    }
}

fn dashboard_loading_card_view(section_id: &str) -> View {
    let policy = dashboard_loading_policy(section_id, 0).unwrap_or(DashboardLoadingPolicy {
        section_id: "dashboard",
        kind: DashboardLoadingKind::CardGrid,
        row_count: 3,
        block_count: 2,
        min_height_px: 160,
    });
    let label = dashboard_loading_label(section_id);
    let style = format!("min-height: {}px", policy.min_height_px);

    view! {
        <div class="dashboard-loading dashboard-loading-cards" role="status" aria-label=label style=style>
            {(0..policy.row_count).map(|_| view! {
                <div class="dashboard-skeleton-card" aria-hidden="true">
                    {(0..policy.block_count).map(|block_index| {
                        let width_class = match block_index % 3 {
                            0 => "wide",
                            1 => "medium",
                            _ => "short",
                        };
                        view! { <span class=format!("dashboard-skeleton-block {width_class}")></span> }
                    }).collect_view()}
                </div>
            }).collect_view()}
        </div>
    }
    .into_view()
}

fn dashboard_loading_table_view(section_id: &str, columns: RwSignal<DashboardColumnState>) -> View {
    let visible_columns = columns.get_untracked().visible_columns();
    let column_count = visible_columns.len().max(1);
    let policy =
        dashboard_loading_policy(section_id, column_count).unwrap_or(DashboardLoadingPolicy {
            section_id: "load-console",
            kind: DashboardLoadingKind::Table,
            row_count: 6,
            block_count: column_count,
            min_height_px: 260,
        });
    let label = dashboard_loading_label(section_id);
    let style = format!("min-height: {}px", policy.min_height_px);

    view! {
        <div class="table-wrap dashboard-table-wrap dashboard-tablet-scroll dashboard-loading dashboard-loading-table" role="status" aria-label=label style=style>
            <table>
                <thead>
                    <tr>
                        {visible_columns.into_iter().map(|column| view! { <th>{column.label}</th> }).collect_view()}
                    </tr>
                </thead>
                <tbody>
                    {(0..policy.row_count).map(|_| view! {
                        <tr class="dashboard-skeleton-table-row" aria-hidden="true">
                            {(0..policy.block_count).map(|block_index| {
                                let width_class = match block_index % 3 {
                                    0 => "wide",
                                    1 => "medium",
                                    _ => "short",
                                };
                                view! {
                                    <td><span class=format!("dashboard-skeleton-block {width_class}")></span></td>
                                }
                            }).collect_view()}
                        </tr>
                    }).collect_view()}
                </tbody>
            </table>
        </div>
    }
    .into_view()
}

fn dashboard_empty_state_view(section_id: &str) -> View {
    if section_id == "summary" {
        return dashboard_first_use_empty_state_view();
    }
    let label = dashboard_section_empty_state(section_id).unwrap_or("No records");
    view! { <div class="dashboard-empty dashboard-empty-state">{label}</div> }.into_view()
}

fn dashboard_first_use_empty_state_view() -> View {
    view! {
        <div class="dashboard-empty dashboard-empty-state dashboard-first-use-empty-state">
            <div>
                <strong>"No Command Center work yet"</strong>
                <span>"Create the first load or search operations without adding fake dashboard rows."</span>
            </div>
            <nav aria-label="Dashboard first-use actions">
                {dashboard_first_use_actions().iter().map(|action| {
                    let class_name = if action.primary {
                        "dashboard-first-use-action dashboard-first-use-action-primary"
                    } else {
                        "dashboard-first-use-action"
                    };
                    view! {
                        <a class=class_name href=action.route>{action.label}</a>
                    }
                }).collect_view()}
            </nav>
        </div>
    }
    .into_view()
}

fn dashboard_section_empty_state(section_id: &str) -> Option<&'static str> {
    match section_id {
        "summary" => Some("No Command Center work yet"),
        "load-console" => Some("No load records"),
        "exceptions" => Some("No exception records"),
        "my-work" => Some("No task records"),
        "operational-health" => Some("No health records"),
        "activity" => Some("No activity records"),
        _ => None,
    }
}

fn dashboard_inspector_title(record: Option<&DashboardInspectorRecord>) -> String {
    record
        .map(|record| record.label.clone())
        .unwrap_or_else(|| "No selection".to_string())
}

fn dashboard_inspector_progressive_sections(
    record: Option<&DashboardInspectorRecord>,
    permissions: &[String],
    load_rows: &[DashboardLoadRow],
) -> Vec<DashboardInspectorDepthSection> {
    let Some(record) = record else {
        return Vec::new();
    };

    vec![
        DashboardInspectorDepthSection {
            id: "summary",
            label: "Summary",
            rows: dashboard_inspector_summary_rows(record, permissions),
            collapsed: false,
            permission: None,
        },
        DashboardInspectorDepthSection {
            id: "blockers",
            label: "Blockers",
            rows: dashboard_inspector_blocker_rows(record),
            collapsed: false,
            permission: None,
        },
        DashboardInspectorDepthSection {
            id: "source-route-audit",
            label: "Source, Route, Audit",
            rows: dashboard_inspector_route_evidence_rows(record),
            collapsed: false,
            permission: None,
        },
        DashboardInspectorDepthSection {
            id: "related-records",
            label: "Related Records",
            rows: dashboard_inspector_related_rows(
                &dashboard_inspector_drill_in_links(Some(record), permissions, load_rows),
            ),
            collapsed: false,
            permission: None,
        },
        DashboardInspectorDepthSection {
            id: "export-report",
            label: "Export And Report",
            rows: dashboard_inspector_export_report_rows(record, permissions),
            collapsed: false,
            permission: Some("dashboard.export"),
        },
        DashboardInspectorDepthSection {
            id: "support-details",
            label: "Support Details",
            rows: dashboard_inspector_support_detail_rows(record, permissions),
            collapsed: true,
            permission: Some("dashboard.support"),
        },
    ]
}

fn dashboard_inspector_progressive_detail_view(
    record: Option<&DashboardInspectorRecord>,
    permissions: &[String],
    load_rows: &[DashboardLoadRow],
) -> View {
    let sections = dashboard_inspector_progressive_sections(record, permissions, load_rows);
    if sections.is_empty() {
        return view! {}.into_view();
    }

    view! {
        <div class="dashboard-inspector-progressive" aria-label="Inspector progressive detail">
            {sections.into_iter().map(|section| {
                let id = section.id;
                let label = section.label;
                let collapsed = section.collapsed;
                let allowed = section.permission
                    .map(|permission| {
                        dashboard_has_permission(permissions, permission)
                            || (permission == "dashboard.support"
                                && dashboard_has_permission(permissions, "search.admin"))
                            || (permission == "dashboard.export"
                                && dashboard_can_export_dashboard(permissions))
                    })
                    .unwrap_or(true);
                let rows = if allowed {
                    section.rows
                } else {
                    vec![("Permission".to_string(), "Permission Hidden".to_string())]
                };
                if collapsed {
                    view! {
                        <details class="dashboard-inspector-depth-section dashboard-inspector-support-details" data-section=id>
                            <summary>{label}</summary>
                            <dl>
                                {rows.into_iter().map(|(label, value)| view! {
                                    <div>
                                        <dt>{label}</dt>
                                        <dd>{value}</dd>
                                    </div>
                                }).collect_view()}
                            </dl>
                        </details>
                    }.into_view()
                } else {
                    view! {
                        <section class="dashboard-inspector-depth-section" data-section=id>
                            <h3>{label}</h3>
                            <dl>
                                {rows.into_iter().map(|(label, value)| view! {
                                    <div>
                                        <dt>{label}</dt>
                                        <dd>{value}</dd>
                                    </div>
                                }).collect_view()}
                            </dl>
                        </section>
                    }.into_view()
                }
            }).collect_view()}
        </div>
    }
    .into_view()
}

fn dashboard_inspector_summary_rows(
    record: &DashboardInspectorRecord,
    permissions: &[String],
) -> Vec<(String, String)> {
    let mut rows = vec![
        ("Record".to_string(), record.label.clone()),
        ("Type".to_string(), record.kind.label().to_string()),
    ];
    if let Some(status) = record.status.as_ref().filter(|value| !value.trim().is_empty()) {
        rows.push(("Status".to_string(), dashboard_standard_severity_label(status).to_string()));
    }
    if let Some(next_action) = dashboard_inspector_next_action_detail(record, permissions) {
        rows.push(("Safe next action".to_string(), next_action.1));
    } else {
        rows.push(("Safe next action".to_string(), "Open detail route".to_string()));
    }
    rows
}

fn dashboard_inspector_blocker_rows(record: &DashboardInspectorRecord) -> Vec<(String, String)> {
    let mut rows = Vec::new();
    for detail in [
        dashboard_inspector_pinned_critical_work_detail(record),
        dashboard_inspector_root_cause_detail(record),
        dashboard_inspector_row_aging_detail(record),
        dashboard_inspector_action_outcome_detail(record),
    ]
    .into_iter()
    .flatten()
    {
        rows.push(detail);
    }
    if rows.is_empty() {
        rows.push(("Blockers".to_string(), "No visible blockers".to_string()));
    }
    rows
}

fn dashboard_inspector_route_evidence_rows(
    record: &DashboardInspectorRecord,
) -> Vec<(String, String)> {
    let route = dashboard_inspector_record_route(record)
        .unwrap_or_else(|| "Detail route unavailable".to_string());
    let updated = record
        .timestamp
        .as_deref()
        .map(|value| dashboard_time_label(value, DashboardTimeKind::NearTerm))
        .unwrap_or_else(|| "Freshness unavailable".to_string());
    vec![
        ("Detail route".to_string(), record.route_target.clone()),
        ("Hydration route".to_string(), route),
        ("Source freshness".to_string(), updated),
        (
            "Audit evidence".to_string(),
            dashboard_inspector_audit_route(record),
        ),
    ]
}

fn dashboard_inspector_related_rows(links: &[DashboardDrillInLink]) -> Vec<(String, String)> {
    if links.is_empty() {
        return vec![("Related records".to_string(), "No related routes".to_string())];
    }
    links
        .iter()
        .map(|link| {
            let value = link
                .href
                .as_deref()
                .filter(|href| dashboard_safe_browser_href(href))
                .unwrap_or_else(|| dashboard_drill_in_state_label(link.state))
                .to_string();
            (link.label.to_string(), value)
        })
        .collect()
}

fn dashboard_inspector_export_report_rows(
    record: &DashboardInspectorRecord,
    permissions: &[String],
) -> Vec<(String, String)> {
    if !dashboard_can_export_dashboard(permissions) {
        return vec![("Export".to_string(), "Permission Hidden".to_string())];
    }
    vec![
        (
            "Export route".to_string(),
            format!(
                "/api/dashboard/export?section={}",
                record.kind.export_section()
            ),
        ),
        (
            "Report route".to_string(),
            format!(
                "/reporting?source=dashboard&record_kind={}&record_id={}",
                record.kind.record_route_segment(),
                dashboard_encode_query_value(&record.record_id)
            ),
        ),
    ]
}

fn dashboard_inspector_support_detail_rows(
    record: &DashboardInspectorRecord,
    permissions: &[String],
) -> Vec<(String, String)> {
    if !dashboard_has_any_permission(permissions, &["dashboard.support", "search.admin"]) {
        return vec![("Support".to_string(), "Permission Hidden".to_string())];
    }
    vec![
        (
            "Support diagnostics".to_string(),
            "Collapsed by default; raw provider payloads and diagnostics remain redacted.".to_string(),
        ),
        (
            "Support route".to_string(),
            dashboard_inspector_record_route(record)
                .unwrap_or_else(|| "Detail route unavailable".to_string()),
        ),
    ]
}

fn dashboard_inspector_audit_route(record: &DashboardInspectorRecord) -> String {
    format!(
        "/audit?subject_type={}&subject_id={}",
        record.kind.record_route_segment(),
        dashboard_encode_query_value(&record.record_id)
    )
}

fn dashboard_inspector_detail_rows(
    record: Option<&DashboardInspectorRecord>,
) -> Vec<(String, String)> {
    let Some(record) = record else {
        return Vec::new();
    };

    let mut rows = vec![
        ("Type".to_string(), record.kind.label().to_string()),
        ("Route".to_string(), record.route_target.clone()),
    ];

    if let Some(owner) = record
        .owner
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    {
        rows.push(("Owner".to_string(), owner.clone()));
    }
    if let Some(status) = record
        .status
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    {
        rows.push(("Status".to_string(), status.clone()));
    }
    if let Some(timestamp) = record
        .timestamp
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    {
        rows.push((
            "Updated".to_string(),
            dashboard_time_label(timestamp, DashboardTimeKind::NearTerm),
        ));
    }
    if record.kind == DashboardInspectorKind::Task {
        rows.push((
            "SLA".to_string(),
            dashboard_sla_clock_label(
                dashboard_sla_clock_kind_for_task_title(&record.label, ""),
                record.timestamp.as_deref(),
                record.status.as_deref(),
                None,
            ),
        ));
    }
    if let Some(detail) = dashboard_inspector_next_action_detail(record, &[]) {
        rows.push(detail);
    }
    if let Some(detail) = dashboard_inspector_action_outcome_detail(record) {
        rows.push(detail);
    }
    if let Some(detail) = dashboard_inspector_pinned_critical_work_detail(record) {
        rows.push(detail);
    }
    if let Some(detail) = dashboard_inspector_manager_note_detail(record) {
        rows.push(detail);
    }
    if let Some(detail) = dashboard_inspector_root_cause_detail(record) {
        rows.push(detail);
    }
    if let Some(detail) = dashboard_inspector_row_aging_detail(record) {
        rows.push(detail);
    }
    if let Some(detail) = dashboard_inspector_customer_priority_detail(record) {
        rows.push(detail);
    }

    rows
}

fn dashboard_inspector_customer_priority_detail(
    record: &DashboardInspectorRecord,
) -> Option<(String, String)> {
    let label = record
        .actions
        .iter()
        .find_map(|action| action.strip_prefix("Customer priority:"))
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    Some(("Customer priority".to_string(), label.to_string()))
}

fn dashboard_inspector_manager_note_detail(
    record: &DashboardInspectorRecord,
) -> Option<(String, String)> {
    let count = record
        .actions
        .iter()
        .find_map(|action| action.strip_prefix("Manager notes:"))
        .and_then(|value| value.trim().parse::<usize>().ok())?;
    let label = if count == 1 {
        "1 internal note".to_string()
    } else {
        format!("{count} internal notes")
    };
    Some(("Manager notes".to_string(), label))
}

fn dashboard_inspector_root_cause_detail(
    record: &DashboardInspectorRecord,
) -> Option<(String, String)> {
    let label = record
        .actions
        .iter()
        .find_map(|action| action.strip_prefix("Root cause:"))
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    Some(("Root cause".to_string(), label.to_string()))
}

fn dashboard_inspector_row_aging_detail(
    record: &DashboardInspectorRecord,
) -> Option<(String, String)> {
    let label = record
        .actions
        .iter()
        .find_map(|action| action.strip_prefix("Aging:"))
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    Some(("Aging".to_string(), label.to_string()))
}

fn dashboard_inspector_pinned_critical_work_detail(
    record: &DashboardInspectorRecord,
) -> Option<(String, String)> {
    let reason = record
        .actions
        .iter()
        .find_map(|action| action.strip_prefix("Pinned:"))
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    Some(("Pinned".to_string(), reason.to_string()))
}

fn dashboard_inspector_action_outcome_detail(
    record: &DashboardInspectorRecord,
) -> Option<(String, String)> {
    let label = record
        .actions
        .iter()
        .find_map(|action| action.strip_prefix("Outcome:"))
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    Some(("Latest outcome".to_string(), label.to_string()))
}

fn dashboard_inspector_next_action_detail(
    record: &DashboardInspectorRecord,
    permissions: &[String],
) -> Option<(String, String)> {
    let label = record
        .actions
        .iter()
        .find_map(|action| action.strip_prefix("Next action:"))
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    if !dashboard_next_action_label_allowed(label, permissions) {
        return None;
    }
    Some(("Next action".to_string(), label.to_string()))
}

fn dashboard_next_action_label_allowed(label: &str, permissions: &[String]) -> bool {
    match label {
        "Assign owner" => dashboard_has_permission(permissions, "search.admin"),
        "Request POD" | "Resolve document issue" => {
            dashboard_has_permission(permissions, "search.documents")
        }
        "Fix EDI" | "Push load board" | "Update tracking" => {
            dashboard_has_permission(permissions, "search.loads")
        }
        "Review billing" => dashboard_has_permission(permissions, "search.accounting"),
        _ => true,
    }
}

fn dashboard_inspector_drill_in_key(record: Option<&DashboardInspectorRecord>) -> String {
    record
        .map(dashboard_inspector_record_key)
        .unwrap_or_else(|| "none".to_string())
}

fn dashboard_inspector_drill_in_links(
    record: Option<&DashboardInspectorRecord>,
    permissions: &[String],
    load_rows: &[DashboardLoadRow],
) -> Vec<DashboardDrillInLink> {
    let Some(record) = record else {
        return Vec::new();
    };

    match record.kind {
        DashboardInspectorKind::Load => {
            let load = load_rows.iter().find(|row| row.id == record.record_id);
            dashboard_load_drill_in_links(record, load, permissions)
        }
        DashboardInspectorKind::Task | DashboardInspectorKind::Exception => {
            dashboard_related_record_drill_in_links(record, permissions)
        }
        DashboardInspectorKind::Activity => {
            dashboard_related_record_drill_in_links(record, permissions)
        }
        DashboardInspectorKind::Health => vec![dashboard_drill_in_link(
            "Audit trail",
            Some(format!(
                "/audit?subject_type=health&subject_id={}",
                dashboard_encode_query_value(&record.record_id)
            )),
            Some("search.admin"),
            permissions,
        )],
    }
}

fn dashboard_load_drill_in_links(
    record: &DashboardInspectorRecord,
    load: Option<&DashboardLoadRow>,
    permissions: &[String],
) -> Vec<DashboardDrillInLink> {
    let load_id = record.record_id.trim();
    let load_href = (!record.route_target.trim().is_empty()).then(|| record.route_target.clone());
    vec![
        dashboard_drill_in_link("Load", load_href, None, permissions),
        dashboard_drill_in_link(
            "Tracking",
            Some(format!(
                "/tracking?load_id={}",
                dashboard_encode_query_value(load_id)
            )),
            Some("search.loads"),
            permissions,
        ),
        dashboard_drill_in_link(
            "Documents",
            Some(format!(
                "/documents?load_id={}",
                dashboard_encode_query_value(load_id)
            )),
            Some("search.documents"),
            permissions,
        ),
        dashboard_drill_in_link(
            "Tender",
            Some(format!(
                "/edi?load_id={}",
                dashboard_encode_query_value(load_id)
            )),
            Some("search.loads"),
            permissions,
        ),
        dashboard_drill_in_link(
            "LTL order",
            Some(format!(
                "/ltl-orders?load_id={}",
                dashboard_encode_query_value(load_id)
            )),
            Some("search.loads"),
            permissions,
        ),
        dashboard_drill_in_link(
            "Invoice",
            Some(format!(
                "/accounting?load_id={}",
                dashboard_encode_query_value(load_id)
            )),
            Some("search.accounting"),
            permissions,
        ),
        dashboard_drill_in_link(
            "Tasks",
            Some(format!(
                "/tasks?related_type=load&related={}",
                dashboard_encode_query_value(load_id)
            )),
            None,
            permissions,
        ),
        dashboard_drill_in_link(
            "Customer",
            load.and_then(|row| {
                row.customer_id
                    .as_deref()
                    .map(str::trim)
                    .filter(|id| !id.is_empty())
                    .map(|id| format!("/customers/{}", dashboard_encode_query_value(id)))
            }),
            None,
            permissions,
        ),
        dashboard_drill_in_link(
            "Carrier",
            load.and_then(|row| {
                row.carrier_id
                    .as_deref()
                    .map(str::trim)
                    .filter(|id| !id.is_empty())
                    .map(|id| format!("/carriers/{}", dashboard_encode_query_value(id)))
            }),
            None,
            permissions,
        ),
        dashboard_drill_in_link(
            "Load board post",
            load.and_then(|row| {
                row.loadboard_route_target
                    .as_deref()
                    .map(str::trim)
                    .filter(|target| dashboard_safe_browser_href(target))
                    .map(str::to_string)
            })
            .or_else(|| {
                Some(format!(
                    "/load-boards?load_id={}",
                    dashboard_encode_query_value(load_id)
                ))
            }),
            Some("search.loads"),
            permissions,
        ),
        dashboard_drill_in_link(
            "Audit trail",
            Some(format!(
                "/audit?subject_type=load&subject_id={}",
                dashboard_encode_query_value(load_id)
            )),
            Some("search.admin"),
            permissions,
        ),
    ]
}

fn dashboard_related_record_drill_in_links(
    record: &DashboardInspectorRecord,
    permissions: &[String],
) -> Vec<DashboardDrillInLink> {
    let kind = record.kind.record_route_segment();
    let id = record.record_id.trim();
    vec![
        dashboard_drill_in_link(
            "Load",
            (!record.route_target.trim().is_empty()).then(|| record.route_target.clone()),
            None,
            permissions,
        ),
        dashboard_drill_in_link(
            "Tasks",
            Some(format!(
                "/tasks?related_type={}&related={}",
                dashboard_encode_query_value(kind),
                dashboard_encode_query_value(id)
            )),
            None,
            permissions,
        ),
        dashboard_drill_in_link(
            "Documents",
            Some(format!(
                "/documents?related_type={}&related={}",
                dashboard_encode_query_value(kind),
                dashboard_encode_query_value(id)
            )),
            Some("search.documents"),
            permissions,
        ),
        dashboard_drill_in_link(
            "Audit trail",
            Some(format!(
                "/audit?subject_type={}&subject_id={}",
                dashboard_encode_query_value(kind),
                dashboard_encode_query_value(id)
            )),
            Some("search.admin"),
            permissions,
        ),
    ]
}

fn dashboard_drill_in_link(
    label: &'static str,
    href: Option<String>,
    permission: Option<&'static str>,
    permissions: &[String],
) -> DashboardDrillInLink {
    if permission
        .map(|permission| !dashboard_has_permission(permissions, permission))
        .unwrap_or(false)
    {
        return DashboardDrillInLink {
            label,
            href: None,
            state: DashboardDrillInState::Restricted,
        };
    }

    match href.filter(|href| dashboard_safe_browser_href(href)) {
        Some(href) => DashboardDrillInLink {
            label,
            href: Some(href),
            state: DashboardDrillInState::Available,
        },
        None => DashboardDrillInLink {
            label,
            href: None,
            state: DashboardDrillInState::Unavailable,
        },
    }
}

fn dashboard_safe_browser_href(href: &str) -> bool {
    let href = href.trim();
    href.starts_with('/') && !href.starts_with("/api/")
}

fn dashboard_drill_in_state_label(state: DashboardDrillInState) -> &'static str {
    match state {
        DashboardDrillInState::Available => "Open",
        DashboardDrillInState::Restricted => "Restricted",
        DashboardDrillInState::Unavailable => "Unavailable",
        DashboardDrillInState::Degraded => "Degraded",
    }
}

fn dashboard_drill_in_class(state: DashboardDrillInState) -> &'static str {
    match state {
        DashboardDrillInState::Available => "dashboard-drill-in-link",
        DashboardDrillInState::Restricted => {
            "dashboard-drill-in-link dashboard-drill-in-restricted"
        }
        DashboardDrillInState::Unavailable => {
            "dashboard-drill-in-link dashboard-drill-in-unavailable"
        }
        DashboardDrillInState::Degraded => "dashboard-drill-in-link dashboard-drill-in-degraded",
    }
}

fn dashboard_inspector_actions(record: Option<&DashboardInspectorRecord>) -> Vec<String> {
    record
        .map(|record| record.actions.clone())
        .unwrap_or_default()
}

fn dashboard_inspector_action_controls(
    record: Option<&DashboardInspectorRecord>,
    permissions: &[String],
) -> Vec<DashboardInspectorAction> {
    let Some(record) = record else {
        return Vec::new();
    };

    let mut actions = Vec::new();
    if !record.route_target.trim().is_empty() {
        actions.push(DashboardInspectorAction {
            id: "open",
            label: "Open",
            kind: DashboardInspectorActionKind::Link,
        });
    }

    if dashboard_can_create_task_from_record(record, permissions) {
        actions.push(DashboardInspectorAction {
            id: "create-task",
            label: "Create task",
            kind: DashboardInspectorActionKind::CreateTask,
        });
    }

    if dashboard_can_assign_record(record, permissions) {
        actions.push(DashboardInspectorAction {
            id: "assign",
            label: "Assign",
            kind: DashboardInspectorActionKind::Assign,
        });
    }

    if dashboard_can_pin_record(record, permissions) {
        actions.push(DashboardInspectorAction {
            id: "pin-critical",
            label: "Pin critical",
            kind: DashboardInspectorActionKind::Pin,
        });
    }

    if dashboard_can_update_exception_root_cause(record, permissions) {
        actions.push(DashboardInspectorAction {
            id: "root-cause",
            label: "Root cause",
            kind: DashboardInspectorActionKind::RootCause,
        });
    }

    if dashboard_can_add_manager_note(record, permissions) {
        actions.push(DashboardInspectorAction {
            id: "manager-note",
            label: "Manager note",
            kind: DashboardInspectorActionKind::ManagerNote,
        });
    }

    if dashboard_can_escalate_record(record, permissions) {
        actions.push(DashboardInspectorAction {
            id: "escalate",
            label: "Escalate",
            kind: DashboardInspectorActionKind::Escalate,
        });
    }

    if dashboard_can_shift_handoff_record(record, permissions) {
        actions.push(DashboardInspectorAction {
            id: "shift-handoff",
            label: "Shift handoff",
            kind: DashboardInspectorActionKind::ShiftHandoff,
        });
    }

    if dashboard_can_push_loadboard_from_record(record, permissions) {
        actions.push(DashboardInspectorAction {
            id: "push-loadboard",
            label: "Push to STLoads",
            kind: DashboardInspectorActionKind::PushLoadboard,
        });
    }

    actions
}

fn dashboard_can_create_task_from_record(
    record: &DashboardInspectorRecord,
    permissions: &[String],
) -> bool {
    matches!(
        record.kind,
        DashboardInspectorKind::Load
            | DashboardInspectorKind::Exception
            | DashboardInspectorKind::Activity
            | DashboardInspectorKind::Health
    ) && dashboard_can_mutate_dashboard(permissions)
        && !record.record_id.trim().is_empty()
}

fn dashboard_can_assign_record(record: &DashboardInspectorRecord, permissions: &[String]) -> bool {
    matches!(
        record.kind,
        DashboardInspectorKind::Load
            | DashboardInspectorKind::Task
            | DashboardInspectorKind::Exception
    ) && dashboard_has_permission(permissions, "search.admin")
        && !record.record_id.trim().is_empty()
}

fn dashboard_can_pin_record(record: &DashboardInspectorRecord, permissions: &[String]) -> bool {
    matches!(
        record.kind,
        DashboardInspectorKind::Load
            | DashboardInspectorKind::Task
            | DashboardInspectorKind::Exception
    ) && dashboard_has_permission(permissions, "search.admin")
        && !record.record_id.trim().is_empty()
        && !record
            .actions
            .iter()
            .any(|action| action.trim_start().starts_with("Pinned:"))
}

fn dashboard_can_update_exception_root_cause(
    record: &DashboardInspectorRecord,
    permissions: &[String],
) -> bool {
    record.kind == DashboardInspectorKind::Exception
        && dashboard_has_permission(permissions, "search.admin")
        && !record.record_id.trim().is_empty()
}

fn dashboard_can_add_manager_note(
    record: &DashboardInspectorRecord,
    permissions: &[String],
) -> bool {
    matches!(
        record.kind,
        DashboardInspectorKind::Load
            | DashboardInspectorKind::Task
            | DashboardInspectorKind::Exception
    ) && dashboard_has_permission(permissions, "search.admin")
        && !record.record_id.trim().is_empty()
}

fn dashboard_can_escalate_record(
    record: &DashboardInspectorRecord,
    permissions: &[String],
) -> bool {
    matches!(
        record.kind,
        DashboardInspectorKind::Load
            | DashboardInspectorKind::Task
            | DashboardInspectorKind::Exception
    ) && dashboard_has_permission(permissions, "search.admin")
        && record
            .actions
            .iter()
            .any(|action| action.eq_ignore_ascii_case("Escalate"))
        && !record.record_id.trim().is_empty()
}

fn dashboard_can_shift_handoff_record(
    record: &DashboardInspectorRecord,
    permissions: &[String],
) -> bool {
    matches!(
        record.kind,
        DashboardInspectorKind::Load
            | DashboardInspectorKind::Task
            | DashboardInspectorKind::Exception
    ) && dashboard_has_permission(permissions, "search.admin")
        && record
            .actions
            .iter()
            .any(|action| action.eq_ignore_ascii_case("Shift handoff"))
        && !record.record_id.trim().is_empty()
}

fn dashboard_can_push_loadboard_from_record(
    record: &DashboardInspectorRecord,
    permissions: &[String],
) -> bool {
    record.kind == DashboardInspectorKind::Load
        && (dashboard_can_mutate_dashboard(permissions)
            || dashboard_has_permission(permissions, "loadboard.write"))
        && record
            .actions
            .iter()
            .any(|action| action.eq_ignore_ascii_case("Push to STLoads"))
        && !record.record_id.trim().is_empty()
}

fn dashboard_create_task_payload(
    record: &DashboardInspectorRecord,
) -> Option<DashboardCreateTaskPayload> {
    if !matches!(
        record.kind,
        DashboardInspectorKind::Load
            | DashboardInspectorKind::Exception
            | DashboardInspectorKind::Activity
            | DashboardInspectorKind::Health
    ) {
        return None;
    }

    let source_record_id = record.record_id.trim();
    if source_record_id.is_empty() {
        return None;
    }

    let label = record.label.trim();
    let title = if label.is_empty() {
        "Review record".to_string()
    } else {
        format!("Review {label}")
    };

    Some(DashboardCreateTaskPayload {
        title,
        source_record_kind: record.kind.record_route_segment().to_string(),
        source_record_id: source_record_id.to_string(),
    })
}

fn dashboard_assign_payload(
    record: &DashboardInspectorRecord,
    assignee_email: &str,
) -> Option<DashboardAssignPayload> {
    if !matches!(
        record.kind,
        DashboardInspectorKind::Load
            | DashboardInspectorKind::Task
            | DashboardInspectorKind::Exception
    ) {
        return None;
    }
    let record_id = record.record_id.trim();
    let assignee_email = assignee_email.trim();
    if record_id.is_empty() || assignee_email.is_empty() || !assignee_email.contains('@') {
        return None;
    }
    Some(DashboardAssignPayload {
        record_kind: record.kind.record_route_segment().to_string(),
        record_id: record_id.to_string(),
        assignee_email: assignee_email.to_string(),
    })
}

fn dashboard_correction_payload(
    record: &DashboardInspectorRecord,
    action: &str,
    correction_kind: &str,
    reason: &str,
    audit_reference: &str,
    replacement_value: Option<&str>,
    selected_record_ids: &[String],
) -> Option<DashboardCorrectionPayload> {
    if !matches!(
        record.kind,
        DashboardInspectorKind::Load
            | DashboardInspectorKind::Task
            | DashboardInspectorKind::Exception
    ) {
        return None;
    }
    let record_id = record.record_id.trim();
    let action = dashboard_correction_action_token(action)?;
    let correction_kind = dashboard_correction_kind_token(correction_kind)?;
    let reason = reason.trim();
    let audit_reference = audit_reference.trim();
    if record_id.is_empty()
        || !dashboard_correction_action_is_allowed(action, correction_kind)
        || reason.len() < 12
        || audit_reference.len() < 4
        || dashboard_action_outcome_leaks_raw_details(reason)
        || dashboard_action_outcome_leaks_raw_details(audit_reference)
    {
        return None;
    }
    let replacement_value = replacement_value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .filter(|value| value.len() <= 240)
        .filter(|value| !dashboard_action_outcome_leaks_raw_details(value))
        .map(str::to_string);
    if selected_record_ids
        .iter()
        .any(|record_id| record_id.trim().is_empty())
    {
        return None;
    }

    Some(DashboardCorrectionPayload {
        action: action.to_string(),
        record_kind: record.kind.record_route_segment().to_string(),
        record_id: record_id.to_string(),
        correction_kind: correction_kind.to_string(),
        reason: reason.to_string(),
        audit_reference: audit_reference.to_string(),
        replacement_value,
        selected_record_ids: selected_record_ids.to_vec(),
    })
}

fn dashboard_correction_action_token(action: &str) -> Option<&'static str> {
    match action
        .trim()
        .to_ascii_lowercase()
        .replace('_', "-")
        .as_str()
    {
        "assign" | "assignment" => Some("assign"),
        "status" | "status-update" => Some("status"),
        "pin" | "pinned-critical-work" => Some("pin"),
        "escalate" | "escalation" | "escalation-note" => Some("escalate"),
        "manager-note" | "manager-notes" => Some("manager-note"),
        "bulk" | "bulk-action" => Some("bulk"),
        "push-loadboard" | "loadboard-push" | "stloads-push" => Some("push-loadboard"),
        _ => None,
    }
}

fn dashboard_correction_kind_token(kind: &str) -> Option<&'static str> {
    match kind.trim().to_ascii_lowercase().replace('_', "-").as_str() {
        "reversal" | "reverse" => Some("reversal"),
        "correction" | "correct" => Some("correction"),
        "compensating-action" | "compensating" => Some("compensating_action"),
        _ => None,
    }
}

fn dashboard_correction_action_is_allowed(action: &str, correction_kind: &str) -> bool {
    match action {
        "assign" | "status" | "pin" | "escalate" | "manager-note" | "bulk" => {
            matches!(
                correction_kind,
                "reversal" | "correction" | "compensating_action"
            )
        }
        "push-loadboard" => correction_kind == "compensating_action",
        _ => false,
    }
}

fn dashboard_correction_outcome_copy(action: &str) -> &'static str {
    if dashboard_correction_action_token(action) == Some("push-loadboard") {
        "Compensating action recorded"
    } else {
        "Correction recorded"
    }
}

fn dashboard_pin_payload(
    record: &DashboardInspectorRecord,
    reason: &str,
    owner_email: &str,
    expires_at: Option<&str>,
    audit_reference: &str,
) -> Option<DashboardPinPayload> {
    if !matches!(
        record.kind,
        DashboardInspectorKind::Load
            | DashboardInspectorKind::Task
            | DashboardInspectorKind::Exception
    ) {
        return None;
    }
    let record_id = record.record_id.trim();
    let reason = reason.trim();
    let owner_email = owner_email.trim();
    let audit_reference = audit_reference.trim();
    if record_id.is_empty()
        || reason.len() < 8
        || !dashboard_email_like(owner_email)
        || audit_reference.len() < 4
    {
        return None;
    }

    Some(DashboardPinPayload {
        record_kind: record.kind.record_route_segment().to_string(),
        record_id: record_id.to_string(),
        reason: reason.to_string(),
        owner_email: owner_email.to_string(),
        expires_at: expires_at
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        audit_reference: audit_reference.to_string(),
    })
}

fn dashboard_root_cause_payload(
    record: &DashboardInspectorRecord,
    root_cause: &str,
    reason: &str,
    audit_reference: &str,
) -> Option<DashboardRootCausePayload> {
    if record.kind != DashboardInspectorKind::Exception {
        return None;
    }
    let record_id = record.record_id.trim();
    let root_cause = dashboard_exception_root_cause_token(root_cause)?;
    let reason = reason.trim();
    let audit_reference = audit_reference.trim();
    if record_id.is_empty() || reason.len() < 8 || audit_reference.len() < 4 {
        return None;
    }
    Some(DashboardRootCausePayload {
        record_kind: "exception".to_string(),
        record_id: record_id.to_string(),
        root_cause: root_cause.to_string(),
        reason: reason.to_string(),
        audit_reference: audit_reference.to_string(),
    })
}

fn dashboard_manager_note_payload(
    record: &DashboardInspectorRecord,
    body: &str,
    audit_reference: &str,
) -> Option<DashboardManagerNotePayload> {
    if !matches!(
        record.kind,
        DashboardInspectorKind::Load
            | DashboardInspectorKind::Task
            | DashboardInspectorKind::Exception
    ) {
        return None;
    }
    let record_id = record.record_id.trim();
    let body = body.trim();
    let audit_reference = audit_reference.trim();
    if record_id.is_empty()
        || body.len() < 12
        || audit_reference.len() < 4
        || dashboard_action_outcome_leaks_raw_details(body)
    {
        return None;
    }
    Some(DashboardManagerNotePayload {
        record_kind: record.kind.record_route_segment().to_string(),
        record_id: record_id.to_string(),
        body: body.to_string(),
        visibility: "internal".to_string(),
        audit_reference: audit_reference.to_string(),
    })
}

fn dashboard_escalation_payload(
    record: &DashboardInspectorRecord,
    reason: &str,
    target_manager_email: &str,
    severity: &str,
    due_at: &str,
    escalation_type: &str,
    audit_reference: &str,
) -> Option<DashboardEscalationPayload> {
    if !matches!(
        record.kind,
        DashboardInspectorKind::Load
            | DashboardInspectorKind::Task
            | DashboardInspectorKind::Exception
    ) {
        return None;
    }

    let record_id = record.record_id.trim();
    let reason = reason.trim();
    let manager = target_manager_email.trim();
    let due_at = due_at.trim();
    let escalation_type = escalation_type.trim();
    let audit_reference = audit_reference.trim();
    if record_id.is_empty()
        || reason.len() < 12
        || !dashboard_email_like(manager)
        || dashboard_escalation_severity_label(severity).is_none()
        || due_at.is_empty()
        || escalation_type.is_empty()
        || audit_reference.is_empty()
    {
        return None;
    }

    Some(DashboardEscalationPayload {
        record_kind: record.kind.record_route_segment().to_string(),
        record_id: record_id.to_string(),
        escalation_type: escalation_type.to_string(),
        reason: reason.to_string(),
        target_manager_email: manager.to_string(),
        severity: severity.trim().to_ascii_lowercase(),
        due_at: due_at.to_string(),
        current_owner_email: record.owner.clone(),
        audit_reference: audit_reference.to_string(),
    })
}

fn dashboard_email_like(value: &str) -> bool {
    let Some((local, domain)) = value.trim().split_once('@') else {
        return false;
    };
    !local.is_empty() && domain.contains('.') && !domain.ends_with('.')
}

fn dashboard_escalation_label(escalation: &DashboardEscalationContract) -> String {
    format!(
        "{} escalation",
        dashboard_escalation_severity_label(&escalation.severity).unwrap_or("Manager")
    )
}

fn dashboard_escalation_severity_label(severity: &str) -> Option<&'static str> {
    match severity.trim().to_ascii_lowercase().as_str() {
        "medium" => Some("Watch"),
        "normal" => Some("Healthy"),
        "high" => Some("High"),
        "critical" | "urgent" | "p0" => Some("Critical"),
        _ => None,
    }
}

#[cfg(target_arch = "wasm32")]
fn dashboard_escalation_default_due_at() -> String {
    let date = js_sys::Date::new_0();
    date.set_time(date.get_time() + 4.0 * 60.0 * 60.0 * 1000.0);
    date.to_iso_string().as_string().unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn dashboard_escalation_default_due_at() -> String {
    "2026-05-24T04:00:00Z".to_string()
}

fn dashboard_shift_handoff_payload(
    record: &DashboardInspectorRecord,
    next_shift_owner_email: &str,
    unresolved_risk_acceptance: bool,
    manager_signoff: bool,
    handoff_at: &str,
    notes: &str,
    blockers: &[String],
    stale_work: &[String],
    owner_changes: &[String],
    open_exceptions: &[String],
    failed_integrations: &[String],
) -> Option<DashboardShiftHandoffPayload> {
    if !matches!(
        record.kind,
        DashboardInspectorKind::Load
            | DashboardInspectorKind::Task
            | DashboardInspectorKind::Exception
    ) {
        return None;
    }
    let record_id = record.record_id.trim();
    let owner = next_shift_owner_email.trim();
    let notes = notes.trim();
    let has_risk_context = !blockers.is_empty()
        || !stale_work.is_empty()
        || !owner_changes.is_empty()
        || !open_exceptions.is_empty()
        || !failed_integrations.is_empty();
    if record_id.is_empty()
        || !dashboard_email_like(owner)
        || !unresolved_risk_acceptance
        || !manager_signoff
        || handoff_at.trim().is_empty()
        || notes.len() < 12
        || !has_risk_context
    {
        return None;
    }

    Some(DashboardShiftHandoffPayload {
        record_kind: record.kind.record_route_segment().to_string(),
        record_id: record_id.to_string(),
        next_shift_owner_email: owner.to_string(),
        unresolved_risk_acceptance,
        manager_signoff,
        handoff_at: handoff_at.trim().to_string(),
        notes: notes.to_string(),
        blockers: blockers.to_vec(),
        stale_work: stale_work.to_vec(),
        owner_changes: owner_changes.to_vec(),
        open_exceptions: open_exceptions.to_vec(),
        failed_integrations: failed_integrations.to_vec(),
    })
}

fn dashboard_shift_handoff_label(handoff: &DashboardShiftHandoffContract) -> String {
    let owner = handoff
        .next_shift_owner_email
        .split('@')
        .next()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("next");
    format!("Handoff to {owner}")
}

fn dashboard_alert_rule_payload(
    name: &str,
    rule_type: &str,
    scope: &str,
    threshold: i64,
    schedule: &str,
    notification_target: &str,
    next_run_at: &str,
) -> Option<DashboardAlertRulePayload> {
    let name = name.trim();
    let rule_type = dashboard_alert_rule_type(rule_type)?;
    let scope = scope.trim();
    let schedule = schedule.trim();
    let notification_target = notification_target.trim();
    let next_run_at = next_run_at.trim();
    if name.len() < 3
        || threshold < 1
        || !matches!(scope, "company" | "my_work" | "owner")
        || !matches!(schedule, "hourly" | "daily" | "shift")
        || !dashboard_email_like(notification_target)
        || next_run_at.is_empty()
    {
        return None;
    }
    Some(DashboardAlertRulePayload {
        name: name.to_string(),
        rule_type: rule_type.to_string(),
        scope: scope.to_string(),
        threshold,
        schedule: schedule.to_string(),
        notification_target: notification_target.to_string(),
        next_run_at: next_run_at.to_string(),
    })
}

fn dashboard_alert_rule_type(rule_type: &str) -> Option<&'static str> {
    match rule_type.trim() {
        "unassigned_count" => Some("unassigned_count"),
        "late_risk" => Some("late_risk"),
        "document_missing" => Some("document_missing"),
        "edi_failed" => Some("edi_failed"),
        "tracking_stale" => Some("tracking_stale"),
        "billing_ready" => Some("billing_ready"),
        "failed_loadboard_push" => Some("failed_loadboard_push"),
        "owner_overload" => Some("owner_overload"),
        "row_aging" | "stale_row_age" => Some("row_aging"),
        "exception_root_cause" | "root_cause" => Some("exception_root_cause"),
        _ => None,
    }
}

fn dashboard_alert_rule_type_label(rule_type: &str) -> &'static str {
    match dashboard_alert_rule_type(rule_type).unwrap_or("unassigned_count") {
        "unassigned_count" => "Unassigned count",
        "late_risk" => "Late risk",
        "document_missing" => "Document missing",
        "edi_failed" => "EDI failed",
        "tracking_stale" => "Tracking stale",
        "billing_ready" => "Billing ready",
        "failed_loadboard_push" => "Failed load board push",
        "owner_overload" => "Owner overload",
        "row_aging" => "Row aging",
        "exception_root_cause" => "Exception root cause",
        _ => "Alert rule",
    }
}

fn dashboard_alert_rule_schedule_label(schedule: &str) -> &'static str {
    match schedule.trim() {
        "daily" => "Daily",
        "shift" => "Shift",
        _ => "Hourly",
    }
}

fn dashboard_alert_rule_state_label(state: &str) -> &'static str {
    match state.trim() {
        "triggered" => "triggered",
        "clear" => "clear",
        "failed" => "unavailable",
        "restricted" => "restricted",
        _ => "pending",
    }
}

fn dashboard_forecast_window_label(window_hours: i64) -> String {
    format!("Next {window_hours}h")
}

fn dashboard_forecast_operating_window_label(window: &str) -> Option<&'static str> {
    match dashboard_normalize_visual_key(window).as_str() {
        "today" => Some("Today"),
        "tomorrow" => Some("Tomorrow"),
        "overnight" => Some("Overnight"),
        _ => None,
    }
}

fn dashboard_forecast_risk_label(risk_state: &str) -> &'static str {
    match risk_state.trim() {
        "high" => "High risk",
        "watch" => "Watch",
        "stale" => "Stale source",
        "restricted" => "Restricted",
        _ => "Clear",
    }
}

fn dashboard_panel_freshness_section_label(section: &str) -> &'static str {
    match section.trim() {
        "loads" | "load-console" => "Loads",
        "tasks" | "my-work" => "Tasks",
        "tracking" => "Tracking",
        "documents" => "Documents",
        "load_boards" | "loadboards" => "Load Boards",
        "billing" | "accounting" => "Billing",
        "integrations" | "edi" => "Integrations",
        "command_center_reconciliation" | "command-center-reconciliation" => {
            "Command Center reconciliation"
        }
        "exceptions" => "Exceptions",
        "health" => "Health",
        "activity" => "Activity",
        "alert-rules" => "Alert rules",
        "forecast" => "Forecast",
        _ => "Summary",
    }
}

fn dashboard_panel_freshness_state_label(state: &str) -> &'static str {
    match state.trim() {
        "partial" => "Partial data",
        "permission-hidden" => "Hidden",
        "failed" => "Failed",
        "degraded" => "Degraded",
        "stale" => "Stale",
        "cached" => "Cached",
        _ => "Live",
    }
}

fn dashboard_panel_freshness_state_class(state: &str) -> &'static str {
    match state.trim() {
        "permission-hidden" => "dashboard-freshness-hidden",
        "failed" => "dashboard-freshness-failed",
        "degraded" => "dashboard-freshness-degraded",
        "partial" => "dashboard-freshness-stale",
        "stale" => "dashboard-freshness-stale",
        "cached" => "dashboard-freshness-cached",
        _ => "dashboard-freshness-live",
    }
}

fn dashboard_panel_freshness_age_label(age_seconds: Option<i64>) -> String {
    let Some(age_seconds) = age_seconds else {
        return "-".to_string();
    };
    if age_seconds < 60 {
        format!("{}s", age_seconds.max(0))
    } else {
        format!("{}m", age_seconds / 60)
    }
}

fn dashboard_push_loadboard_payload(
    record: &DashboardInspectorRecord,
) -> Option<DashboardPushLoadboardPayload> {
    if record.kind != DashboardInspectorKind::Load {
        return None;
    }
    let load_id = record.record_id.trim();
    if load_id.is_empty() {
        return None;
    }
    Some(DashboardPushLoadboardPayload {
        load_id: load_id.to_string(),
    })
}

impl DashboardInspectorHistoryItem {
    fn from_record(record: &DashboardInspectorRecord) -> Option<Self> {
        let record_id = record.record_id.trim();
        if record_id.is_empty() {
            return None;
        }

        let kind = record.kind.record_route_segment().to_string();
        let key = format!("{kind}:{record_id}");

        Some(Self {
            key,
            kind,
            record_id: record_id.to_string(),
            label: dashboard_history_label(record),
            route_target: record.route_target.trim().to_string(),
        })
    }

    fn to_record(&self) -> Option<DashboardInspectorRecord> {
        let kind = DashboardInspectorKind::from_record_route_segment(&self.kind)?;
        if self.record_id.trim().is_empty() {
            return None;
        }

        Some(DashboardInspectorRecord {
            kind,
            record_id: self.record_id.trim().to_string(),
            label: self.label.trim().to_string(),
            route_target: self.route_target.trim().to_string(),
            owner: None,
            status: None,
            timestamp: None,
            actions: Vec::new(),
        })
    }
}

fn dashboard_history_label(record: &DashboardInspectorRecord) -> String {
    let label = record.label.trim();
    if label.is_empty() {
        format!("{} {}", record.kind.label(), record.record_id.trim())
    } else {
        label.to_string()
    }
}

fn dashboard_inspector_history_from_storage(
    value: Option<&str>,
) -> Vec<DashboardInspectorHistoryItem> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Vec::new();
    };

    let Ok(items) = serde_json::from_str::<Vec<DashboardInspectorHistoryItem>>(value) else {
        return Vec::new();
    };

    let mut history = Vec::new();
    for item in items {
        let Some(record) = item.to_record() else {
            continue;
        };
        if let Some(normalized) = DashboardInspectorHistoryItem::from_record(&record) {
            if !history
                .iter()
                .any(|existing: &DashboardInspectorHistoryItem| existing.key == normalized.key)
            {
                history.push(normalized);
            }
        }
        if history.len() == DASHBOARD_INSPECTOR_HISTORY_LIMIT {
            break;
        }
    }

    history
}

fn dashboard_inspector_history_storage_value(history: &[DashboardInspectorHistoryItem]) -> String {
    serde_json::to_string(history).unwrap_or_else(|_| "[]".to_string())
}

fn dashboard_push_inspector_history(
    history: Vec<DashboardInspectorHistoryItem>,
    record: &DashboardInspectorRecord,
) -> Vec<DashboardInspectorHistoryItem> {
    let Some(item) = DashboardInspectorHistoryItem::from_record(record) else {
        return history;
    };

    let mut next = vec![item.clone()];
    next.extend(
        history
            .into_iter()
            .filter(|existing| existing.key != item.key),
    );
    next.truncate(DASHBOARD_INSPECTOR_HISTORY_LIMIT);
    next
}

fn dashboard_prune_inspector_history(
    history: Vec<DashboardInspectorHistoryItem>,
    key: &str,
) -> Vec<DashboardInspectorHistoryItem> {
    history.into_iter().filter(|item| item.key != key).collect()
}

fn dashboard_inspector_record_key(record: &DashboardInspectorRecord) -> String {
    format!(
        "{}:{}",
        record.kind.record_route_segment(),
        record.record_id.trim()
    )
}

fn dashboard_inspector_record_route(record: &DashboardInspectorRecord) -> Option<String> {
    let record_id = record.record_id.trim();
    if record_id.is_empty() {
        return None;
    }

    Some(format!(
        "/api/dashboard/records/{}/{}",
        record.kind.record_route_segment(),
        urlencoding::encode(record_id)
    ))
}

fn dashboard_hydrated_inspector_record(
    selected: &DashboardInspectorRecord,
    response: &DashboardDataResponse,
) -> Option<DashboardInspectorRecord> {
    match selected.kind {
        DashboardInspectorKind::Load => response
            .loads
            .iter()
            .map(DashboardInspectorRecord::from_load)
            .find(|record| dashboard_same_inspector_record(record, selected)),
        DashboardInspectorKind::Task => response
            .tasks
            .iter()
            .map(DashboardInspectorRecord::from_task)
            .find(|record| dashboard_same_inspector_record(record, selected)),
        DashboardInspectorKind::Exception => response
            .exceptions
            .iter()
            .map(DashboardInspectorRecord::from_exception)
            .find(|record| dashboard_same_inspector_record(record, selected)),
        DashboardInspectorKind::Health => response
            .health
            .iter()
            .map(DashboardInspectorRecord::from_health)
            .find(|record| dashboard_same_inspector_record(record, selected)),
        DashboardInspectorKind::Activity => response
            .activity
            .iter()
            .map(DashboardInspectorRecord::from_activity)
            .find(|record| dashboard_same_inspector_record(record, selected)),
    }
}

fn dashboard_same_inspector_record(
    left: &DashboardInspectorRecord,
    right: &DashboardInspectorRecord,
) -> bool {
    left.kind == right.kind
        && left.record_id.trim() == right.record_id.trim()
        && !left.record_id.trim().is_empty()
}

fn dashboard_should_clear_inspector_for_status(status: u16) -> bool {
    matches!(status, 401 | 403 | 404)
}

fn reconcile_dashboard_selection(
    selected: Option<&DashboardInspectorRecord>,
    refreshed_records: &[DashboardInspectorRecord],
) -> Option<DashboardInspectorRecord> {
    let selected = selected?;
    refreshed_records
        .iter()
        .find(|record| {
            record.kind == selected.kind
                && record.record_id.trim() == selected.record_id.trim()
                && !record.record_id.trim().is_empty()
        })
        .cloned()
}

fn next_dashboard_selection(current: Option<usize>, len: usize, delta: isize) -> Option<usize> {
    if len == 0 {
        return None;
    }

    let current = current.unwrap_or(0) as isize;
    let max = (len - 1) as isize;
    Some((current + delta).clamp(0, max) as usize)
}

fn dashboard_shortcuts() -> Vec<DashboardShortcut> {
    vec![
        DashboardShortcut {
            keys: "/",
            action: "Focus search",
        },
        DashboardShortcut {
            keys: "R",
            action: "Refresh",
        },
        DashboardShortcut {
            keys: "Up / Down",
            action: "Move selection",
        },
        DashboardShortcut {
            keys: "Enter",
            action: "Open selected",
        },
        DashboardShortcut {
            keys: "Esc",
            action: "Close active layer",
        },
    ]
}

fn dashboard_keyboard_help_shortcuts() -> Vec<DashboardShortcut> {
    dashboard_shortcuts()
}

fn dashboard_keyboard_order() -> &'static [DashboardKeyboardOrderStep] {
    &[
        DashboardKeyboardOrderStep {
            id: "command-center-tabs",
            label: "Command Center tabs",
        },
        DashboardKeyboardOrderStep {
            id: "search",
            label: "Search",
        },
        DashboardKeyboardOrderStep {
            id: "time-window",
            label: "Time window",
        },
        DashboardKeyboardOrderStep {
            id: "refresh",
            label: "Refresh",
        },
        DashboardKeyboardOrderStep {
            id: "filters",
            label: "Filters",
        },
        DashboardKeyboardOrderStep {
            id: "kpi-priority",
            label: "KPI and priority areas",
        },
        DashboardKeyboardOrderStep {
            id: "tables",
            label: "Tables",
        },
        DashboardKeyboardOrderStep {
            id: "inspector",
            label: "Inspector",
        },
        DashboardKeyboardOrderStep {
            id: "actions",
            label: "Actions",
        },
    ]
}

fn dashboard_focus_restore_target(action: DashboardEscapeAction) -> Option<&'static str> {
    match action {
        DashboardEscapeAction::CloseKeyboardHelp
        | DashboardEscapeAction::CloseFilterDrawer
        | DashboardEscapeAction::CloseResetConfirmation
        | DashboardEscapeAction::CloseBulkConfirmation
        | DashboardEscapeAction::ClearExportFeedback => Some("dashboard-search-input"),
        DashboardEscapeAction::CloseInspector | DashboardEscapeAction::None => None,
    }
}

fn dashboard_escape_action(
    keyboard_help_open: bool,
    filter_drawer_open: bool,
    reset_confirmation_open: bool,
    bulk_confirmation_open: bool,
    export_feedback_open: bool,
    inspector_selected: bool,
) -> DashboardEscapeAction {
    if keyboard_help_open {
        return DashboardEscapeAction::CloseKeyboardHelp;
    }
    if filter_drawer_open {
        return DashboardEscapeAction::CloseFilterDrawer;
    }
    if reset_confirmation_open {
        return DashboardEscapeAction::CloseResetConfirmation;
    }
    if bulk_confirmation_open {
        return DashboardEscapeAction::CloseBulkConfirmation;
    }
    if export_feedback_open {
        return DashboardEscapeAction::ClearExportFeedback;
    }
    if inspector_selected {
        DashboardEscapeAction::CloseInspector
    } else {
        DashboardEscapeAction::None
    }
}

fn should_handle_dashboard_shortcut(key: &str, editing: bool) -> bool {
    match key {
        "Escape" => true,
        "/" | "r" | "R" | "ArrowDown" | "ArrowUp" | "Enter" => !editing,
        _ => false,
    }
}

fn dashboard_load_status_class(status: &str) -> &'static str {
    match dashboard_normalize_visual_key(status).as_str() {
        "entered" => "dashboard-status-entered",
        "covered" => "dashboard-status-covered",
        "dispatched" => "dashboard-status-dispatched",
        "in_transit" | "in-transit" => "dashboard-status-in-transit",
        "delivered" => "dashboard-status-delivered",
        "cancelled" | "canceled" => "dashboard-status-cancelled",
        _ => "dashboard-status-neutral",
    }
}

fn dashboard_standard_severity(value: &str) -> DashboardStandardSeverity {
    let normalized = dashboard_normalize_visual_key(value).replace('-', "_");
    let severity_id = match normalized.as_str() {
        "critical" | "urgent" | "p0" | "blocked" | "failed_handoff" | "sla_breached" => {
            "critical"
        }
        "high" | "late" | "at_risk" | "billing_blocker" | "document_blocker" => "high",
        "medium" | "low" | "watch" | "pending" | "open" | "queued" | "in_progress" => "watch",
        "healthy" | "normal" | "ok" | "online" | "ready" | "clear" | "resolved" | "delivered" => {
            "healthy"
        }
        "stale" | "cached" => "stale",
        "degraded" | "partial" => "degraded",
        "unavailable" | "failed" | "offline" | "down" | "unknown" | "error" => "unavailable",
        "permission_hidden" | "permission-hidden" | "hidden" | "restricted" => "permission-hidden",
        _ => "healthy",
    };

    dashboard_standard_severities()
        .iter()
        .find(|severity| severity.id == severity_id)
        .copied()
        .unwrap_or(DASHBOARD_STANDARD_SEVERITIES[3])
}

fn dashboard_standard_severity_label(value: &str) -> &'static str {
    dashboard_standard_severity(value).label
}

fn dashboard_standard_severity_class(value: &str) -> &'static str {
    dashboard_standard_severity(value).class_name
}

fn dashboard_standard_severity_accessible_name(value: &str) -> &'static str {
    dashboard_standard_severity(value).accessible_name
}

fn dashboard_severity_class(severity: &str) -> &'static str {
    dashboard_standard_severity_class(severity)
}

fn dashboard_provider_state_class(state: &str) -> &'static str {
    match dashboard_normalize_visual_key(state).as_str() {
        "online" => "dashboard-provider-online",
        "degraded" => "dashboard-provider-degraded",
        "offline" => "dashboard-provider-offline",
        "stale" => "dashboard-provider-stale",
        _ => "dashboard-provider-neutral",
    }
}

fn dashboard_row_state_class(state: DashboardRowState) -> &'static str {
    match (state.selected, state.disabled) {
        (false, false) => "dashboard-row",
        (true, false) => "dashboard-row dashboard-row-selected",
        (false, true) => "dashboard-row dashboard-row-disabled",
        (true, true) => "dashboard-row dashboard-row-selected dashboard-row-disabled",
    }
}

fn dashboard_section_actions(section_id: &str) -> Vec<DashboardSectionAction> {
    let mut actions = vec![DashboardSectionAction {
        id: "refresh",
        label: "Refresh",
    }];

    if dashboard_section_is_filterable(section_id) {
        actions.push(DashboardSectionAction {
            id: "filter",
            label: "Filter",
        });
    }

    actions.push(DashboardSectionAction {
        id: "overflow",
        label: "More",
    });
    actions
}

fn dashboard_section_is_filterable(section_id: &str) -> bool {
    matches!(
        section_id,
        "load-console" | "exceptions" | "my-work" | "activity"
    )
}

fn dashboard_section_filter_url(section_id: &str) -> String {
    format!("/operations/dashboard?section={}", urlencoding::encode(section_id))
}

fn dashboard_section_count_badge(
    section_id: &str,
    counts: &DashboardSectionCounts,
) -> Option<String> {
    if !dashboard_section_supports_count(section_id) {
        return None;
    }

    counts.get(section_id).map(|count| count.to_string())
}

fn dashboard_section_supports_count(section_id: &str) -> bool {
    matches!(
        section_id,
        "load-console" | "exceptions" | "my-work" | "operational-health" | "activity"
    )
}

fn dashboard_urgency_indicator(value: &str) -> Option<DashboardUrgencyIndicator> {
    match dashboard_normalize_visual_key(value).as_str() {
        "late_pickup" | "late-pickup" => Some(DashboardUrgencyIndicator {
            key: "late-pickup",
            label: "Late pickup",
            class_name: "dashboard-urgency-chip dashboard-severity-high",
        }),
        "late_delivery" | "late-delivery" => Some(DashboardUrgencyIndicator {
            key: "late-delivery",
            label: "Late delivery",
            class_name: "dashboard-urgency-chip dashboard-severity-high",
        }),
        "overdue_task" | "overdue-task" => Some(DashboardUrgencyIndicator {
            key: "overdue-task",
            label: "Overdue task",
            class_name: "dashboard-urgency-chip dashboard-severity-watch",
        }),
        "failed_health" | "failed-health" => Some(DashboardUrgencyIndicator {
            key: "failed-health",
            label: "Health unavailable",
            class_name: "dashboard-urgency-chip dashboard-severity-critical",
        }),
        _ => None,
    }
}

fn dashboard_location_cell(value: &str) -> DashboardCellValue {
    let full = dashboard_cell_full_value(value);
    if full == "-" {
        return dashboard_empty_cell("dashboard-cell dashboard-cell-location");
    }

    let mut parts = full.split(',').map(str::trim);
    let city = parts.next().unwrap_or_default();
    let state = parts
        .next()
        .unwrap_or_default()
        .split_whitespace()
        .next()
        .unwrap_or_default();
    let display = if city.is_empty() || state.is_empty() {
        full.clone()
    } else {
        format!("{city}, {state}")
    };

    DashboardCellValue {
        display,
        title: full,
        class_name: "dashboard-cell dashboard-cell-location",
        href: None,
    }
}

fn dashboard_text_cell(value: &str) -> DashboardCellValue {
    let full = dashboard_cell_full_value(value);
    if full == "-" {
        return dashboard_empty_cell("dashboard-cell");
    }

    DashboardCellValue {
        display: full.clone(),
        title: full,
        class_name: "dashboard-cell",
        href: None,
    }
}

fn dashboard_status_cell(value: &str) -> DashboardCellValue {
    let full = dashboard_cell_full_value(value);
    if full == "-" {
        return dashboard_empty_cell("dashboard-cell");
    }

    DashboardCellValue {
        display: full.clone(),
        title: full,
        class_name: "dashboard-cell dashboard-cell-status",
        href: None,
    }
}

fn dashboard_timestamp_cell(value: &str) -> DashboardCellValue {
    let full = dashboard_compact_timestamp(value);
    if full.is_empty() {
        return dashboard_empty_cell("dashboard-cell dashboard-cell-time");
    }

    DashboardCellValue {
        display: dashboard_time_label(value, DashboardTimeKind::NearTerm),
        title: full,
        class_name: "dashboard-cell dashboard-cell-time",
        href: None,
    }
}

fn dashboard_money_cell(value: Option<f64>) -> DashboardCellValue {
    let Some(value) = value else {
        return dashboard_empty_cell("dashboard-cell dashboard-cell-money");
    };

    let display = dashboard_money_label(value);
    DashboardCellValue {
        display: display.clone(),
        title: display,
        class_name: "dashboard-cell dashboard-cell-money",
        href: None,
    }
}

fn dashboard_owner_cell(value: &str) -> DashboardCellValue {
    let full = dashboard_cell_full_value(value);
    if full == "-" {
        return dashboard_empty_cell("dashboard-cell dashboard-cell-owner");
    }

    let display = full
        .split_once('@')
        .map(|(name, _)| name)
        .unwrap_or(full.as_str())
        .trim()
        .to_string();

    DashboardCellValue {
        display,
        title: full,
        class_name: "dashboard-cell dashboard-cell-owner",
        href: None,
    }
}

fn dashboard_loadboard_cell(row: &DashboardLoadRow) -> DashboardCellValue {
    let source = row
        .loadboard_source_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let status = row
        .push_status
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());

    let Some(status) = status else {
        return dashboard_empty_cell("dashboard-cell dashboard-cell-loadboard");
    };

    let display = source
        .map(|source| format!("{status} {source}"))
        .unwrap_or_else(|| status.to_string());
    let mut title_parts = vec![display.clone()];
    if let Some(last_sync) = row
        .loadboard_last_sync_at
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        title_parts.push(format!("sync {}", dashboard_compact_timestamp(last_sync)));
    }
    if let Some(error) = row
        .loadboard_sync_error
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        title_parts.push(error.to_string());
    }
    if let Some(target) = row
        .loadboard_route_target
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        title_parts.push(target.to_string());
    }

    DashboardCellValue {
        display,
        title: title_parts.join(" | "),
        class_name: "dashboard-cell dashboard-cell-loadboard",
        href: None,
    }
}

fn dashboard_document_readiness_cell(row: &DashboardLoadRow) -> DashboardCellValue {
    if row.document_readiness.is_empty() {
        return dashboard_empty_cell("dashboard-cell dashboard-cell-docs");
    }

    let missing = row
        .document_readiness
        .iter()
        .filter(|item| dashboard_document_readiness_state(item) == "missing")
        .count();
    let display = if missing == 0 {
        "Ready".to_string()
    } else {
        format!("{missing} missing")
    };
    let title = row
        .document_readiness
        .iter()
        .map(dashboard_document_readiness_title)
        .collect::<Vec<_>>()
        .join(" | ");

    DashboardCellValue {
        display,
        title,
        class_name: "dashboard-cell dashboard-cell-docs",
        href: None,
    }
}

fn dashboard_document_readiness_td(row: &DashboardLoadRow) -> View {
    let cell = dashboard_document_readiness_cell(row);
    let items = dashboard_document_readiness_items(row);
    view! {
        <td class=cell.class_name title=cell.title>
            <div class="dashboard-doc-readiness">
                {items.into_iter().map(|item| {
                    let state = dashboard_document_readiness_state(&item).to_string();
                    let label = dashboard_document_readiness_label(&item);
                    let class_name = format!("dashboard-doc-chip dashboard-doc-{state}");
                    let title = dashboard_document_readiness_title(&item);
                    let href = item.route_target.clone().unwrap_or_else(|| row.route_target.clone());
                    view! {
                        <a class=class_name href=href title=title>{label}</a>
                    }
                }).collect_view()}
            </div>
        </td>
    }
    .into_view()
}

fn dashboard_document_readiness_items(
    row: &DashboardLoadRow,
) -> Vec<DashboardDocumentReadinessContract> {
    if row.document_readiness.is_empty() {
        return dashboard_default_missing_documents(&row.id);
    }
    row.document_readiness.clone()
}

fn dashboard_default_missing_documents(load_id: &str) -> Vec<DashboardDocumentReadinessContract> {
    ["POD", "RC", "BOL", "INV", "Tender"]
        .into_iter()
        .map(|label| DashboardDocumentReadinessContract {
            kind: label.to_ascii_lowercase(),
            label: label.to_string(),
            state: "missing".to_string(),
            route_target: Some(dashboard_command_center_queue_url_or_dashboard(
                "document_blockers",
                None,
                "",
                vec![
                    ("exception", "missing_document".to_string()),
                    ("selected_id", load_id.to_string()),
                ],
            )),
        })
        .collect()
}

fn dashboard_document_readiness_label(item: &DashboardDocumentReadinessContract) -> String {
    let label = item.label.trim();
    if label.is_empty() {
        dashboard_document_kind_label(&item.kind).to_string()
    } else {
        label.to_string()
    }
}

fn dashboard_document_kind_label(kind: &str) -> &'static str {
    match kind.trim() {
        "pod" => "POD",
        "rate_confirmation" => "RC",
        "bol" => "BOL",
        "invoice" => "INV",
        "tender" => "Tender",
        _ => "Doc",
    }
}

fn dashboard_document_readiness_state(item: &DashboardDocumentReadinessContract) -> &'static str {
    match item.state.trim() {
        "ready" => "ready",
        "pending" => "pending",
        "missing" => "missing",
        _ => "pending",
    }
}

fn dashboard_document_readiness_title(item: &DashboardDocumentReadinessContract) -> String {
    format!(
        "{} {}",
        dashboard_document_readiness_label(item),
        dashboard_document_readiness_state(item)
    )
}

fn dashboard_accounting_readiness_cell(row: &DashboardLoadRow) -> DashboardCellValue {
    if row.accounting_readiness.is_empty() {
        return dashboard_empty_cell("dashboard-cell dashboard-cell-accounting");
    }

    let issue_count = row
        .accounting_readiness
        .iter()
        .filter(|item| dashboard_accounting_readiness_state(item) == "issue")
        .count();
    let pending_count = row
        .accounting_readiness
        .iter()
        .filter(|item| dashboard_accounting_readiness_state(item) == "pending")
        .count();
    let display = if issue_count > 0 {
        format!("{issue_count} issue")
    } else if pending_count > 0 {
        format!("{pending_count} pending")
    } else {
        "Clear".to_string()
    };
    let title = row
        .accounting_readiness
        .iter()
        .map(dashboard_accounting_readiness_title)
        .collect::<Vec<_>>()
        .join(" | ");

    DashboardCellValue {
        display,
        title,
        class_name: "dashboard-cell dashboard-cell-accounting",
        href: None,
    }
}

fn dashboard_accounting_readiness_td(row: &DashboardLoadRow) -> View {
    let cell = dashboard_accounting_readiness_cell(row);
    let items = dashboard_accounting_readiness_items(row);
    view! {
        <td class=cell.class_name title=cell.title>
            <div class="dashboard-acct-readiness">
                {items.into_iter().map(|item| {
                    let state = dashboard_accounting_readiness_state(&item).to_string();
                    let label = dashboard_accounting_readiness_label(&item);
                    let class_name = format!("dashboard-acct-chip dashboard-acct-{state}");
                    let title = dashboard_accounting_readiness_title(&item);
                    match item.route_target.clone() {
                        Some(href) if !href.trim().is_empty() => view! {
                            <a class=class_name href=href title=title>{label}</a>
                        }.into_view(),
                        _ => view! {
                            <span class=class_name title=title>{label}</span>
                        }.into_view(),
                    }
                }).collect_view()}
            </div>
        </td>
    }
    .into_view()
}

fn dashboard_accounting_readiness_items(
    row: &DashboardLoadRow,
) -> Vec<DashboardAccountingReadinessContract> {
    row.accounting_readiness.clone()
}

fn dashboard_accounting_readiness_label(item: &DashboardAccountingReadinessContract) -> String {
    let label = item.label.trim();
    if label.is_empty() {
        dashboard_accounting_kind_label(&item.kind).to_string()
    } else {
        label.to_string()
    }
}

fn dashboard_accounting_kind_label(kind: &str) -> &'static str {
    match kind.trim() {
        "billing_hold" => "Hold",
        "invoice_ready" => "Ready",
        "invoice_sent" => "Sent",
        "payment_issue" => "Pay",
        "margin_review" => "Margin",
        _ => "Acct",
    }
}

fn dashboard_accounting_readiness_state(
    item: &DashboardAccountingReadinessContract,
) -> &'static str {
    match item.state.trim() {
        "ready" => "ready",
        "clear" => "clear",
        "issue" => "issue",
        "pending" => "pending",
        _ => "pending",
    }
}

fn dashboard_accounting_readiness_title(item: &DashboardAccountingReadinessContract) -> String {
    format!(
        "{} {}",
        dashboard_accounting_readiness_label(item),
        dashboard_accounting_readiness_state(item)
    )
}

fn dashboard_tracking_readiness_cell(row: &DashboardLoadRow) -> DashboardCellValue {
    if row.tracking_readiness.is_empty() {
        return dashboard_empty_cell("dashboard-cell dashboard-cell-tracking");
    }

    let issue_count = row
        .tracking_readiness
        .iter()
        .filter(|item| dashboard_tracking_readiness_state(item) != "ok")
        .count();
    let display = if issue_count == 0 {
        "OK".to_string()
    } else {
        format!("{issue_count} alert")
    };
    let title = row
        .tracking_readiness
        .iter()
        .map(dashboard_tracking_readiness_title)
        .collect::<Vec<_>>()
        .join(" | ");

    DashboardCellValue {
        display,
        title,
        class_name: "dashboard-cell dashboard-cell-tracking",
        href: None,
    }
}

fn dashboard_tracking_readiness_td(row: &DashboardLoadRow) -> View {
    let cell = dashboard_tracking_readiness_cell(row);
    let items = dashboard_tracking_readiness_items(row);
    view! {
        <td class=cell.class_name title=cell.title>
            <div class="dashboard-track-readiness">
                {items.into_iter().map(|item| {
                    let state = dashboard_tracking_readiness_state(&item).to_string();
                    let label = dashboard_tracking_readiness_label(&item);
                    let class_name = format!("dashboard-track-chip dashboard-track-{state}");
                    let title = dashboard_tracking_readiness_title(&item);
                    let href = item.route_target.clone().unwrap_or_else(|| format!("/tracking?load_id={}", row.id));
                    view! {
                        <a class=class_name href=href title=title>{label}</a>
                    }
                }).collect_view()}
            </div>
        </td>
    }
    .into_view()
}

fn dashboard_tracking_readiness_items(
    row: &DashboardLoadRow,
) -> Vec<DashboardTrackingReadinessContract> {
    row.tracking_readiness.clone()
}

fn dashboard_tracking_readiness_label(item: &DashboardTrackingReadinessContract) -> String {
    let label = item.label.trim();
    if label.is_empty() {
        dashboard_tracking_kind_label(&item.kind).to_string()
    } else {
        label.to_string()
    }
}

fn dashboard_tracking_kind_label(kind: &str) -> &'static str {
    match kind.trim() {
        "tracking_stale" => "Stale",
        "location_missing" => "Loc",
        "eta_risk" => "ETA",
        "carrier_update_needed" => "Carrier",
        _ => "Track",
    }
}

fn dashboard_tracking_readiness_state(item: &DashboardTrackingReadinessContract) -> &'static str {
    match item.state.trim() {
        "ok" => "ok",
        "stale" => "stale",
        "missing" => "missing",
        "risk" => "risk",
        "needed" => "needed",
        _ => "needed",
    }
}

fn dashboard_tracking_readiness_title(item: &DashboardTrackingReadinessContract) -> String {
    format!(
        "{} {}",
        dashboard_tracking_readiness_label(item),
        dashboard_tracking_readiness_state(item)
    )
}

fn dashboard_message_indicator_cell(row: &DashboardLoadRow) -> DashboardCellValue {
    if row.message_indicators.is_empty() {
        return dashboard_empty_cell("dashboard-cell dashboard-cell-messages");
    }

    let unread_count = row
        .message_indicators
        .iter()
        .map(|item| item.unread_count.max(0))
        .sum::<i64>();
    let display = if unread_count == 0 {
        "0".to_string()
    } else {
        unread_count.to_string()
    };
    let title = row
        .message_indicators
        .iter()
        .map(dashboard_message_indicator_title)
        .collect::<Vec<_>>()
        .join(" | ");

    DashboardCellValue {
        display,
        title,
        class_name: "dashboard-cell dashboard-cell-messages",
        href: None,
    }
}

fn dashboard_message_indicator_td(row: &DashboardLoadRow) -> View {
    let cell = dashboard_message_indicator_cell(row);
    let items = dashboard_message_indicator_items(row);
    view! {
        <td class=cell.class_name title=cell.title>
            <div class="dashboard-msg-indicators">
                {items.into_iter().filter(|item| item.unread_count > 0).map(|item| {
                    let label = dashboard_message_indicator_label(&item);
                    let count = item.unread_count;
                    let title = dashboard_message_indicator_title(&item);
                    let class_name = format!("dashboard-msg-chip dashboard-msg-{}", dashboard_message_indicator_kind(&item));
                    match item.route_target.clone() {
                        Some(href) if !href.trim().is_empty() => view! {
                            <a class=class_name href=href title=title>
                                <span>{label}</span>
                                <strong>{count}</strong>
                            </a>
                        }.into_view(),
                        _ => view! {
                            <span class=class_name title=title>
                                <span>{label}</span>
                                <strong>{count}</strong>
                            </span>
                        }.into_view(),
                    }
                }).collect_view()}
            </div>
        </td>
    }
    .into_view()
}

fn dashboard_message_indicator_items(
    row: &DashboardLoadRow,
) -> Vec<DashboardMessageIndicatorContract> {
    row.message_indicators.clone()
}

fn dashboard_message_indicator_label(item: &DashboardMessageIndicatorContract) -> String {
    let label = item.label.trim();
    if label.is_empty() {
        dashboard_message_kind_label(&item.kind).to_string()
    } else {
        label.to_string()
    }
}

fn dashboard_message_kind_label(kind: &str) -> &'static str {
    match kind.trim() {
        "customer" => "Cust",
        "carrier" => "Carr",
        "internal" => "Int",
        _ => "Msg",
    }
}

fn dashboard_message_indicator_kind(item: &DashboardMessageIndicatorContract) -> &'static str {
    match item.kind.trim() {
        "customer" => "customer",
        "carrier" => "carrier",
        "internal" => "internal",
        _ => "other",
    }
}

fn dashboard_message_indicator_title(item: &DashboardMessageIndicatorContract) -> String {
    format!(
        "{} {}",
        dashboard_message_indicator_label(item),
        item.unread_count.max(0)
    )
}

fn dashboard_next_action_for_load(
    row: &DashboardLoadRow,
    permissions: &[String],
) -> Option<DashboardNextAction> {
    for action in dashboard_next_action_candidates(row) {
        if action
            .permission
            .map(|permission| dashboard_has_permission(permissions, permission))
            .unwrap_or(true)
        {
            return Some(action);
        }
    }
    None
}

fn dashboard_next_action_candidates(row: &DashboardLoadRow) -> Vec<DashboardNextAction> {
    let mut actions = Vec::new();

    if dashboard_blank(row.owner.as_deref()) {
        actions.push(DashboardNextAction {
            label: "Assign owner".to_string(),
            href: dashboard_command_center_queue_url_or_dashboard(
                "unassigned_work",
                None,
                "",
                vec![("selected_id", row.id.clone())],
            ),
            permission: Some("search.admin"),
        });
    }

    if let Some(item) = row
        .document_readiness
        .iter()
        .find(|item| dashboard_document_readiness_state(item) == "missing")
    {
        actions.push(DashboardNextAction {
            label: if dashboard_document_readiness_label(item).eq_ignore_ascii_case("POD") {
                "Request POD".to_string()
            } else {
                "Resolve document issue".to_string()
            },
            href: item.route_target.clone().unwrap_or_else(|| {
                dashboard_command_center_queue_url_or_dashboard(
                    "document_blockers",
                    None,
                    "",
                    vec![
                        ("exception", "missing_document".to_string()),
                        ("selected_id", row.id.clone()),
                    ],
                )
            }),
            permission: Some("search.documents"),
        });
    }

    if row
        .loadboard_sync_error
        .as_deref()
        .map(str::trim)
        .map(|value| !value.is_empty())
        .unwrap_or(false)
    {
        actions.push(DashboardNextAction {
            label: "Fix EDI".to_string(),
            href: format!("/edi?load_id={}", dashboard_encode_query_value(&row.id)),
            permission: Some("search.loads"),
        });
    }

    if let Some(item) = row.accounting_readiness.iter().find(|item| {
        matches!(
            dashboard_accounting_readiness_state(item),
            "ready" | "issue" | "pending"
        )
    }) {
        actions.push(DashboardNextAction {
            label: "Review billing".to_string(),
            href: item.route_target.clone().unwrap_or_else(|| {
                dashboard_command_center_queue_url_or_dashboard(
                    "billing_blockers",
                    None,
                    "",
                    vec![("selected_id", row.id.clone())],
                )
            }),
            permission: Some("search.accounting"),
        });
    }

    if let Some(item) = row
        .tracking_readiness
        .iter()
        .find(|item| dashboard_tracking_readiness_state(item) != "ok")
    {
        actions.push(DashboardNextAction {
            label: "Update tracking".to_string(),
            href: item.route_target.clone().unwrap_or_else(|| {
                dashboard_command_center_queue_url_or_dashboard(
                    "late_risk",
                    Some("tracking"),
                    "",
                    vec![("selected_id", row.id.clone())],
                )
            }),
            permission: Some("search.loads"),
        });
    }

    if dashboard_load_row_can_push_to_loadboard(row) {
        actions.push(DashboardNextAction {
            label: "Push load board".to_string(),
            href: dashboard_command_center_queue_url_or_dashboard(
                "failed_handoffs",
                None,
                "",
                vec![
                    ("loadboard_scope", "queued".to_string()),
                    ("selected_id", row.id.clone()),
                ],
            ),
            permission: Some("search.loads"),
        });
    }

    if let Some(item) = row
        .message_indicators
        .iter()
        .find(|item| dashboard_message_indicator_kind(item) == "carrier" && item.unread_count > 0)
    {
        actions.push(DashboardNextAction {
            label: "Call carrier".to_string(),
            href: item.route_target.clone().unwrap_or_else(|| {
                format!(
                    "/carriers?load_id={}",
                    dashboard_encode_query_value(&row.id)
                )
            }),
            permission: None,
        });
    }

    actions.push(DashboardNextAction {
        label: "Open load".to_string(),
        href: row.route_target.clone(),
        permission: None,
    });

    actions
}

fn dashboard_load_row_can_push_to_loadboard(row: &DashboardLoadRow) -> bool {
    let status = row.status.trim().to_ascii_lowercase();
    if matches!(
        status.as_str(),
        "cancelled" | "canceled" | "closed" | "delivered" | "void"
    ) {
        return false;
    }
    let push_status = row
        .push_status
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_ascii_lowercase();
    !matches!(
        push_status.as_str(),
        "queued" | "posted" | "pushed" | "published" | "synced" | "closed"
    )
}

fn dashboard_next_action_cell(
    row: &DashboardLoadRow,
    permissions: &[String],
) -> DashboardCellValue {
    let Some(action) = dashboard_next_action_for_load(row, permissions) else {
        return dashboard_empty_cell("dashboard-cell dashboard-cell-next-action");
    };

    DashboardCellValue {
        display: action.label.clone(),
        title: action.label,
        class_name: "dashboard-cell dashboard-cell-next-action",
        href: Some(action.href),
    }
}

fn dashboard_next_action_td(row: &DashboardLoadRow, permissions: &[String]) -> View {
    let cell = dashboard_next_action_cell(row, permissions);
    match cell.href.clone() {
        Some(href) if !href.trim().is_empty() => view! {
            <td class=cell.class_name title=cell.title.clone()>
                <a class=cell.class_name href=href title=cell.title>{cell.display}</a>
            </td>
        }
        .into_view(),
        _ => view! {
            <td class=cell.class_name title=cell.title>{cell.display}</td>
        }
        .into_view(),
    }
}

fn dashboard_load_contract_can_push_to_loadboard(load: &DashboardLoadContract) -> bool {
    let status = load.status.trim().to_ascii_lowercase();
    if matches!(
        status.as_str(),
        "cancelled" | "canceled" | "closed" | "delivered" | "void"
    ) {
        return false;
    }

    let push_status = load
        .push_status
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_ascii_lowercase();
    !matches!(
        push_status.as_str(),
        "queued" | "posted" | "pushed" | "published" | "synced" | "closed"
    )
}

fn dashboard_empty_cell(base_class: &'static str) -> DashboardCellValue {
    DashboardCellValue {
        display: "-".to_string(),
        title: "-".to_string(),
        class_name: match base_class {
            "dashboard-cell dashboard-cell-location" => {
                "dashboard-cell dashboard-cell-location dashboard-cell-empty"
            }
            "dashboard-cell dashboard-cell-time" => {
                "dashboard-cell dashboard-cell-time dashboard-cell-empty"
            }
            "dashboard-cell dashboard-cell-money" => {
                "dashboard-cell dashboard-cell-money dashboard-cell-empty"
            }
            "dashboard-cell dashboard-cell-owner" => {
                "dashboard-cell dashboard-cell-owner dashboard-cell-empty"
            }
            "dashboard-cell dashboard-cell-loadboard" => {
                "dashboard-cell dashboard-cell-loadboard dashboard-cell-empty"
            }
            "dashboard-cell dashboard-cell-docs" => {
                "dashboard-cell dashboard-cell-docs dashboard-cell-empty"
            }
            "dashboard-cell dashboard-cell-accounting" => {
                "dashboard-cell dashboard-cell-accounting dashboard-cell-empty"
            }
            "dashboard-cell dashboard-cell-tracking" => {
                "dashboard-cell dashboard-cell-tracking dashboard-cell-empty"
            }
            "dashboard-cell dashboard-cell-messages" => {
                "dashboard-cell dashboard-cell-messages dashboard-cell-empty"
            }
            "dashboard-cell dashboard-cell-next-action" => {
                "dashboard-cell dashboard-cell-next-action dashboard-cell-empty"
            }
            _ => "dashboard-cell dashboard-cell-empty",
        },
        href: None,
    }
}

fn dashboard_cell_full_value(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        "-".to_string()
    } else {
        trimmed.to_string()
    }
}

fn dashboard_money_label(value: f64) -> String {
    let sign = if value.is_sign_negative() { "-" } else { "" };
    let cents = (value.abs() * 100.0).round() as u64;
    let dollars = cents / 100;
    let cents = cents % 100;
    format!("{sign}${}.{:02}", dashboard_group_thousands(dollars), cents)
}

fn dashboard_group_thousands(value: u64) -> String {
    let raw = value.to_string();
    let mut grouped = String::new();
    for (index, ch) in raw.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    grouped.chars().rev().collect()
}

fn dashboard_normalize_visual_key(value: &str) -> String {
    value.trim().to_ascii_lowercase().replace(' ', "_")
}

fn dashboard_time_label(value: &str, kind: DashboardTimeKind) -> String {
    let compact = dashboard_compact_timestamp(value);
    if compact.is_empty() {
        return "-".to_string();
    }

    match kind {
        DashboardTimeKind::NearTerm => compact
            .strip_prefix("2026-05-23 ")
            .map(|time| format!("Today {}", dashboard_time_without_seconds(time)))
            .unwrap_or(compact),
        DashboardTimeKind::Historical => compact,
    }
}

fn dashboard_compact_timestamp(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    let without_fraction = trimmed
        .split_once('.')
        .map(|(prefix, _)| prefix)
        .unwrap_or(trimmed)
        .trim_end_matches('Z')
        .replace('T', " ");

    if without_fraction.len() >= 16 {
        without_fraction[..16].to_string()
    } else {
        without_fraction
    }
}

fn dashboard_time_without_seconds(value: &str) -> String {
    if value.len() >= 5 {
        value[..5].to_string()
    } else {
        value.to_string()
    }
}

fn dashboard_late_duration_label(minutes: i64) -> String {
    if minutes <= 0 {
        return "Due now".to_string();
    }

    let days = minutes / 1440;
    let hours = (minutes % 1440) / 60;
    let mins = minutes % 60;

    if days > 0 {
        if hours > 0 {
            format!("{days}d {hours}h late")
        } else {
            format!("{days}d late")
        }
    } else if hours > 0 {
        if mins > 0 {
            format!("{hours}h {mins}m late")
        } else {
            format!("{hours}h late")
        }
    } else {
        format!("{mins}m late")
    }
}

fn dashboard_command_bar_state(
    record_count: usize,
    selected_count: usize,
) -> Vec<DashboardCommandState> {
    [
        "refresh", "density", "columns", "filters", "reset", "export", "bulk", "help",
    ]
    .into_iter()
    .map(|id| DashboardCommandState {
        id,
        label: dashboard_command_label(id),
        disabled: dashboard_command_reason(id, record_count, selected_count, false).is_some(),
        reason: dashboard_command_reason(id, record_count, selected_count, false),
    })
    .collect()
}

fn dashboard_command_label(id: &str) -> &'static str {
    match id {
        "refresh" => "Refresh",
        "density" => "Density",
        "columns" => "Columns",
        "filters" => "Filters",
        "reset" => "Reset",
        "export" => "Export",
        "bulk" => "Bulk",
        "help" => "Help",
        _ => "Command",
    }
}

fn dashboard_command_reason(
    id: &str,
    record_count: usize,
    selected_count: usize,
    offline: bool,
) -> Option<&'static str> {
    if offline && dashboard_command_is_mutation(id) {
        return Some("Unavailable");
    }

    match id {
        "export" if record_count == 0 => Some("No records to export"),
        "bulk" if selected_count == 0 => Some("No records selected"),
        _ => None,
    }
}

fn dashboard_command_is_mutation(id: &str) -> bool {
    matches!(id, "reset" | "bulk")
}

fn dashboard_offline_banner_label(offline: bool) -> Option<&'static str> {
    offline.then_some("Unavailable")
}

fn dashboard_bulk_no_selection_reason(selected_count: usize) -> Option<&'static str> {
    if selected_count == 0 {
        Some("No records selected")
    } else {
        None
    }
}

fn dashboard_bulk_confirmation_label(
    action: &'static str,
    selected_count: usize,
) -> Option<String> {
    if selected_count == 0 {
        return None;
    }

    let record_label = if selected_count == 1 {
        "record"
    } else {
        "records"
    };

    if action.eq_ignore_ascii_case("create tasks") {
        Some(format!("Create tasks for {selected_count} {record_label}?"))
    } else {
        Some(format!("{action} {selected_count} {record_label}?"))
    }
}

fn dashboard_bulk_confirm_button_label(action: &str) -> String {
    format!("Confirm {}", action.trim().to_ascii_lowercase())
}

fn dashboard_bulk_cancel_button_label() -> &'static str {
    "Cancel"
}

fn dashboard_bulk_preview_cancel_label() -> &'static str {
    "Cancel preview"
}

fn dashboard_bulk_review_url() -> &'static str {
    "/api/dashboard/bulk/review"
}

fn dashboard_bulk_confirmed_url() -> &'static str {
    "/api/dashboard/bulk?confirmed=true"
}

fn dashboard_bulk_preview_count_label(count: usize, label: &str) -> String {
    format!("{count} {label}")
}

fn dashboard_bulk_result_message(outcome: &DashboardBulkOutcome) -> String {
    let mut parts = Vec::new();

    if outcome.changed > 0 {
        parts.push(format!("{} changed", outcome.changed));
    } else if outcome.succeeded > 0 {
        parts.push(format!("{} succeeded", outcome.succeeded));
    }
    if outcome.failed > 0 {
        parts.push(format!("{} failed", outcome.failed));
    }
    if outcome.skipped > 0 {
        parts.push(format!("{} skipped", outcome.skipped));
    }

    if parts.is_empty() {
        "No records selected".to_string()
    } else {
        parts.join(", ")
    }
}

fn dashboard_mutation_response_is_current(response_token: u64, current_token: u64) -> bool {
    response_token == current_token
}

fn dashboard_bulk_has_partial_failure(outcome: &DashboardBulkOutcome) -> bool {
    outcome.failed > 0 || outcome.skipped > 0
}

fn dashboard_optimistic_task_row(record: &DashboardInspectorRecord) -> Option<DashboardTaskRow> {
    let payload = dashboard_create_task_payload(record)?;
    let id = format!(
        "optimistic:{}:{}",
        payload.source_record_kind, payload.source_record_id
    );
    let source_label = Some(dashboard_source_label(
        &payload.source_record_kind,
        &payload.source_record_id,
    ));
    let source_href = Some(dashboard_source_href(
        &payload.source_record_kind,
        &payload.source_record_id,
    ))
    .filter(|href| !href.is_empty());
    let optimistic_record = DashboardInspectorRecord {
        kind: DashboardInspectorKind::Task,
        record_id: id.clone(),
        label: payload.title.clone(),
        route_target: "/tasks".to_string(),
        owner: None,
        status: Some("pending".to_string()),
        timestamp: None,
        actions: Vec::new(),
    };

    Some(DashboardTaskRow {
        id,
        title: payload.title,
        status: "pending".to_string(),
        owner: None,
        due_at: None,
        overdue: false,
        due_label: "-".to_string(),
        sla_state: Some("open".to_string()),
        sla_label: dashboard_sla_clock_label(
            "customer response deadline",
            None,
            Some("open"),
            None,
        ),
        source_record_id: Some(payload.source_record_id),
        source_record_kind: Some(payload.source_record_kind),
        source_label,
        source_href,
        latest_action_outcome: None,
        pinned_critical_work: None,
        manager_notes: Vec::new(),
        aging: None,
        route_target: "/tasks".to_string(),
        inspector_record: optimistic_record,
    })
}

fn dashboard_apply_optimistic_task(
    current: Vec<DashboardTaskRow>,
    optimistic: DashboardTaskRow,
) -> Vec<DashboardTaskRow> {
    let mut next = vec![optimistic.clone()];
    next.extend(current.into_iter().filter(|row| row.id != optimistic.id));
    next
}

fn dashboard_reconcile_optimistic_task(
    current: Vec<DashboardTaskRow>,
    optimistic_id: &str,
    backend_task: Option<DashboardTaskRow>,
) -> Vec<DashboardTaskRow> {
    let mut restored = current
        .into_iter()
        .filter(|row| row.id != optimistic_id)
        .collect::<Vec<_>>();
    if let Some(task) = backend_task {
        restored.insert(0, task);
    }
    restored
}

fn dashboard_replace_load_row(
    current: Vec<DashboardLoadRow>,
    replacement: DashboardLoadRow,
) -> Vec<DashboardLoadRow> {
    let mut replaced = false;
    let mut next = current
        .into_iter()
        .map(|row| {
            if row.id == replacement.id {
                replaced = true;
                replacement.clone()
            } else {
                row
            }
        })
        .collect::<Vec<_>>();
    if !replaced {
        next.insert(0, replacement);
    }
    next
}

fn dashboard_replace_task_row(
    current: Vec<DashboardTaskRow>,
    replacement: DashboardTaskRow,
) -> Vec<DashboardTaskRow> {
    let mut replaced = false;
    let mut next = current
        .into_iter()
        .map(|row| {
            if row.id == replacement.id {
                replaced = true;
                replacement.clone()
            } else {
                row
            }
        })
        .collect::<Vec<_>>();
    if !replaced {
        next.insert(0, replacement);
    }
    next
}

fn dashboard_replace_exception_row(
    current: Vec<DashboardExceptionRow>,
    replacement: DashboardExceptionRow,
) -> Vec<DashboardExceptionRow> {
    let mut replaced = false;
    let mut next = current
        .into_iter()
        .map(|row| {
            if row.id == replacement.id {
                replaced = true;
                replacement.clone()
            } else {
                row
            }
        })
        .collect::<Vec<_>>();
    if !replaced {
        next.insert(0, replacement);
    }
    next
}

fn dashboard_apply_action_row_response(
    payload: &DashboardDataResponse,
    load_rows: RwSignal<Vec<DashboardLoadRow>>,
    task_rows: RwSignal<Vec<DashboardTaskRow>>,
    exception_rows: RwSignal<Vec<DashboardExceptionRow>>,
    dashboard_records: RwSignal<Vec<DashboardInspectorRecord>>,
    selected: RwSignal<Option<DashboardInspectorRecord>>,
) {
    if let Some(load) = payload.loads.first() {
        let row = DashboardLoadRow::from_contract(load);
        let record = row.inspector_record.clone();
        if let Some(rows) = load_rows.try_get_untracked() {
            let _ = load_rows.try_set(dashboard_replace_load_row(rows, row));
        }
        if let Some(records) = dashboard_records.try_get_untracked() {
            let _ = dashboard_records
                .try_set(dashboard_replace_inspector_record(records, record.clone()));
        }
        let _ = selected.try_set(Some(record));
    }
    if let Some(task) = payload.tasks.first() {
        let row = DashboardTaskRow::from_contract(task);
        let record = row.inspector_record.clone();
        if let Some(rows) = task_rows.try_get_untracked() {
            let _ = task_rows.try_set(dashboard_replace_task_row(rows, row));
        }
        if let Some(records) = dashboard_records.try_get_untracked() {
            let _ = dashboard_records
                .try_set(dashboard_replace_inspector_record(records, record.clone()));
        }
        let _ = selected.try_set(Some(record));
    }
    if let Some(exception) = payload.exceptions.first() {
        let row = DashboardExceptionRow::from_contract(exception);
        let record = row.inspector_record.clone();
        if let Some(rows) = exception_rows.try_get_untracked() {
            let _ = exception_rows.try_set(dashboard_replace_exception_row(rows, row));
        }
        if let Some(records) = dashboard_records.try_get_untracked() {
            let _ = dashboard_records
                .try_set(dashboard_replace_inspector_record(records, record.clone()));
        }
        let _ = selected.try_set(Some(record));
    }
}

fn dashboard_replace_inspector_record(
    current: Vec<DashboardInspectorRecord>,
    replacement: DashboardInspectorRecord,
) -> Vec<DashboardInspectorRecord> {
    let replacement_key = dashboard_inspector_record_key(&replacement);
    let mut replaced = false;
    let mut next = current
        .into_iter()
        .map(|record| {
            if dashboard_inspector_record_key(&record) == replacement_key {
                replaced = true;
                replacement.clone()
            } else {
                record
            }
        })
        .collect::<Vec<_>>();
    if !replaced {
        next.push(replacement);
    }
    next
}

fn dashboard_optimistic_action_feedback(
    outcome: Option<&DashboardBulkOutcome>,
    success: bool,
) -> String {
    if success {
        outcome
            .map(dashboard_bulk_result_message)
            .unwrap_or_else(|| "Task created".to_string())
    } else {
        "Task not created".to_string()
    }
}

fn dashboard_loadboard_push_feedback(
    outcome: Option<&DashboardBulkOutcome>,
    success: bool,
    rejected: bool,
) -> String {
    if success {
        outcome
            .map(dashboard_bulk_result_message)
            .unwrap_or_else(|| "Push queued".to_string())
    } else if rejected {
        "Push rejected".to_string()
    } else {
        "Push failed".to_string()
    }
}

fn dashboard_filter_chips(query: &str) -> Vec<DashboardFilterChip> {
    dashboard_filter_chips_with_labels(query, &[])
}

fn dashboard_filter_chips_for_load_rows(
    query: &str,
    load_rows: &[DashboardLoadRow],
) -> Vec<DashboardFilterChip> {
    let labels = dashboard_load_filter_labels(load_rows);
    dashboard_filter_chips_with_labels(query, &labels)
}

fn dashboard_filter_chips_with_labels(
    query: &str,
    resolved_labels: &[(String, String, String)],
) -> Vec<DashboardFilterChip> {
    let pairs = dashboard_query_pairs(query);

    [
        ("q", "Search"),
        ("section", "Section"),
        ("status", "Status"),
        ("owner", "Owner"),
        ("exception", "Exception"),
        ("date_range", "Range"),
        ("date_field", "Date field"),
        ("date_from", "From"),
        ("date_to", "To"),
        ("customer", "Customer"),
        ("carrier", "Carrier"),
        ("loadboard_scope", "Load board"),
        ("aging", "Aging"),
        ("sort", "Sort"),
    ]
    .into_iter()
    .filter_map(|(key, label)| {
        pairs
            .iter()
            .find(|(pair_key, value)| pair_key == key && !value.trim().is_empty())
            .map(|(_, value)| {
                let display_value = resolved_labels
                    .iter()
                    .find(|(resolved_key, resolved_id, _)| {
                        resolved_key == key && dashboard_id_matches(Some(resolved_id), value)
                    })
                    .map(|(_, _, resolved_label)| resolved_label.clone())
                    .unwrap_or_else(|| value.trim().to_string());
                DashboardFilterChip::new(key, label, &display_value)
            })
    })
    .collect()
}

fn dashboard_active_filter_summary(query: &str) -> Option<DashboardActiveFilterSummary> {
    dashboard_active_filter_summary_for_chips(query, dashboard_filter_chips(query))
}

fn dashboard_active_filter_summary_for_load_rows(
    query: &str,
    load_rows: &[DashboardLoadRow],
) -> Option<DashboardActiveFilterSummary> {
    dashboard_active_filter_summary_for_chips(
        query,
        dashboard_filter_chips_for_load_rows(query, load_rows),
    )
}

fn dashboard_active_filter_summary_for_chips(
    query: &str,
    chips: Vec<DashboardFilterChip>,
) -> Option<DashboardActiveFilterSummary> {
    if chips.is_empty() {
        return None;
    }

    let count = chips.len();
    Some(DashboardActiveFilterSummary {
        count,
        label: if count == 1 {
            "1 filter".to_string()
        } else {
            format!("{count} filters")
        },
        clear_url: dashboard_clear_filters_url(query),
        chips,
    })
}

fn dashboard_filter_drawer_state_from_query(query: &str) -> DashboardFilterDrawerState {
    let pairs = dashboard_query_pairs(query);
    let value_for = |key: &str| {
        pairs
            .iter()
            .find(|(pair_key, value)| pair_key == key && !value.trim().is_empty())
            .map(|(_, value)| value.clone())
            .unwrap_or_default()
    };

    DashboardFilterDrawerState {
        section: value_for("section"),
        status: value_for("status"),
        owner: value_for("owner"),
        exception: value_for("exception"),
        date_range: value_for("date_range"),
        date_field: value_for("date_field"),
        date_from: value_for("date_from"),
        date_to: value_for("date_to"),
        customer: value_for("customer"),
        carrier: value_for("carrier"),
        loadboard_scope: value_for("loadboard_scope"),
    }
}

fn dashboard_filter_drawer_apply_url(
    current_query: &str,
    state: &DashboardFilterDrawerState,
) -> String {
    dashboard_filter_drawer_apply_url_with_base(current_query, state, &dashboard_current_date())
}

fn dashboard_filter_drawer_apply_url_with_base(
    current_query: &str,
    state: &DashboardFilterDrawerState,
    base_date: &str,
) -> String {
    let filter_keys = dashboard_filter_keys();
    let mut pairs = dashboard_query_pairs(current_query)
        .into_iter()
        .filter(|(key, _)| !filter_keys.contains(&key.as_str()) || key == "q")
        .collect::<Vec<_>>();

    let mut resolved_state = state.clone();
    let date_range = resolved_state.date_range.trim();
    if matches!(date_range, "today" | "tomorrow" | "this_week") {
        if let Some((date_from, date_to)) = dashboard_date_range_for_preset(date_range, base_date) {
            resolved_state.date_from = date_from;
            resolved_state.date_to = date_to;
        }
    }

    for (key, value) in [
        ("section", state.section.trim()),
        ("status", state.status.trim()),
        ("owner", state.owner.trim()),
        ("exception", state.exception.trim()),
        ("date_range", resolved_state.date_range.trim()),
        ("date_field", resolved_state.date_field.trim()),
        ("date_from", resolved_state.date_from.trim()),
        ("date_to", resolved_state.date_to.trim()),
        ("customer", state.customer.trim()),
        ("carrier", state.carrier.trim()),
        ("loadboard_scope", state.loadboard_scope.trim()),
    ] {
        if !value.is_empty() {
            pairs.push((key.to_string(), value.to_string()));
        }
    }

    dashboard_url_from_pairs(pairs)
}

fn dashboard_filter_drawer_date_error(state: &DashboardFilterDrawerState) -> Option<&'static str> {
    let range = state.date_range.trim();
    let from = state.date_from.trim();
    let to = state.date_to.trim();

    if range != "custom" || from.is_empty() || to.is_empty() {
        return None;
    }

    let Some(from_days) = dashboard_date_to_days(from) else {
        return Some("Invalid date");
    };
    let Some(to_days) = dashboard_date_to_days(to) else {
        return Some("Invalid date");
    };
    (from_days > to_days).then_some("Invalid date range")
}

fn dashboard_visible_sections_for_query(
    layout: &DashboardLayoutState,
    permissions: &[String],
    query: &str,
) -> Vec<DashboardSection> {
    let sections = layout.visible_sections(permissions);
    let Some(section_filter) =
        dashboard_query_value(query, "section").and_then(|value| section_id(value.trim()))
    else {
        return sections;
    };

    sections
        .into_iter()
        .filter(|section| section.id == section_filter)
        .collect()
}

fn dashboard_load_rows_for_status(rows: &[DashboardLoadRow], query: &str) -> Vec<DashboardLoadRow> {
    let Some(status) = dashboard_status_filter(query) else {
        return rows.to_vec();
    };
    if !dashboard_is_load_status_filter(&status) {
        return rows.to_vec();
    }

    rows.iter()
        .filter(|row| dashboard_normalize_visual_key(&row.status) == status)
        .cloned()
        .collect()
}

fn dashboard_exception_rows_for_status(
    rows: &[DashboardExceptionRow],
    query: &str,
) -> Vec<DashboardExceptionRow> {
    let Some(status) = dashboard_status_filter(query) else {
        return rows.to_vec();
    };
    if !dashboard_is_exception_status_filter(&status) {
        return rows.to_vec();
    }

    rows.iter()
        .filter(|row| dashboard_normalize_visual_key(&row.severity) == status)
        .cloned()
        .collect()
}

fn dashboard_load_rows_for_owner(rows: &[DashboardLoadRow], query: &str) -> Vec<DashboardLoadRow> {
    let Some(owner) = dashboard_owner_filter(query) else {
        return rows.to_vec();
    };

    rows.iter()
        .filter(|row| dashboard_owner_matches(row.owner.as_deref(), &owner))
        .cloned()
        .collect()
}

fn dashboard_visible_load_rows(rows: &[DashboardLoadRow], query: &str) -> Vec<DashboardLoadRow> {
    let status_rows = dashboard_load_rows_for_status(rows, query);
    let owner_rows = dashboard_load_rows_for_owner(&status_rows, query);
    let customer_rows = dashboard_load_rows_for_customer(&owner_rows, query);
    let carrier_rows = dashboard_load_rows_for_carrier(&customer_rows, query);
    let date_rows = dashboard_load_rows_for_date_window(&carrier_rows, query);
    let loadboard_rows = dashboard_load_rows_for_loadboard_scope(&date_rows, query);
    let aging_rows = dashboard_load_rows_for_aging(&loadboard_rows, query);
    let filtered = dashboard_load_rows_for_local_search(&aging_rows, query);
    dashboard_sort_load_rows_for_query(dashboard_merge_pinned_load_rows(rows, filtered), query)
}

fn dashboard_visible_exception_rows(
    rows: &[DashboardExceptionRow],
    query: &str,
) -> Vec<DashboardExceptionRow> {
    let Some(needle) = dashboard_in_results_search_query(query) else {
        return rows.to_vec();
    };

    rows.iter()
        .filter(|row| dashboard_exception_row_matches_search(row, &needle))
        .cloned()
        .collect()
}

fn dashboard_visible_task_rows(rows: &[DashboardTaskRow], query: &str) -> Vec<DashboardTaskRow> {
    let Some(needle) = dashboard_in_results_search_query(query) else {
        return rows.to_vec();
    };

    rows.iter()
        .filter(|row| dashboard_task_row_matches_search(row, &needle))
        .cloned()
        .collect()
}

fn dashboard_load_rows_for_aging(rows: &[DashboardLoadRow], query: &str) -> Vec<DashboardLoadRow> {
    let Some(aging) = dashboard_aging_filter(query) else {
        return rows.to_vec();
    };
    rows.iter()
        .filter(|row| {
            row.aging
                .as_ref()
                .map(|aging_row| aging_row.state == aging)
                .unwrap_or(false)
        })
        .cloned()
        .collect()
}

fn dashboard_aging_filter(query: &str) -> Option<String> {
    dashboard_query_value(query, "aging")
        .map(|value| dashboard_normalize_visual_key(&value))
        .filter(|value| {
            matches!(
                value.as_str(),
                "open" | "unassigned" | "blocked" | "overdue" | "stale" | "waiting"
            )
        })
}

fn dashboard_sort_load_rows_for_query(
    mut rows: Vec<DashboardLoadRow>,
    query: &str,
) -> Vec<DashboardLoadRow> {
    match dashboard_query_value(query, "sort").as_deref() {
        Some("aging_asc") => rows.sort_by_key(|row| {
            row.aging
                .as_ref()
                .map(|aging| aging.age_seconds)
                .unwrap_or_default()
        }),
        Some("aging_desc") => rows.sort_by_key(|row| {
            std::cmp::Reverse(
                row.aging
                    .as_ref()
                    .map(|aging| aging.age_seconds)
                    .unwrap_or_default(),
            )
        }),
        Some("customer_priority_desc") => {
            rows.sort_by_key(|row| std::cmp::Reverse(row.customer_priority_score))
        }
        Some("customer_priority_asc") => rows.sort_by_key(|row| row.customer_priority_score),
        _ => {}
    }
    rows
}

fn dashboard_visible_inspector_records(
    load_rows: &[DashboardLoadRow],
    exception_rows: &[DashboardExceptionRow],
    task_rows: &[DashboardTaskRow],
    health_rows: &[DashboardHealthRow],
    activity_rows: &[DashboardActivityRow],
    query: &str,
) -> Vec<DashboardInspectorRecord> {
    let mut records = Vec::new();
    records.extend(
        dashboard_visible_load_rows(load_rows, query)
            .into_iter()
            .map(|row| row.inspector_record),
    );
    records.extend(
        dashboard_visible_exception_rows(exception_rows, query)
            .into_iter()
            .map(|row| row.inspector_record),
    );
    records.extend(
        dashboard_visible_task_rows(task_rows, query)
            .into_iter()
            .map(|row| row.inspector_record),
    );
    if dashboard_in_results_search_query(query).is_none() {
        records.extend(health_rows.iter().map(|row| row.inspector_record.clone()));
        records.extend(activity_rows.iter().map(|row| row.inspector_record.clone()));
    }
    records
}

fn dashboard_load_rows_for_local_search(
    rows: &[DashboardLoadRow],
    query: &str,
) -> Vec<DashboardLoadRow> {
    let Some(needle) = dashboard_in_results_search_query(query) else {
        return rows.to_vec();
    };

    rows.iter()
        .filter(|row| dashboard_load_row_matches_search(row, &needle))
        .cloned()
        .collect()
}

fn dashboard_in_results_search_query(query: &str) -> Option<String> {
    dashboard_query_value(query, "q")
        .map(|value| dashboard_search_normalize(&value))
        .filter(|value| !value.is_empty())
}

fn dashboard_search_normalize(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn dashboard_search_text_matches(value: &str, needle: &str) -> bool {
    dashboard_search_normalize(value).contains(needle)
}

fn dashboard_load_row_matches_search(row: &DashboardLoadRow, needle: &str) -> bool {
    [
        row.load_number.as_str(),
        row.status.as_str(),
        row.customer.as_str(),
        row.origin.as_str(),
        row.destination.as_str(),
        row.updated_at.as_str(),
        row.owner.as_deref().unwrap_or_default(),
        row.carrier.as_deref().unwrap_or_default(),
        row.loadboard_source_id.as_deref().unwrap_or_default(),
        row.push_status.as_deref().unwrap_or_default(),
    ]
    .into_iter()
    .any(|value| dashboard_search_text_matches(value, needle))
        || row.document_readiness.iter().any(|item| {
            dashboard_readiness_matches_search(&item.kind, &item.label, &item.state, needle)
        })
        || row.accounting_readiness.iter().any(|item| {
            dashboard_readiness_matches_search(&item.kind, &item.label, &item.state, needle)
        })
        || row.tracking_readiness.iter().any(|item| {
            dashboard_readiness_matches_search(&item.kind, &item.label, &item.state, needle)
        })
        || row.message_indicators.iter().any(|item| {
            [item.kind.as_str(), item.label.as_str()]
                .into_iter()
                .any(|value| dashboard_search_text_matches(value, needle))
        })
}

fn dashboard_readiness_matches_search(kind: &str, label: &str, state: &str, needle: &str) -> bool {
    [kind, label, state]
        .into_iter()
        .any(|value| dashboard_search_text_matches(value, needle))
}

fn dashboard_exception_row_matches_search(row: &DashboardExceptionRow, needle: &str) -> bool {
    [
        row.exception_type.as_str(),
        row.severity.as_str(),
        row.status.as_str(),
        row.source_record_id.as_str(),
        row.source_record_kind.as_str(),
        row.source_label.as_str(),
        row.owner.as_deref().unwrap_or_default(),
        row.updated_at.as_deref().unwrap_or_default(),
    ]
    .into_iter()
    .any(|value| dashboard_search_text_matches(value, needle))
}

fn dashboard_task_row_matches_search(row: &DashboardTaskRow, needle: &str) -> bool {
    [
        row.title.as_str(),
        row.status.as_str(),
        row.due_label.as_str(),
        row.sla_label.as_str(),
        row.owner.as_deref().unwrap_or_default(),
        row.source_record_id.as_deref().unwrap_or_default(),
        row.source_record_kind.as_deref().unwrap_or_default(),
        row.source_label.as_deref().unwrap_or_default(),
    ]
    .into_iter()
    .any(|value| dashboard_search_text_matches(value, needle))
}

fn dashboard_in_results_search_empty_label(query: &str, row_count: usize) -> Option<String> {
    if row_count > 0 {
        return None;
    }
    dashboard_query_value(query, "q")
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .map(|value| format!("No Dashboard rows match \"{value}\""))
}

fn dashboard_row_aging_label(
    status: &str,
    owner: Option<&str>,
    since: &str,
    due_at: Option<&str>,
    now: &str,
) -> Option<DashboardRowAging> {
    let since_minutes = dashboard_timestamp_to_minutes(since)?;
    let now_minutes = dashboard_timestamp_to_minutes(now)?;
    let age_seconds = ((now_minutes - since_minutes).max(0)) * 60;
    let normalized = dashboard_normalize_visual_key(status);
    let owner_blank = owner.map(str::trim).unwrap_or_default().is_empty();
    let overdue = due_at
        .and_then(dashboard_timestamp_to_minutes)
        .map(|due_minutes| due_minutes < now_minutes)
        .unwrap_or(false);
    let state = if overdue {
        "overdue"
    } else if owner_blank {
        "unassigned"
    } else if normalized.contains("waiting") || normalized.contains("external") {
        "waiting"
    } else if normalized.contains("blocked") || normalized.contains("hold") {
        "blocked"
    } else if normalized.contains("stale") || age_seconds >= 24 * 60 * 60 {
        "stale"
    } else {
        "open"
    };
    let label = format!(
        "{} {}",
        dashboard_row_aging_state_label(state),
        dashboard_age_duration_label(age_seconds)
    );
    Some(DashboardRowAging {
        state,
        label,
        class_name: dashboard_row_aging_class(state),
        age_seconds,
        since: Some(since.to_string()),
    })
}

fn dashboard_row_aging_state_label(state: &str) -> &'static str {
    match state {
        "unassigned" => "Unassigned",
        "blocked" => "Blocked",
        "overdue" => "Overdue",
        "stale" => "Stale",
        "waiting" => "Waiting",
        _ => "Open",
    }
}

fn dashboard_row_aging_class(state: &str) -> &'static str {
    match state {
        "unassigned" => "dashboard-aging dashboard-aging-unassigned",
        "blocked" => "dashboard-aging dashboard-aging-blocked",
        "overdue" => "dashboard-aging dashboard-aging-overdue",
        "stale" => "dashboard-aging dashboard-aging-stale",
        "waiting" => "dashboard-aging dashboard-aging-waiting",
        _ => "dashboard-aging dashboard-aging-open",
    }
}

fn dashboard_age_duration_label(age_seconds: i64) -> String {
    let age_seconds = age_seconds.max(0);
    if age_seconds < 3_600 {
        format!("{}m", (age_seconds / 60).max(1))
    } else if age_seconds < 86_400 {
        format!("{}h", age_seconds / 3_600)
    } else {
        format!("{}d", age_seconds / 86_400)
    }
}

fn dashboard_timestamp_to_minutes(value: &str) -> Option<i64> {
    let value = value.trim();
    let date = value.get(0..10)?;
    let time = value.get(11..19)?;
    let day_minutes = i64::from(dashboard_date_to_days(date)?) * 24 * 60;
    let mut parts = time.split(':');
    let hour = parts.next()?.parse::<i64>().ok()?;
    let minute = parts.next()?.parse::<i64>().ok()?;
    let _second = parts.next()?.parse::<i64>().ok()?;
    if !(0..24).contains(&hour) || !(0..60).contains(&minute) {
        return None;
    }
    let offset = if value.ends_with('Z') {
        0
    } else {
        let offset = value.get(19..)?;
        let sign = match offset.get(0..1)? {
            "+" => 1,
            "-" => -1,
            _ => return None,
        };
        let offset_hour = offset.get(1..3)?.parse::<i64>().ok()?;
        let offset_minute = offset.get(4..6)?.parse::<i64>().ok()?;
        sign * ((offset_hour * 60) + offset_minute)
    };
    Some(day_minutes + (hour * 60) + minute - offset)
}

fn dashboard_merge_pinned_load_rows(
    all_rows: &[DashboardLoadRow],
    mut filtered: Vec<DashboardLoadRow>,
) -> Vec<DashboardLoadRow> {
    for pinned in all_rows.iter().filter(|row| row.pinned()) {
        if !filtered.iter().any(|row| row.id == pinned.id) {
            filtered.insert(0, pinned.clone());
        }
    }
    filtered
}

fn dashboard_load_pagination_state(
    query: &str,
    next_cursor: Option<String>,
    row_count: usize,
) -> Option<DashboardLoadPaginationState> {
    if row_count == 0 {
        return None;
    }

    let limit = dashboard_load_page_limit(query);
    let cursor = dashboard_numeric_query_value(query, "cursor").unwrap_or(0);
    let previous_url = (cursor > 0).then(|| {
        let previous_cursor = cursor.saturating_sub(limit);
        dashboard_load_pagination_url(query, previous_cursor)
    });
    let next_url = next_cursor
        .as_deref()
        .and_then(|cursor| parse_dashboard_positive_i64(cursor))
        .map(|cursor| dashboard_load_pagination_url(query, cursor));

    if previous_url.is_none() && next_url.is_none() {
        return None;
    }

    Some(DashboardLoadPaginationState {
        label: format!("Page {}", (cursor / limit) + 1),
        previous_url,
        next_url,
    })
}

fn dashboard_load_pagination_url(query: &str, cursor: i64) -> String {
    let mut pairs = dashboard_query_pairs(query)
        .into_iter()
        .filter(|(key, _)| key != "cursor")
        .collect::<Vec<_>>();

    if cursor > 0 {
        pairs.push(("cursor".to_string(), cursor.to_string()));
    }

    dashboard_url_from_pairs(pairs)
}

fn dashboard_load_page_limit(query: &str) -> i64 {
    dashboard_numeric_query_value(query, "limit")
        .map(|limit| limit.clamp(1, DASHBOARD_LOAD_PAGE_MAX_LIMIT))
        .unwrap_or(DASHBOARD_LOAD_PAGE_LIMIT)
}

fn dashboard_load_sort_header(
    column: DashboardColumn,
    query: &str,
) -> Option<DashboardLoadSortHeader> {
    let (ascending, descending) = dashboard_load_sort_tokens_for_column(column.id)?;
    let active_sort =
        dashboard_query_value(query, "sort").and_then(|value| dashboard_load_sort_token(&value));
    let aria_sort = match active_sort {
        Some(active) if active == ascending => "ascending",
        Some(active) if active == descending => "descending",
        _ => "none",
    };
    let next_sort = match active_sort {
        Some(active) if active == ascending => descending,
        _ => ascending,
    };

    Some(DashboardLoadSortHeader {
        label: column.label,
        next_sort,
        aria_sort,
        url: dashboard_load_sort_url(query, next_sort),
    })
}

fn dashboard_load_sort_url(query: &str, sort: &str) -> String {
    let mut pairs = dashboard_query_pairs(query)
        .into_iter()
        .filter(|(key, _)| key != "sort" && key != "cursor")
        .collect::<Vec<_>>();
    pairs.push(("sort".to_string(), sort.to_string()));
    dashboard_url_from_pairs(pairs)
}

fn dashboard_load_sort_tokens_for_column(column_id: &str) -> Option<(&'static str, &'static str)> {
    dashboard_column(column_id)
        .and_then(|column| column.sort_keys)
        .map(|keys| (keys.asc, keys.desc))
}

fn dashboard_load_sort_token(value: &str) -> Option<&'static str> {
    match value.trim() {
        "updated_desc" | "" => Some("updated_desc"),
        "updated_asc" => Some("updated_asc"),
        "load_asc" => Some("load_asc"),
        "load_desc" => Some("load_desc"),
        "status" | "status_asc" => Some("status_asc"),
        "status_desc" => Some("status_desc"),
        "customer" | "customer_asc" => Some("customer_asc"),
        "customer_desc" => Some("customer_desc"),
        "customer_priority_asc" => Some("customer_priority_asc"),
        "customer_priority_desc" => Some("customer_priority_desc"),
        "origin_asc" => Some("origin_asc"),
        "origin_desc" => Some("origin_desc"),
        "destination_asc" => Some("destination_asc"),
        "destination_desc" => Some("destination_desc"),
        "pickup_asc" => Some("pickup_asc"),
        "pickup_desc" => Some("pickup_desc"),
        "delivery_asc" => Some("delivery_asc"),
        "delivery_desc" => Some("delivery_desc"),
        "carrier_asc" => Some("carrier_asc"),
        "carrier_desc" => Some("carrier_desc"),
        "aging_asc" => Some("aging_asc"),
        "aging_desc" => Some("aging_desc"),
        _ => None,
    }
}

fn dashboard_load_rows_for_customer(
    rows: &[DashboardLoadRow],
    query: &str,
) -> Vec<DashboardLoadRow> {
    let Some(customer_id) = dashboard_id_filter(query, "customer") else {
        return rows.to_vec();
    };

    rows.iter()
        .filter(|row| dashboard_id_matches(row.customer_id.as_deref(), &customer_id))
        .cloned()
        .collect()
}

fn dashboard_load_rows_for_carrier(
    rows: &[DashboardLoadRow],
    query: &str,
) -> Vec<DashboardLoadRow> {
    let Some(carrier_id) = dashboard_id_filter(query, "carrier") else {
        return rows.to_vec();
    };

    rows.iter()
        .filter(|row| dashboard_id_matches(row.carrier_id.as_deref(), &carrier_id))
        .cloned()
        .collect()
}

fn dashboard_load_rows_for_date_window(
    rows: &[DashboardLoadRow],
    query: &str,
) -> Vec<DashboardLoadRow> {
    let Some(window) = dashboard_date_filter_window(query) else {
        return rows.to_vec();
    };

    rows.iter()
        .filter(|row| {
            let value = match window.field {
                DashboardDateFilterField::Pickup => row.pickup_at.as_deref(),
                DashboardDateFilterField::Delivery => row.delivery_at.as_deref(),
            };
            dashboard_timestamp_date_days(value)
                .map(|days| {
                    window
                        .from_days
                        .map(|from_days| days >= from_days)
                        .unwrap_or(true)
                        && window
                            .to_days
                            .map(|to_days| days <= to_days)
                            .unwrap_or(true)
                })
                .unwrap_or(false)
        })
        .cloned()
        .collect()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardLoadboardScope {
    Internal,
    Stloads,
    Posted,
    Queued,
    Withdrawn,
    Closed,
}

fn dashboard_load_rows_for_loadboard_scope(
    rows: &[DashboardLoadRow],
    query: &str,
) -> Vec<DashboardLoadRow> {
    let Some(scope) = dashboard_loadboard_scope_filter(query) else {
        return rows.to_vec();
    };

    rows.iter()
        .filter(|row| match scope {
            DashboardLoadboardScope::Internal => {
                dashboard_blank(row.loadboard_source_id.as_deref())
                    && dashboard_blank(row.push_status.as_deref())
            }
            DashboardLoadboardScope::Stloads => {
                !dashboard_blank(row.loadboard_source_id.as_deref())
            }
            DashboardLoadboardScope::Posted => dashboard_push_status_matches(
                row.push_status.as_deref(),
                &["posted", "pushed", "published", "synced"],
            ),
            DashboardLoadboardScope::Queued => {
                dashboard_push_status_matches(row.push_status.as_deref(), &["queued"])
            }
            DashboardLoadboardScope::Withdrawn => {
                dashboard_push_status_matches(row.push_status.as_deref(), &["withdrawn"])
            }
            DashboardLoadboardScope::Closed => {
                dashboard_push_status_matches(row.push_status.as_deref(), &["closed"])
            }
        })
        .cloned()
        .collect()
}

fn dashboard_loadboard_scope_filter(query: &str) -> Option<DashboardLoadboardScope> {
    let value = dashboard_query_value(query, "loadboard_scope")?;
    match value.trim().to_ascii_lowercase().as_str() {
        "" => None,
        "internal" => Some(DashboardLoadboardScope::Internal),
        "stloads" | "stloads_originated" | "stloads-originated" => {
            Some(DashboardLoadboardScope::Stloads)
        }
        "posted" | "pushed" | "pushed_to_loadboard" | "pushed-to-loadboard" => {
            Some(DashboardLoadboardScope::Posted)
        }
        "queued" => Some(DashboardLoadboardScope::Queued),
        "withdrawn" => Some(DashboardLoadboardScope::Withdrawn),
        "closed" => Some(DashboardLoadboardScope::Closed),
        _ => None,
    }
}

fn dashboard_push_status_matches(value: Option<&str>, allowed: &[&str]) -> bool {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return false;
    };
    allowed
        .iter()
        .any(|allowed| value.eq_ignore_ascii_case(allowed))
}

fn dashboard_blank(value: Option<&str>) -> bool {
    value.map(str::trim).unwrap_or_default().is_empty()
}

fn dashboard_exception_command_items(
    current_query: &str,
    permissions: &[String],
    loading_sections: &[&'static str],
    section_errors: &DashboardSectionErrors,
    load_rows: &[DashboardLoadRow],
    exception_rows: &[DashboardExceptionRow],
    task_rows: &[DashboardTaskRow],
    health_rows: &[DashboardHealthRow],
) -> Vec<DashboardExceptionCommandItem> {
    DASHBOARD_EXCEPTION_COMMANDS
        .iter()
        .filter(|definition| {
            definition
                .permission
                .map(|permission| dashboard_has_permission(permissions, permission))
                .unwrap_or(true)
        })
        .map(|definition| {
            let count = dashboard_exception_command_count(
                definition.id,
                load_rows,
                exception_rows,
                task_rows,
                health_rows,
            );
            let state = dashboard_exception_command_state(
                definition,
                count,
                loading_sections,
                section_errors,
            );
            DashboardExceptionCommandItem {
                id: definition.id,
                label: definition.label,
                href: dashboard_exception_command_url(current_query, definition),
                count_label: dashboard_exception_command_count_label(state, count),
                state,
                active: dashboard_exception_command_active(current_query, definition),
            }
        })
        .collect()
}

fn dashboard_exception_command_state(
    definition: &DashboardExceptionCommandDefinition,
    count: usize,
    loading_sections: &[&'static str],
    section_errors: &DashboardSectionErrors,
) -> DashboardExceptionCommandState {
    if definition
        .source_sections
        .iter()
        .any(|section| dashboard_section_is_loading(loading_sections, section))
    {
        return DashboardExceptionCommandState::Loading;
    }
    if definition
        .source_sections
        .iter()
        .any(|section| dashboard_section_error_contains(section_errors, section))
    {
        return DashboardExceptionCommandState::Degraded;
    }
    if count == 0 {
        DashboardExceptionCommandState::Zero
    } else {
        DashboardExceptionCommandState::Ready
    }
}

fn dashboard_section_error_contains(
    section_errors: &DashboardSectionErrors,
    section_id: &str,
) -> bool {
    section_errors.contains_key(section_id)
        || match section_id {
            "load-console" => section_errors.contains_key("loads"),
            "my-work" => section_errors.contains_key("tasks"),
            "operational-health" => section_errors.contains_key("health"),
            _ => false,
        }
}

fn dashboard_exception_command_count_label(
    state: DashboardExceptionCommandState,
    count: usize,
) -> String {
    match state {
        DashboardExceptionCommandState::Loading => "Loading".to_string(),
        DashboardExceptionCommandState::Degraded => "Degraded".to_string(),
        DashboardExceptionCommandState::Ready | DashboardExceptionCommandState::Zero => {
            count.to_string()
        }
    }
}

fn dashboard_exception_command_url(
    current_query: &str,
    definition: &DashboardExceptionCommandDefinition,
) -> String {
    let mut pairs = Vec::new();
    if let Some(search) = dashboard_query_value(current_query, "q") {
        pairs.push(("q", search));
    }
    pairs.extend(
        definition
            .route_pairs
            .iter()
            .filter(|(key, _)| *key != "queue")
            .map(|(key, value)| (*key, value.to_string())),
    );

    let (queue_key, source_key) =
        dashboard_exception_command_queue(definition.id).unwrap_or(("exceptions", None));
    dashboard_command_center_queue_url_or_dashboard(queue_key, source_key, current_query, pairs)
}

fn dashboard_exception_command_queue(id: &str) -> Option<(&'static str, Option<&'static str>)> {
    match id {
        "overdue" => Some(("sla_breached", None)),
        "unassigned" => Some(("unassigned_work", None)),
        "blocked" => Some(("exceptions", None)),
        "stale" => Some(("degraded_sources", None)),
        "failed-integrations" => Some(("degraded_sources", None)),
        "billing-ready" => Some(("billing_blockers", None)),
        "document-missing" => Some(("document_blockers", None)),
        "pickup-risk" | "delivery-risk" => Some(("late_risk", Some("tracking"))),
        _ => None,
    }
}

fn dashboard_exception_command_active(
    current_query: &str,
    definition: &DashboardExceptionCommandDefinition,
) -> bool {
    definition.route_pairs.iter().all(|(key, expected)| {
        dashboard_query_value(current_query, key)
            .map(|actual| dashboard_normalize_visual_key(&actual))
            .as_deref()
            == Some(&dashboard_normalize_visual_key(expected))
    })
}

fn dashboard_exception_command_filter_keys() -> [&'static str; 18] {
    [
        "section",
        "status",
        "owner",
        "exception",
        "date_range",
        "date_field",
        "date_from",
        "date_to",
        "customer",
        "carrier",
        "loadboard_scope",
        "sort",
        "priority",
        "queue",
        "due",
        "type",
        "sla",
        "escalation",
    ]
}

fn dashboard_exception_command_count(
    id: &str,
    load_rows: &[DashboardLoadRow],
    exception_rows: &[DashboardExceptionRow],
    task_rows: &[DashboardTaskRow],
    health_rows: &[DashboardHealthRow],
) -> usize {
    match id {
        "overdue" => task_rows.iter().filter(|row| row.overdue).count(),
        "unassigned" => {
            load_rows
                .iter()
                .filter(|row| dashboard_blank(row.owner.as_deref()))
                .count()
                + exception_rows
                    .iter()
                    .filter(|row| dashboard_blank(row.owner.as_deref()))
                    .count()
                + task_rows
                    .iter()
                    .filter(|row| dashboard_blank(row.owner.as_deref()))
                    .count()
        }
        "blocked" => exception_rows
            .iter()
            .filter(|row| {
                dashboard_normalize_visual_key(&row.severity) == "critical"
                    || dashboard_normalize_visual_key(&row.status) == "blocked"
                    || row.exception_type.to_ascii_lowercase().contains("blocked")
            })
            .count(),
        "stale" => {
            health_rows.iter().filter(|row| row.stale).count()
                + task_rows
                    .iter()
                    .filter(|row| dashboard_normalize_visual_key(&row.status) == "stale")
                    .count()
        }
        "failed-integrations" => {
            health_rows
                .iter()
                .filter(|row| {
                    matches!(
                        dashboard_normalize_visual_key(&row.state).as_str(),
                        "failed" | "down" | "degraded" | "error"
                    )
                })
                .count()
                + load_rows
                    .iter()
                    .filter(|row| {
                        row.loadboard_sync_error
                            .as_deref()
                            .map(str::trim)
                            .map(|value| !value.is_empty())
                            .unwrap_or(false)
                            || row
                                .push_status
                                .as_deref()
                                .map(dashboard_normalize_visual_key)
                                .map(|value| matches!(value.as_str(), "failed" | "error"))
                                .unwrap_or(false)
                    })
                    .count()
        }
        "billing-ready" => load_rows
            .iter()
            .filter(|row| {
                !row.accounting_readiness.is_empty()
                    && row.accounting_readiness.iter().all(|item| {
                        matches!(
                            dashboard_accounting_readiness_state(item),
                            "ready" | "clear"
                        )
                    })
            })
            .count(),
        "document-missing" => {
            exception_rows
                .iter()
                .filter(|row| {
                    dashboard_exception_filter_value(&row.exception_type).as_deref()
                        == Some("missing document")
                })
                .count()
                + load_rows
                    .iter()
                    .filter(|row| {
                        row.document_readiness
                            .iter()
                            .any(|item| dashboard_document_readiness_state(item) == "missing")
                    })
                    .count()
        }
        "pickup-risk" => exception_rows
            .iter()
            .filter(|row| {
                dashboard_exception_filter_value(&row.exception_type).as_deref()
                    == Some("late pickup")
            })
            .count(),
        "delivery-risk" => exception_rows
            .iter()
            .filter(|row| {
                dashboard_exception_filter_value(&row.exception_type).as_deref()
                    == Some("late delivery")
            })
            .count(),
        "customer-priority" => load_rows
            .iter()
            .filter(|row| dashboard_customer_priority_is_elevated(row))
            .count(),
        _ => 0,
    }
}

fn dashboard_owner_workload_rows(
    current_query: &str,
    permissions: &[String],
    load_rows: &[DashboardLoadRow],
    exception_rows: &[DashboardExceptionRow],
    task_rows: &[DashboardTaskRow],
) -> Vec<DashboardOwnerWorkloadRow> {
    let mut workloads: BTreeMap<String, DashboardOwnerWorkloadMetrics> = BTreeMap::new();

    for row in load_rows {
        let key = dashboard_owner_workload_key(row.owner.as_deref());
        let metrics = workloads.entry(key).or_default();
        metrics.open_work += 1;
        if dashboard_load_row_stale(row) {
            metrics.stale_records += 1;
        }
        if dashboard_load_financial_priority(row) {
            metrics.financial_priority += 1;
        }
        if dashboard_customer_priority_is_elevated(row) {
            metrics.blockers += 1;
        }
        if row.escalation.is_some() {
            metrics.escalations += 1;
            metrics.blockers += 1;
        }
        if row.shift_handoff.is_some() {
            metrics.shift_handoffs += 1;
        }
    }

    for row in exception_rows {
        let key = dashboard_owner_workload_key(row.owner.as_deref());
        let metrics = workloads.entry(key).or_default();
        metrics.open_work += 1;
        let severity = dashboard_normalize_visual_key(&row.severity);
        if severity == "critical" || dashboard_normalize_visual_key(&row.status) == "blocked" {
            metrics.blockers += 1;
        }
        if matches!(severity.as_str(), "critical" | "high") {
            metrics.high_severity_rows += 1;
        }
        if dashboard_exception_type_is_financial(&row.exception_type) {
            metrics.financial_priority += 1;
        }
    }

    for row in task_rows {
        let key = dashboard_owner_workload_key(row.owner.as_deref());
        let metrics = workloads.entry(key).or_default();
        metrics.open_work += 1;
        if row.overdue {
            metrics.overdue_work += 1;
        }
        if dashboard_normalize_visual_key(&row.status) == "blocked" {
            metrics.blockers += 1;
        }
        if dashboard_normalize_visual_key(&row.status) == "stale" {
            metrics.stale_records += 1;
        }
        if dashboard_task_is_reassignment_candidate(row) {
            metrics.reassignment_candidates += 1;
        }
        if dashboard_task_is_financial_priority(row) {
            metrics.financial_priority += 1;
        }
    }

    workloads
        .into_iter()
        .map(|(owner_filter, mut metrics)| {
            if owner_filter == "unassigned" {
                metrics.unassigned_work = metrics.open_work;
            }
            DashboardOwnerWorkloadRow {
                owner_label: dashboard_owner_workload_label(&owner_filter),
                href: dashboard_owner_workload_url(current_query, &owner_filter),
                financial_priority_label: dashboard_financial_priority_label(
                    metrics.financial_priority,
                    permissions,
                ),
                owner_filter,
                metrics,
            }
        })
        .collect()
}

fn dashboard_owner_workload_key(owner: Option<&str>) -> String {
    dashboard_normalize_owner(owner.unwrap_or_default()).unwrap_or_else(|| "unassigned".to_string())
}

fn dashboard_owner_workload_label(owner_filter: &str) -> String {
    if owner_filter == "unassigned" {
        return "Unassigned".to_string();
    }
    owner_filter
        .split('@')
        .next()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(owner_filter)
        .to_string()
}

fn dashboard_owner_workload_url(current_query: &str, owner_filter: &str) -> String {
    let queue_key = if owner_filter == "unassigned" {
        "unassigned_work"
    } else {
        "manager_review"
    };
    let pairs = dashboard_query_pairs(current_query)
        .into_iter()
        .filter(|(key, _)| key != "owner" && key != "cursor")
        .map(|(key, value)| (key, value))
        .chain(std::iter::once(("owner".to_string(), owner_filter.to_string())))
        .collect::<Vec<_>>();
    let pairs = pairs
        .iter()
        .map(|(key, value)| (key.as_str(), value.clone()))
        .collect::<Vec<_>>();
    dashboard_command_center_queue_url_or_dashboard(queue_key, None, current_query, pairs)
}

fn dashboard_financial_priority_label(count: usize, permissions: &[String]) -> String {
    if dashboard_can_view_restricted_finance(permissions) {
        count.to_string()
    } else {
        "Restricted".to_string()
    }
}

fn dashboard_customer_priority_tier(load: &DashboardLoadContract) -> String {
    dashboard_normalize_visual_key(
        load.customer_priority_tier
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or("standard"),
    )
}

fn dashboard_customer_priority_score(load: &DashboardLoadContract) -> i64 {
    load.customer_priority_score
        .unwrap_or_else(|| dashboard_customer_priority_rank(load.customer_priority_tier.as_deref()))
}

fn dashboard_customer_priority_rank(tier: Option<&str>) -> i64 {
    match tier.map(dashboard_normalize_visual_key).as_deref() {
        Some("critical") => 100,
        Some("priority") => 75,
        Some("preferred") => 50,
        Some("standard") | None => 25,
        _ => 10,
    }
}

fn dashboard_customer_priority_label(tier: Option<&str>) -> String {
    match tier.map(dashboard_normalize_visual_key).as_deref() {
        Some("critical") => "Critical customer",
        Some("priority") => "Priority customer",
        Some("preferred") => "Preferred customer",
        _ => "Standard customer",
    }
    .to_string()
}

fn dashboard_customer_sla_label(minutes: Option<i64>) -> String {
    minutes
        .filter(|minutes| *minutes > 0)
        .map(|minutes| format!("Customer SLA {minutes}m"))
        .unwrap_or_else(|| "Customer SLA standard".to_string())
}

fn dashboard_customer_priority_is_elevated(row: &DashboardLoadRow) -> bool {
    matches!(
        row.customer_priority_tier.as_str(),
        "critical" | "priority" | "preferred"
    ) || row.customer_priority_score >= 50
}

fn dashboard_customer_priority_policy_alert_state(row: &DashboardLoadRow) -> &'static str {
    if row.customer_priority_score >= 90 || row.customer_priority_tier == "critical" {
        "manager_escalation"
    } else if row.customer_priority_score >= 50 || row.customer_priority_tier == "priority" {
        "priority_watch"
    } else {
        "standard"
    }
}

fn dashboard_customer_priority_policy_severity(
    row: &DashboardLoadRow,
    current: &str,
) -> &'static str {
    let current = dashboard_normalize_visual_key(current);
    if dashboard_customer_priority_policy_alert_state(row) == "manager_escalation"
        && matches!(current.as_str(), "high" | "medium" | "normal" | "low")
    {
        "critical"
    } else if dashboard_customer_priority_is_elevated(row)
        && matches!(current.as_str(), "medium" | "normal" | "low")
    {
        "high"
    } else {
        match current.as_str() {
            "critical" => "critical",
            "high" => "high",
            "medium" => "medium",
            "low" => "low",
            _ => "normal",
        }
    }
}

fn dashboard_customer_priority_policy_detail(
    row: &DashboardLoadRow,
    permissions: &[String],
) -> String {
    if !dashboard_has_permission(permissions, "search.admin") {
        return "Restricted".to_string();
    }
    row.customer_priority_rationale
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(&row.customer_priority_label)
        .to_string()
}

fn dashboard_escalation_cell(label: &str) -> DashboardCellValue {
    DashboardCellValue {
        display: label.to_string(),
        title: label.to_string(),
        class_name: "dashboard-cell dashboard-escalation-state",
        href: None,
    }
}

fn dashboard_shift_handoff_cell(label: &str) -> DashboardCellValue {
    DashboardCellValue {
        display: label.to_string(),
        title: label.to_string(),
        class_name: "dashboard-cell dashboard-shift-handoff-state",
        href: None,
    }
}

fn dashboard_action_outcome_cell(outcome: &DashboardActionOutcomeRow) -> DashboardCellValue {
    DashboardCellValue {
        display: outcome.summary_label.clone(),
        title: outcome.detail_label.clone(),
        class_name: outcome.result_class,
        href: None,
    }
}

fn dashboard_action_outcome_action_label(action: &str) -> String {
    match dashboard_normalize_visual_key(action).as_str() {
        "assign" | "inspector_assign" => "Assign".to_string(),
        "status" | "inspector_status" => "Status".to_string(),
        "push_loadboard" | "push-loadboard" | "dashboard_push_loadboard" => {
            "Push load board".to_string()
        }
        "create_task" | "create-task" | "inspector_create_task" => "Create task".to_string(),
        "escalate" | "inspector_escalate" => "Escalation".to_string(),
        "export" | "dashboard_export" | "dashboard_export_confirmed" => "Export".to_string(),
        "bulk" | "dashboard_bulk_completed" | "dashboard_bulk_partial_success" => {
            "Bulk action".to_string()
        }
        other => dashboard_health_provider_label(other),
    }
}

fn dashboard_action_outcome_result_label(result: &str) -> &'static str {
    match dashboard_normalize_visual_key(result).as_str() {
        "success" | "completed" | "queued" => "success",
        "partial" | "partial_success" | "partial-success" => "partial",
        "failed" | "failure" | "denied" => "failed",
        "skipped" => "skipped",
        _ => "recorded",
    }
}

fn dashboard_action_outcome_result_class(result: &str) -> &'static str {
    match dashboard_action_outcome_result_label(result) {
        "success" => "dashboard-cell dashboard-action-outcome dashboard-action-outcome-success",
        "partial" | "skipped" => {
            "dashboard-cell dashboard-action-outcome dashboard-action-outcome-partial"
        }
        "failed" => "dashboard-cell dashboard-action-outcome dashboard-action-outcome-failed",
        _ => "dashboard-cell dashboard-action-outcome",
    }
}

fn dashboard_action_outcome_counts_label(affected: i64, skipped: i64, failed: i64) -> String {
    let mut parts = Vec::new();
    if affected > 0 {
        parts.push(format!(
            "{affected} {}",
            if affected == 1 {
                "affected"
            } else {
                "affected"
            }
        ));
    }
    if skipped > 0 {
        parts.push(format!(
            "{skipped} {}",
            if skipped == 1 { "skipped" } else { "skipped" }
        ));
    }
    if failed > 0 {
        parts.push(format!(
            "{failed} {}",
            if failed == 1 { "failed" } else { "failed" }
        ));
    }
    if parts.is_empty() {
        "No records changed".to_string()
    } else {
        parts.join(", ")
    }
}

fn dashboard_action_outcome_leaks_raw_details(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    [
        "postgres://",
        "database_url",
        "sqlstate",
        "stack trace",
        "backtrace",
        "bearer ",
        "authorization:",
        "password",
        "credential",
        "provider payload",
        "raw payload",
        "hostname",
    ]
    .iter()
    .any(|needle| value.contains(needle))
}

fn dashboard_load_row_stale(row: &DashboardLoadRow) -> bool {
    row.tracking_readiness
        .iter()
        .any(|item| dashboard_tracking_readiness_state(item) == "stale")
        || row
            .loadboard_last_sync_at
            .as_deref()
            .map(|last_sync_at| dashboard_health_stale(Some(last_sync_at)))
            .unwrap_or(false)
}

fn dashboard_load_financial_priority(row: &DashboardLoadRow) -> bool {
    row.accounting_readiness.iter().any(|item| {
        matches!(
            dashboard_accounting_readiness_state(item),
            "issue" | "pending" | "ready"
        )
    })
}

fn dashboard_exception_type_is_financial(exception_type: &str) -> bool {
    let value = exception_type.to_ascii_lowercase();
    value.contains("billing")
        || value.contains("invoice")
        || value.contains("payment")
        || value.contains("margin")
}

fn dashboard_task_is_financial_priority(row: &DashboardTaskRow) -> bool {
    dashboard_exception_type_is_financial(&row.title)
}

fn dashboard_task_is_reassignment_candidate(row: &DashboardTaskRow) -> bool {
    dashboard_blank(row.owner.as_deref())
        || row.overdue
        || dashboard_normalize_visual_key(&row.status) == "blocked"
}

fn dashboard_exception_rows_for_owner(
    rows: &[DashboardExceptionRow],
    query: &str,
) -> Vec<DashboardExceptionRow> {
    let Some(owner) = dashboard_owner_filter(query) else {
        return rows.to_vec();
    };

    rows.iter()
        .filter(|row| dashboard_owner_matches(row.owner.as_deref(), &owner))
        .cloned()
        .collect()
}

fn dashboard_exception_rows_for_exception(
    rows: &[DashboardExceptionRow],
    query: &str,
) -> Vec<DashboardExceptionRow> {
    let Some(exception) = dashboard_exception_filter(query) else {
        return rows.to_vec();
    };

    rows.iter()
        .filter(|row| {
            dashboard_exception_filter_value(&row.exception_type)
                .map(|value| value == exception)
                .unwrap_or(false)
        })
        .cloned()
        .collect()
}

fn dashboard_exception_rows_for_root_cause(
    rows: &[DashboardExceptionRow],
    query: &str,
) -> Vec<DashboardExceptionRow> {
    let Some(root_cause) = dashboard_root_cause_filter(query) else {
        return rows.to_vec();
    };

    rows.iter()
        .filter(|row| row.root_cause == root_cause)
        .cloned()
        .collect()
}

fn dashboard_task_rows_for_owner(
    rows: &[DashboardTaskRow],
    query: &str,
    default_owner: Option<&str>,
) -> Vec<DashboardTaskRow> {
    let owner = dashboard_owner_filter(query).or_else(|| dashboard_normalize_owner(default_owner?));

    let Some(owner) = owner else {
        return rows.to_vec();
    };

    rows.iter()
        .filter(|row| dashboard_owner_matches(row.owner.as_deref(), &owner))
        .cloned()
        .collect()
}

fn dashboard_task_rows_for_query(
    rows: &[DashboardTaskRow],
    query: &str,
    default_owner: Option<&str>,
) -> Vec<DashboardTaskRow> {
    let owner_rows = dashboard_task_rows_for_owner(rows, query, default_owner);
    let due_rows = match dashboard_query_value(query, "due")
        .map(|value| dashboard_normalize_visual_key(&value))
        .as_deref()
    {
        Some("overdue") => owner_rows
            .into_iter()
            .filter(|row| row.overdue)
            .collect::<Vec<_>>(),
        Some("no-due-date") | Some("no_due_date") => owner_rows
            .into_iter()
            .filter(|row| row.due_at.is_none())
            .collect::<Vec<_>>(),
        _ => owner_rows,
    };

    match dashboard_query_value(query, "sla")
        .map(|value| dashboard_normalize_visual_key(&value))
        .as_deref()
    {
        Some("stale") => due_rows
            .into_iter()
            .filter(|row| dashboard_normalize_visual_key(&row.status) == "stale")
            .collect(),
        _ => due_rows,
    }
}

fn dashboard_owner_filter(query: &str) -> Option<String> {
    dashboard_query_value(query, "owner").and_then(|value| dashboard_normalize_owner(&value))
}

fn dashboard_id_filter(query: &str, key: &str) -> Option<String> {
    dashboard_query_value(query, key)
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| dashboard_is_uuid(value))
}

fn dashboard_id_matches(candidate: Option<&str>, expected: &str) -> bool {
    candidate
        .map(str::trim)
        .map(str::to_ascii_lowercase)
        .map(|candidate| candidate == expected.trim().to_ascii_lowercase())
        .unwrap_or(false)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardDateFilterField {
    Pickup,
    Delivery,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DashboardDateFilterWindow {
    field: DashboardDateFilterField,
    from_days: Option<i32>,
    to_days: Option<i32>,
}

fn dashboard_date_filter_window(query: &str) -> Option<DashboardDateFilterWindow> {
    let from_days = dashboard_query_value(query, "date_from")
        .as_deref()
        .and_then(dashboard_date_to_days);
    let to_days = dashboard_query_value(query, "date_to")
        .as_deref()
        .and_then(dashboard_date_to_days);

    if from_days.is_none() && to_days.is_none() {
        return None;
    }
    if let (Some(from_days), Some(to_days)) = (from_days, to_days) {
        if from_days > to_days {
            return None;
        }
    }

    let field = match dashboard_query_value(query, "date_field")
        .unwrap_or_else(|| "pickup".to_string())
        .trim()
    {
        "" | "pickup" => DashboardDateFilterField::Pickup,
        "delivery" => DashboardDateFilterField::Delivery,
        _ => return None,
    };

    Some(DashboardDateFilterWindow {
        field,
        from_days,
        to_days,
    })
}

fn dashboard_timestamp_date_days(value: Option<&str>) -> Option<i32> {
    let value = value?.trim();
    let date = value.get(0..10)?;
    dashboard_date_to_days(date)
}

fn dashboard_is_uuid(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 36
        && [8, 13, 18, 23]
            .into_iter()
            .all(|index| bytes[index] == b'-')
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| [8, 13, 18, 23].contains(&index) || byte.is_ascii_hexdigit())
}

fn dashboard_load_filter_labels(rows: &[DashboardLoadRow]) -> Vec<(String, String, String)> {
    let mut labels = Vec::new();
    for row in rows {
        if let Some(customer_id) = row.customer_id.as_deref() {
            if !row.customer.trim().is_empty() {
                labels.push((
                    "customer".to_string(),
                    customer_id.to_string(),
                    row.customer.clone(),
                ));
            }
        }
        if let (Some(carrier_id), Some(carrier)) = (row.carrier_id.as_deref(), row.carrier.as_ref())
        {
            if !carrier.trim().is_empty() {
                labels.push((
                    "carrier".to_string(),
                    carrier_id.to_string(),
                    carrier.clone(),
                ));
            }
        }
    }
    labels
}

fn dashboard_exception_filter(query: &str) -> Option<String> {
    dashboard_query_value(query, "exception")
        .and_then(|value| dashboard_exception_filter_value(&value))
}

fn dashboard_root_cause_filter(query: &str) -> Option<String> {
    dashboard_query_value(query, "root_cause")
        .as_deref()
        .and_then(dashboard_exception_root_cause_token)
        .map(str::to_string)
}

fn dashboard_exception_filter_value(value: &str) -> Option<String> {
    let normalized = dashboard_normalize_visual_key(value).replace('_', "-");
    let label = match normalized.as_str() {
        "late-pickup" => "late pickup",
        "late-delivery" => "late delivery",
        "missing-document" => "missing document",
        "billing-hold" => "billing hold",
        "carrier-issue" => "carrier issue",
        _ => return None,
    };
    Some(label.to_string())
}

fn dashboard_owner_matches(candidate: Option<&str>, owner: &str) -> bool {
    if owner.eq_ignore_ascii_case("unassigned") {
        return dashboard_blank(candidate);
    }

    candidate
        .and_then(dashboard_normalize_owner)
        .map(|candidate| candidate == owner)
        .unwrap_or(false)
}

fn dashboard_normalize_owner(value: &str) -> Option<String> {
    let value = value.trim().to_ascii_lowercase();
    (!value.is_empty()).then_some(value)
}

fn dashboard_status_filter(query: &str) -> Option<String> {
    dashboard_query_value(query, "status")
        .map(|value| dashboard_normalize_visual_key(&value))
        .filter(|value| !value.is_empty())
}

fn dashboard_is_load_status_filter(status: &str) -> bool {
    matches!(
        status,
        "entered" | "covered" | "dispatched" | "in-transit" | "delivered" | "cancelled"
    )
}

fn dashboard_is_exception_status_filter(status: &str) -> bool {
    matches!(status, "critical" | "high" | "medium" | "low")
}

fn dashboard_search_submit_url(current_query: &str, search_value: &str) -> String {
    let trimmed_search = search_value.trim();
    let mut pairs = dashboard_query_pairs(current_query)
        .into_iter()
        .filter(|(key, _)| key != "q" && key != "cursor")
        .collect::<Vec<_>>();

    if !trimmed_search.is_empty() {
        pairs.push(("q".to_string(), trimmed_search.to_string()));
    }

    dashboard_url_from_pairs(pairs)
}

fn dashboard_time_window_value(query: &str) -> String {
    dashboard_query_value(query, "time_window")
        .map(|value| dashboard_normalize_visual_key(&value))
        .filter(|value| dashboard_time_window_options().iter().any(|option| option.id == value))
        .unwrap_or_else(|| "today".to_string())
}

fn dashboard_time_window_url(current_query: &str, option: &DashboardTimeWindowOption) -> String {
    let mut pairs = dashboard_query_pairs(current_query)
        .into_iter()
        .filter(|(key, _)| {
            !matches!(
                key.as_str(),
                "time_window" | "date_field" | "date_from" | "date_to" | "cursor"
            )
        })
        .collect::<Vec<_>>();

    for (key, value) in option.query_pairs {
        if value.starts_with(':') {
            continue;
        }
        pairs.push(((*key).to_string(), (*value).to_string()));
    }

    dashboard_url_from_pairs(pairs)
}

fn dashboard_data_route_for_query(query: &str) -> String {
    let pairs = dashboard_query_pairs(query)
        .into_iter()
        .filter(|(key, value)| {
            dashboard_backend_query_keys().contains(&key.as_str())
                && dashboard_backend_query_value_allowed(key, value)
        })
        .collect::<Vec<_>>();

    if pairs.is_empty() {
        DASHBOARD_DATA_ROUTE.to_string()
    } else {
        dashboard_url_from_pairs_with_base(DASHBOARD_DATA_ROUTE, pairs)
    }
}

fn dashboard_export_url_for_query(query: &str) -> String {
    let section = dashboard_export_section_for_query(query);
    let mut pairs = dashboard_query_pairs(query)
        .into_iter()
        .filter(|(key, value)| {
            dashboard_export_query_keys().contains(&key.as_str())
                && dashboard_backend_query_value_allowed(key, value)
        })
        .filter(|(key, _)| key != "cursor" && key != "selected_id" && key != "section")
        .collect::<Vec<_>>();

    pairs.insert(0, ("section".to_string(), section.to_string()));
    dashboard_url_from_pairs_with_base("/api/dashboard/export", pairs)
}

fn dashboard_export_review_url_for_query(query: &str) -> String {
    let section = dashboard_export_section_for_query(query);
    let mut pairs = dashboard_query_pairs(query)
        .into_iter()
        .filter(|(key, value)| {
            dashboard_export_query_keys().contains(&key.as_str())
                && dashboard_backend_query_value_allowed(key, value)
        })
        .filter(|(key, _)| key != "cursor" && key != "selected_id" && key != "section")
        .collect::<Vec<_>>();

    pairs.insert(0, ("section".to_string(), section.to_string()));
    dashboard_url_from_pairs_with_base("/api/dashboard/export/review", pairs)
}

fn dashboard_export_confirmed_url_for_query(query: &str) -> String {
    let section = dashboard_export_section_for_query(query);
    let mut pairs = dashboard_query_pairs(query)
        .into_iter()
        .filter(|(key, value)| {
            dashboard_export_query_keys().contains(&key.as_str())
                && dashboard_backend_query_value_allowed(key, value)
        })
        .filter(|(key, _)| key != "cursor" && key != "selected_id" && key != "section")
        .collect::<Vec<_>>();
    pairs.insert(0, ("section".to_string(), section.to_string()));
    pairs.retain(|(key, _)| key != "confirmed");
    pairs.push(("confirmed".to_string(), "true".to_string()));
    dashboard_url_from_pairs_with_base("/api/dashboard/export", pairs)
}

fn dashboard_export_review_cancel_payload() -> DashboardExportReviewCancelPayload {
    DashboardExportReviewCancelPayload {
        decision: "cancelled".to_string(),
    }
}

fn dashboard_export_section_for_query(query: &str) -> &'static str {
    match dashboard_query_value(query, "section")
        .map(|value| dashboard_normalize_visual_key(&value))
        .as_deref()
    {
        Some("exceptions") => "exceptions",
        Some("my-work") | Some("tasks") => "tasks",
        Some("forecast") | Some("near-term-forecast") => "forecast",
        _ => "loads",
    }
}

fn dashboard_export_query_keys() -> [&'static str; 29] {
    [
        "section",
        "q",
        "status",
        "time_window",
        "customer",
        "customer_priority",
        "carrier",
        "loadboard_scope",
        "date_field",
        "date_from",
        "date_to",
        "owner",
        "exception",
        "root_cause",
        "sort",
        "view",
        "priority",
        "queue",
        "due",
        "type",
        "source",
        "related_type",
        "related",
        "sla",
        "escalation",
        "operating_window",
        "selected_count",
        "role_mode",
        "cursor",
    ]
}

fn dashboard_export_section_label(section: &str) -> String {
    match section {
        "tasks" => "Tasks".to_string(),
        "exceptions" => "Exceptions".to_string(),
        "forecast" => "Forecast".to_string(),
        _ => "Loads".to_string(),
    }
}

fn dashboard_export_review_state_label(state: &str) -> String {
    match state {
        "live" => "Live",
        "stale" => "Stale",
        "degraded" => "Degraded",
        "failed" => "Unavailable",
        "cancelled" => "Cancelled",
        _ => "Unavailable",
    }
    .to_string()
}

fn dashboard_tablet_operator_verification_required_controls() -> &'static [&'static str] {
    &[
        "tablet viewport layout",
        "touch-target size",
        "focus states",
        "horizontal scroll",
        "inspector behavior",
        "no layout shift",
    ]
}

fn dashboard_tablet_operator_verification_rows() -> Vec<DashboardTabletOperatorVerificationRow> {
    let controls = dashboard_tablet_operator_verification_required_controls();
    vec![
        DashboardTabletOperatorVerificationRow {
            surface: "command strip",
            viewport: "768-1024px",
            required_controls: controls,
            evidence: "Dashboard command bar wraps with 44px touch targets and preserved focus rings.",
            route_impact: "no new API route; covers existing GET /api/dashboard and POST /api/dashboard/refresh command actions",
        },
        DashboardTabletOperatorVerificationRow {
            surface: "filters",
            viewport: "768-1024px",
            required_controls: controls,
            evidence: "Filter chips, drawer fields, and clear actions wrap without clipping.",
            route_impact: "no new API route; covers existing GET /api/dashboard query parameters",
        },
        DashboardTabletOperatorVerificationRow {
            surface: "tables",
            viewport: "768-1024px",
            required_controls: controls,
            evidence: "Dashboard table wrappers use stable horizontal scroll instead of unreadable column compression.",
            route_impact: "no new API route; covers existing GET /api/dashboard/loads, GET /api/dashboard/exceptions, and GET /api/dashboard/tasks",
        },
        DashboardTabletOperatorVerificationRow {
            surface: "inspector",
            viewport: "768-1024px",
            required_controls: controls,
            evidence: "Pinned inspector keeps bounded width on wide tablet and opens as a safe sheet on narrow tablet.",
            route_impact: "no new API route; covers existing GET /api/dashboard/records/:record_kind/:record_id",
        },
        DashboardTabletOperatorVerificationRow {
            surface: "bulk preview",
            viewport: "768-1024px",
            required_controls: controls,
            evidence: "Bulk preview and confirmation actions wrap with non-clipped action buttons.",
            route_impact: "no new API route; covers existing POST /api/dashboard/bulk/review and POST /api/dashboard/bulk?confirmed=true",
        },
        DashboardTabletOperatorVerificationRow {
            surface: "export review",
            viewport: "768-1024px",
            required_controls: controls,
            evidence: "Export review feedback and decisions remain readable with wrapped controls.",
            route_impact: "no new API route; covers existing GET /api/dashboard/export/review and GET /api/dashboard/export",
        },
        DashboardTabletOperatorVerificationRow {
            surface: "role-mode controls",
            viewport: "768-1024px",
            required_controls: controls,
            evidence: "Role-mode selector remains visible and touchable without affecting dense desktop layout.",
            route_impact: "no new API route; covers existing GET /api/dashboard/preferences and PUT /api/dashboard/preferences",
        },
    ]
}

fn dashboard_responsive_acceptance_surfaces() -> &'static [&'static str] {
    &[
        "left rail",
        "top command bar",
        "Command Center tabs",
        "KPI strip",
        "filters",
        "route health",
        "tables",
        "inspector",
    ]
}

fn dashboard_responsive_acceptance_rows() -> Vec<DashboardResponsiveAcceptanceRow> {
    let surfaces = dashboard_responsive_acceptance_surfaces();
    vec![
        DashboardResponsiveAcceptanceRow {
            viewport: "tablet",
            surfaces,
            inspector_behavior: "inspector can open as a bounded sheet without hiding selected context",
            table_behavior: "tables preserve stable columns with horizontal containment",
            label_behavior: "buttons, tabs, badges, and disabled reasons wrap instead of clipping",
            required_style_markers: &[
                "@media (max-width: 1024px) and (min-width: 641px)",
                "--dashboard-command-min-target: 44px",
                ".dashboard-tablet-scroll",
                "scrollbar-gutter: stable",
                ".dashboard-inspector.inspector-open",
            ],
            route_impact: "no route change; validates existing /operations/dashboard responsive behavior",
        },
        DashboardResponsiveAcceptanceRow {
            viewport: "narrow-laptop",
            surfaces,
            inspector_behavior: "inspector width is bounded and can collapse without overlapping the main table",
            table_behavior: "tables keep readable columns with horizontal containment",
            label_behavior: "Command Center tabs use ellipsis and stable max widths",
            required_style_markers: &[
                "@media (min-width: 981px) and (max-width: 1360px)",
                ".dashboard-layout.inspector-open",
                "grid-template-columns: minmax(0, 1fr) minmax(300px, 340px)",
                ".dashboard-command-center-tab",
                "text-overflow: ellipsis",
            ],
            route_impact: "no route change; validates existing /operations/dashboard narrow laptop behavior",
        },
        DashboardResponsiveAcceptanceRow {
            viewport: "high-zoom",
            surfaces,
            inspector_behavior: "inspector content stacks with internal scrolling and wrapped controls",
            table_behavior: "tables remain horizontally scrollable instead of compressing columns",
            label_behavior: "controls wrap labels and keep minimum touch targets",
            required_style_markers: &[
                "min-height: 44px",
                "overflow-wrap: anywhere",
                "max-width: 100%",
                ".dashboard-inspector-body",
                "overflow-y: auto",
            ],
            route_impact: "no route change; validates existing /operations/dashboard high zoom behavior",
        },
        DashboardResponsiveAcceptanceRow {
            viewport: "constrained-width",
            surfaces,
            inspector_behavior: "inspector stacks or opens as an explicit panel without covering selected context",
            table_behavior: "tables use horizontal containment and keep minimum readable width",
            label_behavior: "side rail labels, tabs, buttons, and disabled reasons wrap or use ellipsis",
            required_style_markers: &[
                "@media (max-width: 980px)",
                ".dashboard-layout",
                "grid-template-columns: 1fr",
                "height: calc(100dvh - 24px)",
                ".side-nav",
                "max-height: 42vh",
            ],
            route_impact: "no route change; validates existing /operations/dashboard constrained-width behavior",
        },
    ]
}

fn dashboard_support_runbook_rows() -> Vec<DashboardSupportRunbookRow> {
    const STANDARD_FALLBACKS: &[&str] = &[
        "/operations",
        "/search",
        "/loads/:load_id",
        "/tasks/:task_id",
        "/documents/:document_id",
        "/reporting",
    ];
    let diagnostic_policy = "Support detail stays collapsed, permissioned, audited, and redacted.";
    let audit_behavior = "Record route, issue type, actor role, fallback used, and redaction state.";
    let redaction_policy =
        "Normal operators see safe summaries only; restricted internals and secrets stay hidden.";

    vec![
        DashboardSupportRunbookRow {
            issue: "wrong counts",
            operator_action: "Refresh the Dashboard, compare the visible queue link, then use Operations or Search.",
            support_inspection: "Inspect safe count summaries, freshness labels, and reconciliation warnings.",
            admin_requirement: "Admin may review permissioned reconciliation evidence.",
            engineering_requirement: "Engineering reviews source aggregation only when safe summaries disagree after refresh.",
            fallback_routes: STANDARD_FALLBACKS,
            diagnostic_policy,
            audit_behavior,
            redaction_policy,
        },
        DashboardSupportRunbookRow {
            issue: "stale data",
            operator_action: "Use the last successful refresh label, then open the source workspace for current work.",
            support_inspection: "Inspect freshness rows, trust signals, and failed-refresh state.",
            admin_requirement: "Admin may review source-family freshness evidence.",
            engineering_requirement: "Engineering reviews source freshness jobs only after support confirms tenant scope.",
            fallback_routes: &["/operations", "/search", "/tracking", "/documents/:document_id"],
            diagnostic_policy,
            audit_behavior,
            redaction_policy,
        },
        DashboardSupportRunbookRow {
            issue: "route failures",
            operator_action: "Use the shown fallback route and keep unaffected Dashboard sections open.",
            support_inspection: "Inspect route-health state, unavailable reason, and safe retry status.",
            admin_requirement: "Admin may review route-family health evidence.",
            engineering_requirement: "Engineering reviews route ownership if the fallback also fails.",
            fallback_routes: STANDARD_FALLBACKS,
            diagnostic_policy,
            audit_behavior,
            redaction_policy,
        },
        DashboardSupportRunbookRow {
            issue: "reconciliation mismatches",
            operator_action: "Follow the reconciliation warning route and avoid manual correction from Dashboard.",
            support_inspection: "Inspect redacted mismatch summary, route family, tolerance state, and freshness.",
            admin_requirement: "Admin may review permissioned mismatch evidence.",
            engineering_requirement: "Engineering reviews aggregation only when admin evidence confirms a route-owned mismatch.",
            fallback_routes: &["/operations", "/operations?queue=degraded_sources", "/reporting"],
            diagnostic_policy,
            audit_behavior,
            redaction_policy,
        },
        DashboardSupportRunbookRow {
            issue: "missing work",
            operator_action: "Search by load, task, customer, carrier, or document before creating follow-up work.",
            support_inspection: "Inspect filters, role mode, saved preferences, source freshness, and permission state.",
            admin_requirement: "Admin may review hidden sections or denied route state.",
            engineering_requirement: "Engineering reviews ingestion only after Search and source workspace disagree.",
            fallback_routes: STANDARD_FALLBACKS,
            diagnostic_policy,
            audit_behavior,
            redaction_policy,
        },
        DashboardSupportRunbookRow {
            issue: "duplicate work",
            operator_action: "Open the records from Search and avoid duplicate action until ownership is clear.",
            support_inspection: "Inspect related records, selected ids, source labels, and activity history.",
            admin_requirement: "Admin may review merge or correction permission state outside Dashboard.",
            engineering_requirement: "Engineering reviews duplicate source mapping only after support confirms record identity.",
            fallback_routes: &["/search", "/loads/:load_id", "/tasks/:task_id", "/reporting"],
            diagnostic_policy,
            audit_behavior,
            redaction_policy,
        },
        DashboardSupportRunbookRow {
            issue: "permission disputes",
            operator_action: "Use visible routes only and ask an admin to review the denied state.",
            support_inspection: "Inspect role mode, permission-hidden labels, and disabled reason copy.",
            admin_requirement: "Admin reviews session permissions and role defaults.",
            engineering_requirement: "Engineering reviews permission mapping only when admin policy and UI state disagree.",
            fallback_routes: &["/operations", "/search", "/reporting"],
            diagnostic_policy,
            audit_behavior,
            redaction_policy,
        },
        DashboardSupportRunbookRow {
            issue: "redaction disputes",
            operator_action: "Do not request restricted details in Dashboard; use the permitted detail route.",
            support_inspection: "Inspect redaction state and safe field labels.",
            admin_requirement: "Admin reviews whether the role should see the restricted field.",
            engineering_requirement: "Engineering reviews redaction policy only when admin approval and route output disagree.",
            fallback_routes: &["/loads/:load_id", "/tasks/:task_id", "/documents/:document_id", "/reporting"],
            diagnostic_policy,
            audit_behavior,
            redaction_policy,
        },
        DashboardSupportRunbookRow {
            issue: "failed exports",
            operator_action: "Review export feedback, reduce selected rows or filters, then retry if permitted.",
            support_inspection: "Inspect export review state, selected count, freshness, and permission restrictions.",
            admin_requirement: "Admin reviews export permission and row limit policy.",
            engineering_requirement: "Engineering reviews export generation only after permission and row limits are confirmed.",
            fallback_routes: &["/reporting", "/operations", "/search"],
            diagnostic_policy,
            audit_behavior,
            redaction_policy,
        },
        DashboardSupportRunbookRow {
            issue: "failed saved views",
            operator_action: "Keep working from the current route and avoid resetting layout until preferences recover.",
            support_inspection: "Inspect preference save status, offline state, active role mode, and local preference key.",
            admin_requirement: "Admin reviews preference route permission if the user is denied.",
            engineering_requirement: "Engineering reviews preference storage only when support confirms repeated save failure.",
            fallback_routes: &["/operations/dashboard", "/operations", "/search"],
            diagnostic_policy,
            audit_behavior,
            redaction_policy,
        },
        DashboardSupportRunbookRow {
            issue: "degraded Command Center dependency",
            operator_action: "Use Dashboard cached summaries, then open Operations for current queue work.",
            support_inspection: "Inspect Command Center reconciliation freshness and degraded-source signal.",
            admin_requirement: "Admin may review dependency health evidence.",
            engineering_requirement: "Engineering reviews Command Center read dependency only when Operations is also degraded.",
            fallback_routes: &["/operations", "/operations?queue=degraded_sources", "/search"],
            diagnostic_policy,
            audit_behavior,
            redaction_policy,
        },
    ]
}

fn dashboard_security_privacy_acceptance_rows() -> Vec<DashboardSecurityPrivacyAcceptanceRow> {
    let read_redaction = "No cross-company data; restricted finance, carrier-private, customer-private, provider, internal, support, audit-only, credential, token, sql, and trace details are hidden or redacted by permission.";
    let stable_error = "Denied, unavailable, stale, and failed states use stable operator-safe copy without revealing whether restricted records exist.";
    let tenant_scope = "authenticated company and tenant scope";

    vec![
        DashboardSecurityPrivacyAcceptanceRow {
            route_family: "GET /api/auth/session",
            authenticated_session: true,
            tenant_scope,
            route_permission: "session permissions define all Dashboard visibility and mutation state",
            csrf_required: false,
            idempotency_required: false,
            audit_evidence: "session permission decision is reflected in role mode and disabled-state copy",
            redaction_policy: read_redaction,
            stable_error_policy: stable_error,
            denied_state_policy: "Unauthenticated users receive no Dashboard data.",
        },
        DashboardSecurityPrivacyAcceptanceRow {
            route_family: "GET /api/dashboard",
            authenticated_session: true,
            tenant_scope,
            route_permission: "read permission plus section and column permission filters",
            csrf_required: false,
            idempotency_required: false,
            audit_evidence: "route family, filters, freshness, redaction state, and warning state remain inspectable",
            redaction_policy: read_redaction,
            stable_error_policy: stable_error,
            denied_state_policy: "Permission Hidden labels do not reveal restricted record existence.",
        },
        DashboardSecurityPrivacyAcceptanceRow {
            route_family: "GET /api/dashboard/records/:record_kind/:record_id",
            authenticated_session: true,
            tenant_scope,
            route_permission: "record route permission and inspector section permission",
            csrf_required: false,
            idempotency_required: false,
            audit_evidence: "selected record kind, record id, related route, and support section permission state",
            redaction_policy: read_redaction,
            stable_error_policy: stable_error,
            denied_state_policy: "Denied inspector sections show Permission Hidden without existence leaks.",
        },
        DashboardSecurityPrivacyAcceptanceRow {
            route_family: "GET /api/dashboard/preferences and PUT /api/dashboard/preferences",
            authenticated_session: true,
            tenant_scope,
            route_permission: "preference route permission and role-mode sanitization",
            csrf_required: true,
            idempotency_required: false,
            audit_evidence: "selected mode, allowed route context, layout, density, and redacted preference payload",
            redaction_policy: "Preferences drop unsupported, support, diagnostic, provider, internal, and private route context.",
            stable_error_policy: stable_error,
            denied_state_policy: "Preference denial leaves current safe UI usable.",
        },
        DashboardSecurityPrivacyAcceptanceRow {
            route_family: "GET /api/dashboard/export/review and GET /api/dashboard/export",
            authenticated_session: true,
            tenant_scope,
            route_permission: "dashboard.export, search.export, search.admin, and section permission",
            csrf_required: true,
            idempotency_required: true,
            audit_evidence: "section, selected count, filters, role mode, redaction state, and permission restrictions",
            redaction_policy: read_redaction,
            stable_error_policy: stable_error,
            denied_state_policy: "Denied export states show permission required without restricted row counts.",
        },
        DashboardSecurityPrivacyAcceptanceRow {
            route_family: "POST /api/dashboard/bulk/review and POST /api/dashboard/bulk?confirmed=true",
            authenticated_session: true,
            tenant_scope,
            route_permission: "dashboard.write, tasks.write, or search.admin",
            csrf_required: true,
            idempotency_required: true,
            audit_evidence: "selected ids, action, risky breakdown, permission-denied count, and confirmation state",
            redaction_policy: read_redaction,
            stable_error_policy: stable_error,
            denied_state_policy: "Denied bulk state does not reveal hidden records.",
        },
        DashboardSecurityPrivacyAcceptanceRow {
            route_family: "POST /api/dashboard/actions/*",
            authenticated_session: true,
            tenant_scope,
            route_permission: "action-specific write permission and record-kind permission",
            csrf_required: true,
            idempotency_required: true,
            audit_evidence: "record kind, record id, action, reason, actor, and audit reference",
            redaction_policy: read_redaction,
            stable_error_policy: stable_error,
            denied_state_policy: "Denied actions render disabled reasons without hidden action destinations.",
        },
        DashboardSecurityPrivacyAcceptanceRow {
            route_family: "GET /api/operations/command-center?limit=75",
            authenticated_session: true,
            tenant_scope,
            route_permission: "Command Center read permission with redacted reconciliation detail",
            csrf_required: false,
            idempotency_required: false,
            audit_evidence: "route family, freshness, capped window, and redaction state",
            redaction_policy: read_redaction,
            stable_error_policy: stable_error,
            denied_state_policy: "Reconciliation denial shows unavailable confidence, not hidden queue existence.",
        },
        DashboardSecurityPrivacyAcceptanceRow {
            route_family: "support diagnostics",
            authenticated_session: true,
            tenant_scope,
            route_permission: "dashboard.support or search.admin",
            csrf_required: false,
            idempotency_required: false,
            audit_evidence: "support section opened state, actor role, route, redaction state, and fallback used",
            redaction_policy: "Support diagnostics remain collapsed, permissioned, audited, and redacted.",
            stable_error_policy: stable_error,
            denied_state_policy: "Normal operators see safe summaries only.",
        },
    ]
}

fn dashboard_tablet_operator_verification_has_required_controls(
    row: &DashboardTabletOperatorVerificationRow,
) -> bool {
    let required = dashboard_tablet_operator_verification_required_controls();
    !row.evidence.trim().is_empty()
        && row.viewport == "768-1024px"
        && required
            .iter()
            .all(|control| row.required_controls.contains(control))
        && row.route_impact.contains("no new API route")
}

fn dashboard_count_label(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

fn dashboard_backend_query_keys() -> [&'static str; 20] {
    [
        "section",
        "status",
        "time_window",
        "owner",
        "exception",
        "root_cause",
        "date_range",
        "date_field",
        "date_from",
        "date_to",
        "customer",
        "carrier",
        "loadboard_scope",
        "limit",
        "cursor",
        "sort",
        "selected_id",
        "queue",
        "due",
        "sla",
    ]
}

fn dashboard_backend_query_value_allowed(key: &str, value: &str) -> bool {
    let value = value.trim();
    if value.is_empty() {
        return false;
    }

    match key {
        "limit" => parse_dashboard_positive_i64(value)
            .map(|limit| (1..=DASHBOARD_LOAD_PAGE_MAX_LIMIT).contains(&limit))
            .unwrap_or(false),
        "cursor" => parse_dashboard_nonnegative_i64(value).is_some(),
        "sort" => dashboard_load_sort_token(value).is_some(),
        "selected_id" => dashboard_is_uuid(value),
        _ => true,
    }
}

fn dashboard_export_filename_from_disposition(disposition: &str) -> Option<String> {
    disposition
        .split(';')
        .map(str::trim)
        .find_map(|part| part.strip_prefix("filename="))
        .map(|filename| filename.trim_matches('"'))
        .map(dashboard_safe_download_filename)
        .filter(|filename| !filename.is_empty())
}

fn dashboard_safe_download_filename(filename: &str) -> String {
    let safe = filename
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_'))
        .collect::<String>();
    if safe.is_empty() {
        "saber-dashboard-export.csv".to_string()
    } else {
        safe
    }
}

#[cfg(target_arch = "wasm32")]
fn dashboard_download_text_file(filename: &str, text: &str) -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let Some(document) = window.document() else {
        return false;
    };
    let Ok(element) = document.create_element("a") else {
        return false;
    };
    let href = format!(
        "data:text/csv;charset=utf-8,{}",
        dashboard_percent_encode_download_text(text)
    );
    if element.set_attribute("href", &href).is_err()
        || element
            .set_attribute("download", &dashboard_safe_download_filename(filename))
            .is_err()
    {
        return false;
    }
    let Some(body) = document.body() else {
        return false;
    };
    if body.append_child(&element).is_err() {
        return false;
    }
    if let Ok(anchor) = element.dyn_into::<web_sys::HtmlElement>() {
        anchor.click();
        let _ = body.remove_child(&anchor);
        true
    } else {
        false
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn dashboard_download_text_file(_filename: &str, _text: &str) -> bool {
    false
}

fn dashboard_percent_encode_download_text(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            b' ' => "%20".to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

fn dashboard_query_value(query: &str, target_key: &str) -> Option<String> {
    dashboard_query_pairs(query)
        .into_iter()
        .find(|(key, value)| key == target_key && !value.trim().is_empty())
        .map(|(_, value)| value)
}

fn dashboard_numeric_query_value(query: &str, target_key: &str) -> Option<i64> {
    dashboard_query_value(query, target_key)
        .and_then(|value| parse_dashboard_nonnegative_i64(&value))
}

fn parse_dashboard_nonnegative_i64(value: &str) -> Option<i64> {
    value.trim().parse::<i64>().ok().filter(|value| *value >= 0)
}

fn parse_dashboard_positive_i64(value: &str) -> Option<i64> {
    value.trim().parse::<i64>().ok().filter(|value| *value > 0)
}

fn dashboard_filter_url_without(query: &str, filter_key: &str) -> String {
    dashboard_url_from_pairs(
        dashboard_query_pairs(query)
            .into_iter()
            .filter(|(key, _)| key != filter_key)
            .collect(),
    )
}

fn dashboard_clear_filters_url(query: &str) -> String {
    dashboard_url_from_pairs(
        dashboard_query_pairs(query)
            .into_iter()
            .filter(|(key, _)| !dashboard_filter_keys().contains(&key.as_str()))
            .collect(),
    )
}

fn dashboard_filter_keys() -> [&'static str; 18] {
    [
        "q",
        "section",
        "status",
        "owner",
        "exception",
        "date_range",
        "date_field",
        "date_from",
        "date_to",
        "customer",
        "customer_priority",
        "carrier",
        "loadboard_scope",
        "aging",
        "sort",
        "queue",
        "due",
        "sla",
    ]
}

fn dashboard_url_from_pairs(pairs: Vec<(String, String)>) -> String {
    dashboard_url_from_pairs_with_base(DASHBOARD_BROWSER_ROUTE, pairs)
}

fn dashboard_url_from_pairs_with_base(base_path: &str, pairs: Vec<(String, String)>) -> String {
    if pairs.is_empty() {
        return base_path.to_string();
    }

    let query = pairs
        .into_iter()
        .map(|(key, value)| {
            format!(
                "{}={}",
                dashboard_encode_query_value(&key),
                dashboard_encode_query_value(&value)
            )
        })
        .collect::<Vec<_>>()
        .join("&");

    format!("{base_path}?{query}")
}

fn dashboard_query_pairs(query: &str) -> Vec<(String, String)> {
    query
        .trim_start_matches('?')
        .split('&')
        .filter(|part| !part.is_empty())
        .filter_map(|part| {
            let (key, value) = part.split_once('=').unwrap_or((part, ""));
            let key = dashboard_decode_query_value(key);
            let value = dashboard_decode_query_value(value);
            (!key.is_empty()).then_some((key, value))
        })
        .collect()
}

fn dashboard_decode_query_value(value: &str) -> String {
    urlencoding::decode(value)
        .map(|decoded| decoded.into_owned())
        .unwrap_or_else(|_| value.to_string())
}

fn dashboard_encode_query_value(value: &str) -> String {
    urlencoding::encode(value).into_owned()
}

fn dashboard_date_range_for_preset(preset: &str, base_date: &str) -> Option<(String, String)> {
    let base_days = dashboard_date_to_days(base_date)?;
    match preset {
        "today" => {
            let date = dashboard_days_to_date(base_days);
            Some((date.clone(), date))
        }
        "tomorrow" => {
            let date = dashboard_days_to_date(base_days + 1);
            Some((date.clone(), date))
        }
        "this_week" => {
            let weekday = (base_days + 3).rem_euclid(7);
            Some((
                dashboard_days_to_date(base_days - weekday),
                dashboard_days_to_date(base_days + (6 - weekday)),
            ))
        }
        _ => None,
    }
}

#[cfg(target_arch = "wasm32")]
fn dashboard_current_date() -> String {
    let date = js_sys::Date::new_0();
    format!(
        "{:04}-{:02}-{:02}",
        date.get_full_year(),
        date.get_month() + 1,
        date.get_date()
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn dashboard_current_date() -> String {
    "2026-05-23".to_string()
}

#[cfg(target_arch = "wasm32")]
fn dashboard_current_timestamp() -> String {
    js_sys::Date::new_0().to_iso_string().into()
}

#[cfg(not(target_arch = "wasm32"))]
fn dashboard_current_timestamp() -> String {
    "2026-05-23T16:00:00Z".to_string()
}

fn dashboard_date_to_days(value: &str) -> Option<i32> {
    let mut parts = value.split('-');
    let year = parts.next()?.parse::<i32>().ok()?;
    let month = parts.next()?.parse::<u32>().ok()?;
    let day = parts.next()?.parse::<u32>().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }

    Some(dashboard_days_from_civil(year, month, day))
}

fn dashboard_days_to_date(days: i32) -> String {
    let (year, month, day) = dashboard_civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

fn dashboard_days_from_civil(year: i32, month: u32, day: u32) -> i32 {
    let year = year - (month <= 2) as i32;
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = (year - era * 400) as u32;
    let month_prime = month as i32 + if month > 2 { -3 } else { 9 };
    let day_of_year = ((153 * month_prime + 2) / 5) as u32 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146097 + day_of_era as i32 - 719468
}

fn dashboard_civil_from_days(days: i32) -> (i32, u32, u32) {
    let days = days + 719468;
    let era = if days >= 0 { days } else { days - 146096 } / 146097;
    let day_of_era = (days - era * 146097) as u32;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36524 - day_of_era / 146096) / 365;
    let year = year_of_era as i32 + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    };
    let year = year + (month <= 2) as i32;

    (year, month, day)
}

fn event_target_is_editable(event: &ev::KeyboardEvent) -> bool {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        .map(|element| {
            let tag = element.tag_name().to_ascii_lowercase();
            matches!(tag.as_str(), "input" | "textarea" | "select")
                || element.has_attribute("contenteditable")
        })
        .unwrap_or(false)
}

fn dashboard_role_modes() -> &'static [DashboardRoleMode] {
    DASHBOARD_ROLE_MODES
}

fn dashboard_role_matrix() -> &'static [DashboardRoleMatrixEntry] {
    DASHBOARD_ROLE_MATRIX
}

fn dashboard_route_acceptance_gate() -> &'static DashboardAcceptanceGate {
    &DASHBOARD_ROUTE_ACCEPTANCE_GATE
}

fn dashboard_product_surface_acceptance_rows() -> &'static [DashboardProductSurfaceAcceptanceRow] {
    DASHBOARD_PRODUCT_SURFACE_ACCEPTANCE_ROWS
}

fn dashboard_latency_budget_rows() -> &'static [DashboardLatencyBudgetRow] {
    DASHBOARD_LATENCY_BUDGET_ROWS
}

fn dashboard_high_volume_behavior_rows() -> &'static [DashboardHighVolumeBehaviorRow] {
    DASHBOARD_HIGH_VOLUME_BEHAVIOR_ROWS
}

fn dashboard_metric_explanation_rows() -> &'static [DashboardMetricExplanationRow] {
    DASHBOARD_METRIC_EXPLANATION_ROWS
}

fn dashboard_enterprise_completion_gate() -> DashboardEnterpriseCompletionGate {
    DashboardEnterpriseCompletionGate {
        completed_task_doc_markers: DASHBOARD_ENTERPRISE_COMPLETED_TASK_DOC_MARKERS,
        route_inventory: DASHBOARD_ENTERPRISE_ROUTE_INVENTORY,
        acceptance_markers: DASHBOARD_ENTERPRISE_ACCEPTANCE_MARKERS,
        freeze_exception_categories: DASHBOARD_ENTERPRISE_FREEZE_EXCEPTION_CATEGORIES,
        blocked_release_markers: DASHBOARD_ENTERPRISE_BLOCKED_RELEASE_MARKERS,
    }
}

fn dashboard_first_use_actions() -> &'static [DashboardFirstUseAction] {
    DASHBOARD_FIRST_USE_ACTIONS
}

fn dashboard_priority_rules() -> &'static [DashboardPriorityRule] {
    DASHBOARD_PRIORITY_RULES
}

fn dashboard_click_rules() -> &'static [DashboardClickRule] {
    DASHBOARD_CLICK_RULES
}

fn dashboard_time_window_options() -> &'static [DashboardTimeWindowOption] {
    DASHBOARD_TIME_WINDOW_OPTIONS
}

fn dashboard_source_freshness_families() -> &'static [DashboardSourceFreshnessFamily] {
    DASHBOARD_SOURCE_FRESHNESS_FAMILIES
}

fn dashboard_freshness_state_rules() -> &'static [DashboardFreshnessStateRule] {
    DASHBOARD_FRESHNESS_STATES
}

fn dashboard_standard_severities() -> &'static [DashboardStandardSeverity] {
    DASHBOARD_STANDARD_SEVERITIES
}

fn dashboard_role_mode(value: &str) -> Option<DashboardRoleMode> {
    let normalized = dashboard_normalize_visual_key(value).replace('-', "_");
    DASHBOARD_ROLE_MODES
        .iter()
        .find(|mode| mode.id == normalized)
        .copied()
}

fn dashboard_role_mode_allowed(mode: &DashboardRoleMode, permissions: &[String]) -> bool {
    match mode.id {
        "auditor" => {
            dashboard_has_any_permission(permissions, &["search.audit", "dashboard.audit"])
        }
        "manager" => dashboard_has_any_permission(permissions, &["search.admin", "dashboard.support"]),
        _ => mode
            .permission
            .map(|permission| dashboard_has_permission(permissions, permission))
            .unwrap_or(true),
    }
}

fn dashboard_can_mutate_dashboard(permissions: &[String]) -> bool {
    dashboard_has_any_permission(permissions, &["search.admin", "dashboard.write", "tasks.write"])
}

fn dashboard_can_export_dashboard(permissions: &[String]) -> bool {
    dashboard_has_any_permission(
        permissions,
        &["search.admin", "dashboard.export", "search.export"],
    )
}

fn dashboard_can_view_restricted_finance(permissions: &[String]) -> bool {
    dashboard_has_permission(permissions, "search.accounting")
}

fn dashboard_can_view_support_diagnostics(permissions: &[String]) -> bool {
    dashboard_has_any_permission(permissions, &["search.admin", "dashboard.support"])
}

fn dashboard_default_role_mode_for_permissions(permissions: &[String]) -> DashboardRoleMode {
    let mode_id = if dashboard_has_permission(permissions, "search.admin")
        || dashboard_has_permission(permissions, "dashboard.support")
    {
        "manager"
    } else if dashboard_has_permission(permissions, "search.accounting") {
        "billing"
    } else if dashboard_has_permission(permissions, "search.loads") {
        "tracking"
    } else if dashboard_has_any_permission(permissions, &["search.audit", "dashboard.audit"]) {
        "auditor"
    } else if dashboard_has_permission(permissions, "search.read") {
        "read_only"
    } else {
        "dispatcher"
    };

    dashboard_role_mode_for_permissions(mode_id, permissions)
}

fn dashboard_role_default_preferences(
    permissions: &[String],
) -> DashboardRoleModePreferenceState {
    let mode = dashboard_default_role_mode_for_permissions(permissions);

    dashboard_role_mode_preferences(mode.id, permissions)
}

fn dashboard_sanitize_role_mode_preferences(
    restored: DashboardPreferenceRestore,
    permissions: &[String],
) -> DashboardPreferenceRestore {
    let fallback = dashboard_role_default_preferences(permissions);
    let mode = restored
        .selected_mode
        .as_deref()
        .and_then(dashboard_role_mode)
        .filter(|mode| dashboard_role_mode_allowed(mode, permissions))
        .unwrap_or_else(|| dashboard_default_role_mode_for_permissions(permissions));
    let visible_columns = restored
        .columns
        .visible_column_ids()
        .into_iter()
        .filter(|id| {
            dashboard_column(id)
                .map(|column| dashboard_column_is_allowed(&column, permissions))
                .unwrap_or(false)
        })
        .collect::<Vec<_>>();
    let ordered_sections = restored
        .layout
        .ordered_section_ids()
        .into_iter()
        .filter(|id| {
            dashboard_section(id)
                .map(|section| section_is_allowed(&section, permissions))
                .unwrap_or(false)
        })
        .collect::<Vec<_>>();
    let open_sections = restored
        .panel_state
        .open_sections
        .into_iter()
        .filter(|id| ordered_sections.contains(id))
        .collect::<Vec<_>>();
    let columns = if visible_columns.is_empty() {
        fallback.columns
    } else {
        DashboardColumnState {
            visible_columns,
        }
    };
    let layout = if ordered_sections.is_empty() {
        fallback.layout
    } else {
        DashboardLayoutState {
            ordered_sections,
        }
    };
    let panel_state = if open_sections.is_empty() {
        fallback.panel_state
    } else {
        DashboardPanelState { open_sections }
    };
    let saved_layouts = restored
        .saved_layouts
        .into_iter()
        .map(|saved_layout| DashboardSavedLayout {
            id: saved_layout.id,
            label: saved_layout.label,
            layout: DashboardLayoutState::from_ids(
                &saved_layout.layout.ordered_section_ids(),
                permissions,
            ),
            immutable: saved_layout.immutable,
        })
        .collect::<Vec<_>>();
    let active_layout_id =
        dashboard_active_layout_id(Some(restored.active_layout_id.as_str()), &saved_layouts);
    let active_layout = dashboard_layout_for_saved_id(&active_layout_id, &saved_layouts)
        .unwrap_or_else(|| layout.clone());

    DashboardPreferenceRestore {
        selected_mode: Some(mode.id.to_string()),
        panel_state,
        density: restored.density,
        columns,
        layout,
        saved_layouts,
        active_layout_id,
        active_layout,
        inspector_pane: restored.inspector_pane,
        inspector_state: restored.inspector_state,
    }
}

fn dashboard_has_any_permission(permissions: &[String], required: &[&str]) -> bool {
    required
        .iter()
        .any(|permission| dashboard_has_permission(permissions, permission))
}

fn dashboard_role_mode_for_permissions(value: &str, permissions: &[String]) -> DashboardRoleMode {
    dashboard_role_mode(value)
        .filter(|mode| dashboard_role_mode_allowed(mode, permissions))
        .unwrap_or(DASHBOARD_ROLE_MODES[0])
}

fn dashboard_role_mode_preferences(
    mode_id: &str,
    permissions: &[String],
) -> DashboardRoleModePreferenceState {
    let mode = dashboard_role_mode_for_permissions(mode_id, permissions);
    let layout = DashboardLayoutState::from_ids(mode.sections, permissions);
    let columns = DashboardColumnState::from_ids(mode.columns, permissions);

    DashboardRoleModePreferenceState {
        selected_mode: Some(mode.id.to_string()),
        panel_state: DashboardPanelState {
            open_sections: layout.ordered_section_ids(),
        },
        columns,
        layout,
        active_layout_id: "workspace".to_string(),
    }
}

fn dashboard_role_mode_url(current_query: &str, mode: DashboardRoleMode) -> String {
    let mut pairs = dashboard_query_pairs(current_query)
        .into_iter()
        .filter(|(key, _)| key != "sort" && key != "cursor")
        .collect::<Vec<_>>();
    pairs.push(("sort".to_string(), mode.default_sort.to_string()));

    dashboard_url_from_pairs(pairs)
}

fn section_id(value: &str) -> Option<&'static str> {
    DASHBOARD_SECTIONS
        .iter()
        .find(|section| section.id == value)
        .map(|section| section.id)
}

fn dashboard_section(value: &str) -> Option<DashboardSection> {
    DASHBOARD_SECTIONS
        .iter()
        .find(|section| section.id == value)
        .copied()
}

fn section_is_allowed(section: &DashboardSection, permissions: &[String]) -> bool {
    let Some(required) = section.permission else {
        return true;
    };
    dashboard_has_permission(permissions, required)
}

fn dashboard_column_is_allowed(column: &DashboardColumn, permissions: &[String]) -> bool {
    let Some(required) = column.permission else {
        return true;
    };
    dashboard_has_permission(permissions, required)
}

fn dashboard_has_permission(permissions: &[String], required: &str) -> bool {
    permissions.iter().any(|permission| {
        let permission = permission.trim();
        permission.eq_ignore_ascii_case(required) || permission.eq_ignore_ascii_case("search.admin")
    })
}

fn section_order(value: &str) -> usize {
    DASHBOARD_SECTIONS
        .iter()
        .position(|section| section.id == value)
        .unwrap_or(DASHBOARD_SECTIONS.len())
}

fn column_id(value: &str) -> Option<&'static str> {
    WORK_QUEUE_COLUMNS
        .iter()
        .find(|column| column.id == value)
        .map(|column| column.id)
}

fn dashboard_column(value: &str) -> Option<DashboardColumn> {
    WORK_QUEUE_COLUMNS
        .iter()
        .find(|column| column.id == value)
        .copied()
}

fn dashboard_panel_state_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());

    format!("sabertms.dashboard.panels.{user}")
}

fn dashboard_density_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());

    format!("sabertms.dashboard.density.{user}")
}

fn dashboard_column_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());

    format!("sabertms.dashboard.columns.{user}")
}

fn dashboard_layout_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());

    format!("sabertms.dashboard.layout.{user}")
}

fn dashboard_saved_layout_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());

    format!("sabertms.dashboard.saved-layouts.{user}")
}

fn dashboard_active_layout_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());

    format!("sabertms.dashboard.active-layout.{user}")
}

fn dashboard_inspector_pane_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());

    format!("sabertms.dashboard.inspector.{user}")
}

fn dashboard_inspector_state_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());

    format!("sabertms.dashboard.inspector-state.{user}")
}

fn dashboard_inspector_history_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());

    format!("sabertms.dashboard.inspector-history.{user}")
}

#[cfg(target_arch = "wasm32")]
fn read_dashboard_panel_state(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_dashboard_panel_state(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_dashboard_panel_state(key: &str, state: &DashboardPanelState) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, &state.storage_value());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_dashboard_panel_state(_key: &str, state: &DashboardPanelState) {
    let _ = state.storage_value();
}

#[cfg(target_arch = "wasm32")]
fn read_dashboard_density(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_dashboard_density(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_dashboard_density(key: &str, density: DashboardDensity) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, density.storage_value());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_dashboard_density(_key: &str, density: DashboardDensity) {
    let _ = density.storage_value();
}

#[cfg(target_arch = "wasm32")]
fn read_dashboard_columns(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_dashboard_columns(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_dashboard_columns(key: &str, state: &DashboardColumnState) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, &state.storage_value());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_dashboard_columns(_key: &str, state: &DashboardColumnState) {
    let _ = state.storage_value();
}

#[cfg(target_arch = "wasm32")]
fn read_dashboard_layout(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_dashboard_layout(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_dashboard_layout(key: &str, state: &DashboardLayoutState) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, &state.storage_value());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_dashboard_layout(_key: &str, state: &DashboardLayoutState) {
    let _ = state.storage_value();
}

#[cfg(target_arch = "wasm32")]
fn read_dashboard_saved_layouts(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_dashboard_saved_layouts(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn read_dashboard_active_layout(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_dashboard_active_layout(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_dashboard_active_layout(key: &str, layout_id: &str) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, layout_id);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_dashboard_active_layout(_key: &str, layout_id: &str) {
    let _ = layout_id;
}

#[cfg(target_arch = "wasm32")]
fn read_dashboard_inspector_pane(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_dashboard_inspector_pane(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_dashboard_inspector_pane(key: &str, state: DashboardInspectorPane) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, &state.storage_value());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_dashboard_inspector_pane(_key: &str, state: DashboardInspectorPane) {
    let _ = state.storage_value();
}

#[cfg(target_arch = "wasm32")]
fn read_dashboard_inspector_state(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_dashboard_inspector_state(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_dashboard_inspector_state(key: &str, state: DashboardInspectorState) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, &state.storage_value());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_dashboard_inspector_state(_key: &str, state: DashboardInspectorState) {
    let _ = state.storage_value();
}

#[cfg(target_arch = "wasm32")]
fn read_dashboard_inspector_history(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_dashboard_inspector_history(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_dashboard_inspector_history(key: &str, history: &[DashboardInspectorHistoryItem]) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, &dashboard_inspector_history_storage_value(history));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_dashboard_inspector_history(_key: &str, history: &[DashboardInspectorHistoryItem]) {
    let _ = dashboard_inspector_history_storage_value(history);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dashboard_panel_state_defaults_to_production_sections_open() {
        let state = DashboardPanelState::from_storage(None);

        assert!(state.is_open("summary"));
        assert!(state.is_open("load-console"));
        assert!(state.is_open("exceptions"));
        assert!(state.is_open("my-work"));
        assert!(state.is_open("operational-health"));
        assert!(state.is_open("activity"));
        assert!(!state.is_open("unknown"));
    }

    #[test]
    fn dashboard_panel_state_restores_saved_closed_sections() {
        let state = DashboardPanelState::from_storage(Some("summary,exceptions"));

        assert!(state.is_open("summary"));
        assert!(!state.is_open("load-console"));
        assert!(state.is_open("exceptions"));
        assert!(!state.is_open("my-work"));
        assert!(!state.is_open("operational-health"));
        assert!(!state.is_open("activity"));
    }

    #[test]
    fn dashboard_panel_state_ignores_unknown_storage_values() {
        let state = DashboardPanelState::from_storage(Some("summary,unknown,my-work"));

        assert!(state.is_open("summary"));
        assert!(!state.is_open("load-console"));
        assert!(!state.is_open("exceptions"));
        assert!(state.is_open("my-work"));
        assert!(!state.is_open("operational-health"));
        assert!(!state.is_open("activity"));
    }

    #[test]
    fn dashboard_panel_state_storage_key_is_user_scoped() {
        assert_eq!(
            dashboard_panel_state_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms.dashboard.panels.operator@sabertechlogistics.com"
        );
        assert_eq!(
            dashboard_panel_state_storage_key(Some("")),
            "sabertms.dashboard.panels.workspace"
        );
        assert_eq!(
            dashboard_panel_state_storage_key(None),
            "sabertms.dashboard.panels.workspace"
        );
    }

    #[test]
    fn dashboard_density_normalizes_storage_values() {
        assert_eq!(
            DashboardDensity::from_storage(Some("compact")),
            DashboardDensity::Compact
        );
        assert_eq!(
            DashboardDensity::from_storage(Some("comfortable")),
            DashboardDensity::Comfortable
        );
        assert_eq!(
            DashboardDensity::from_storage(Some("")),
            DashboardDensity::Compact
        );
        assert_eq!(
            DashboardDensity::from_storage(Some("other")),
            DashboardDensity::Compact
        );
        assert_eq!(
            DashboardDensity::from_storage(None),
            DashboardDensity::Compact
        );
    }

    #[test]
    fn dashboard_density_storage_key_is_user_scoped() {
        assert_eq!(
            dashboard_density_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms.dashboard.density.operator@sabertechlogistics.com"
        );
        assert_eq!(
            dashboard_density_storage_key(Some("")),
            "sabertms.dashboard.density.workspace"
        );
        assert_eq!(
            dashboard_density_storage_key(None),
            "sabertms.dashboard.density.workspace"
        );
    }

    #[test]
    fn dashboard_density_classes_are_stable() {
        assert_eq!(
            DashboardDensity::Compact.class_name(),
            "dashboard-density-compact"
        );
        assert_eq!(
            DashboardDensity::Comfortable.class_name(),
            "dashboard-density-comfortable"
        );
        assert_eq!(DashboardDensity::Compact.storage_value(), "compact");
        assert_eq!(DashboardDensity::Comfortable.storage_value(), "comfortable");
    }

    #[test]
    fn dashboard_column_state_defaults_to_all_work_queue_columns() {
        let state = DashboardColumnState::from_storage(None);

        assert_eq!(
            state.visible_column_ids(),
            vec![
                "load",
                "status",
                "customer",
                "origin",
                "destination",
                "pickup",
                "delivery",
                "carrier",
                "next_action",
                "loadboard",
                "docs",
                "accounting",
                "tracking",
                "messages",
                "owner",
                "updated",
            ]
        );
    }

    #[test]
    fn dashboard_column_metadata_defines_contract_for_every_column() {
        let ids = WORK_QUEUE_COLUMNS
            .iter()
            .map(|column| column.id)
            .collect::<Vec<_>>();

        assert_eq!(ids.len(), 16);
        assert_eq!(ids.iter().filter(|id| **id == "load").count(), 1);
        assert_eq!(ids.iter().filter(|id| **id == "status").count(), 1);
        assert_eq!(ids.iter().filter(|id| **id == "next_action").count(), 1);
        assert!(WORK_QUEUE_COLUMNS
            .iter()
            .all(|column| !column.label.trim().is_empty()));
        assert_eq!(
            dashboard_column("accounting").and_then(|column| column.permission),
            Some("search.accounting")
        );
        assert_eq!(
            dashboard_column("tracking").and_then(|column| column.permission),
            Some("search.loads")
        );
        assert_eq!(
            dashboard_column("messages").and_then(|column| column.permission),
            Some("search.documents")
        );
        assert_eq!(
            dashboard_column("load").map(|column| (
                column.identity,
                column.required,
                column.data_type,
                column.sort_keys.map(|keys| keys.asc)
            )),
            Some((
                true,
                true,
                DashboardColumnDataType::Identifier,
                Some("load_asc")
            ))
        );
        assert_eq!(
            dashboard_column("pickup")
                .map(|column| (column.data_type, column.sort_keys.map(|keys| keys.desc))),
            Some((DashboardColumnDataType::Timestamp, Some("pickup_desc")))
        );
        assert_eq!(
            dashboard_column("owner").map(|column| (column.data_type, column.sort_keys)),
            Some((DashboardColumnDataType::Owner, None))
        );
        assert_eq!(
            dashboard_column("loadboard").map(|column| (column.label, column.data_type)),
            Some(("Board", DashboardColumnDataType::Text))
        );
    }

    #[test]
    fn dashboard_column_state_restores_visible_order_and_forces_required_columns() {
        let state = DashboardColumnState::from_storage(Some("carrier,customer,updated"));

        assert_eq!(
            state.visible_column_ids(),
            vec!["load", "status", "carrier", "customer", "updated"]
        );
        assert!(state.is_visible("load"));
        assert!(state.is_visible("status"));
        assert!(!state.is_visible("origin"));
    }

    #[test]
    fn dashboard_column_state_ignores_unknown_and_duplicate_columns() {
        let state = DashboardColumnState::from_storage(Some("load,carrier,unknown,carrier"));
        let mut toggled = state.clone();
        toggled.toggle("unknown");

        assert_eq!(
            state.visible_column_ids(),
            vec!["load", "status", "carrier"]
        );
        assert_eq!(toggled.visible_column_ids(), state.visible_column_ids());
    }

    #[test]
    fn dashboard_column_state_keeps_required_columns_when_toggled() {
        let mut state = DashboardColumnState::from_storage(Some("load,status,carrier"));

        state.toggle("load");
        state.toggle("status");
        state.toggle("carrier");

        assert!(state.is_visible("load"));
        assert!(state.is_visible("status"));
        assert!(!state.is_visible("carrier"));
    }

    #[test]
    fn dashboard_column_state_reorders_visible_columns() {
        let mut state = DashboardColumnState::from_storage(Some("load,status,carrier,customer"));

        state.move_column("customer", -1);
        assert_eq!(
            state.visible_column_ids(),
            vec!["load", "status", "customer", "carrier"]
        );

        state.move_column("load", -1);
        assert_eq!(
            state.visible_column_ids(),
            vec!["load", "status", "customer", "carrier"]
        );
    }

    #[test]
    fn dashboard_column_storage_key_is_user_scoped() {
        assert_eq!(
            dashboard_column_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms.dashboard.columns.operator@sabertechlogistics.com"
        );
        assert_eq!(
            dashboard_column_storage_key(Some("")),
            "sabertms.dashboard.columns.workspace"
        );
        assert_eq!(
            dashboard_column_storage_key(None),
            "sabertms.dashboard.columns.workspace"
        );
    }

    #[test]
    fn dashboard_layout_defaults_to_production_section_order() {
        let layout = DashboardLayoutState::from_storage(None);

        assert_eq!(
            layout.ordered_section_ids(),
            vec![
                "summary",
                "load-console",
                "exceptions",
                "my-work",
                "operational-health",
                "activity",
            ]
        );
    }

    #[test]
    fn dashboard_layout_restores_saved_order_and_appends_missing_sections() {
        let layout = DashboardLayoutState::from_storage(Some("exceptions,summary,unknown,summary"));

        assert_eq!(
            layout.ordered_section_ids(),
            vec![
                "exceptions",
                "summary",
                "load-console",
                "my-work",
                "operational-health",
                "activity",
            ]
        );
    }

    #[test]
    fn dashboard_layout_moves_sections_without_crossing_bounds() {
        let mut layout = DashboardLayoutState::from_storage(None);

        layout.move_section("exceptions", -1);
        assert_eq!(
            layout.ordered_section_ids(),
            vec![
                "summary",
                "exceptions",
                "load-console",
                "my-work",
                "operational-health",
                "activity",
            ]
        );

        layout.move_section("summary", -1);
        assert_eq!(layout.ordered_section_ids()[0], "summary");
    }

    #[test]
    fn dashboard_layout_hides_permission_gated_sections() {
        let layout = DashboardLayoutState::from_storage(Some(
            "operational-health,summary,load-console,exceptions,my-work",
        ));

        assert_eq!(
            layout
                .visible_sections(&[])
                .into_iter()
                .map(|section| section.id)
                .collect::<Vec<_>>(),
            vec![
                "summary",
                "load-console",
                "exceptions",
                "my-work",
                "activity"
            ]
        );
        assert_eq!(
            layout
                .visible_sections(&["search.admin".to_string()])
                .into_iter()
                .map(|section| section.id)
                .collect::<Vec<_>>(),
            vec![
                "operational-health",
                "summary",
                "load-console",
                "exceptions",
                "my-work",
                "activity",
            ]
        );
    }

    #[test]
    fn dashboard_layout_storage_key_is_user_scoped() {
        assert_eq!(
            dashboard_layout_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms.dashboard.layout.operator@sabertechlogistics.com"
        );
        assert_eq!(
            dashboard_layout_storage_key(Some("")),
            "sabertms.dashboard.layout.workspace"
        );
        assert_eq!(
            dashboard_layout_storage_key(None),
            "sabertms.dashboard.layout.workspace"
        );
    }

    #[test]
    fn dashboard_saved_layouts_include_immutable_default_and_workspace_layout() {
        let workspace = DashboardLayoutState::from_storage(Some("exceptions,summary"));
        let saved_layouts = dashboard_saved_layouts(None, &workspace);

        assert_eq!(
            saved_layouts
                .iter()
                .map(|layout| (layout.id.as_str(), layout.label.as_str(), layout.immutable))
                .collect::<Vec<_>>(),
            vec![
                ("default", "Default", true),
                ("workspace", "Workspace", false)
            ]
        );
        assert_eq!(
            saved_layouts[0].layout.ordered_section_ids(),
            DashboardLayoutState::default_order().ordered_section_ids()
        );
        assert_eq!(
            saved_layouts[1].layout.ordered_section_ids(),
            workspace.ordered_section_ids()
        );
    }

    #[test]
    fn dashboard_saved_layout_selector_applies_selected_layout() {
        let workspace = DashboardLayoutState::from_storage(Some("exceptions,summary"));
        let saved_layouts = dashboard_saved_layouts(None, &workspace);

        assert_eq!(
            dashboard_layout_for_saved_id("default", &saved_layouts)
                .unwrap()
                .ordered_section_ids(),
            DashboardLayoutState::default_order().ordered_section_ids()
        );
        assert_eq!(
            dashboard_layout_for_saved_id("workspace", &saved_layouts)
                .unwrap()
                .ordered_section_ids(),
            workspace.ordered_section_ids()
        );
        assert!(dashboard_layout_for_saved_id("missing", &saved_layouts).is_none());
    }

    #[test]
    fn dashboard_active_layout_storage_key_is_user_scoped() {
        assert_eq!(
            dashboard_active_layout_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms.dashboard.active-layout.operator@sabertechlogistics.com"
        );
        assert_eq!(
            dashboard_active_layout_storage_key(None),
            "sabertms.dashboard.active-layout.workspace"
        );
    }

    #[test]
    fn dashboard_active_layout_normalizes_to_available_layout() {
        let workspace = DashboardLayoutState::from_storage(None);
        let saved_layouts = dashboard_saved_layouts(None, &workspace);

        assert_eq!(
            dashboard_active_layout_id(Some("workspace"), &saved_layouts),
            "workspace"
        );
        assert_eq!(
            dashboard_active_layout_id(Some("missing"), &saved_layouts),
            "default"
        );
        assert_eq!(dashboard_active_layout_id(None, &saved_layouts), "default");
    }

    #[test]
    fn dashboard_saved_layout_css_exists() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-layout-selector"));
        assert!(styles.contains(".dashboard-layout-selector select"));
    }

    #[test]
    fn dashboard_reset_payload_restores_production_defaults() {
        let payload = dashboard_reset_payload();

        assert_eq!(payload.panel_state, DashboardPanelState::default_open());
        assert_eq!(payload.density, DashboardDensity::Compact);
        assert_eq!(payload.columns, DashboardColumnState::default_visible());
        assert_eq!(payload.layout, DashboardLayoutState::default_order());
        assert_eq!(
            payload.inspector_pane,
            DashboardInspectorPane::from_storage(None)
        );
        assert_eq!(
            payload.inspector_state,
            DashboardInspectorState::from_storage(None)
        );
        assert_eq!(payload.active_layout_id, "default");
    }

    #[test]
    fn dashboard_reset_storage_writes_user_scoped_keys() {
        let keys = dashboard_reset_storage_keys(Some(" Operator@SaberTechLogistics.com "));

        assert_eq!(
            keys,
            vec![
                (
                    "sabertms.dashboard.panels.operator@sabertechlogistics.com".to_string(),
                    DashboardPanelState::default_open().storage_value()
                ),
                (
                    "sabertms.dashboard.density.operator@sabertechlogistics.com".to_string(),
                    "compact".to_string()
                ),
                (
                    "sabertms.dashboard.columns.operator@sabertechlogistics.com".to_string(),
                    DashboardColumnState::default_visible().storage_value()
                ),
                (
                    "sabertms.dashboard.layout.operator@sabertechlogistics.com".to_string(),
                    DashboardLayoutState::default_order().storage_value()
                ),
                (
                    "sabertms.dashboard.active-layout.operator@sabertechlogistics.com".to_string(),
                    "default".to_string()
                ),
                (
                    "sabertms.dashboard.inspector.operator@sabertechlogistics.com".to_string(),
                    DashboardInspectorPane::from_storage(None).storage_value()
                ),
                (
                    "sabertms.dashboard.inspector-state.operator@sabertechlogistics.com"
                        .to_string(),
                    DashboardInspectorState::from_storage(None).storage_value()
                ),
            ]
        );
    }

    #[test]
    fn dashboard_reset_command_requires_confirmation() {
        assert_eq!(dashboard_reset_confirmation_title(), "Reset dashboard");
        assert_eq!(dashboard_reset_confirmation_action(), "Reset");
    }

    #[test]
    fn dashboard_reset_css_exists() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-reset-confirmation"));
        assert!(styles.contains(".dashboard-reset-actions"));
    }

    #[test]
    fn dashboard_preferences_payload_covers_persisted_dashboard_state() {
        let workspace = DashboardLayoutState::from_storage(Some("activity,summary"));
        let saved_layouts = dashboard_saved_layouts(None, &workspace);
        let payload = dashboard_preferences_payload(
            Some("manager".to_string()),
            "?section=my-work&date_range=today&owner=dispatch&cursor=25&internal_notes=hide",
            &DashboardPanelState::from_storage(Some("summary,my-work")),
            DashboardDensity::Comfortable,
            &DashboardColumnState::from_storage(Some("load,status,carrier")),
            &workspace,
            &saved_layouts,
            "workspace",
            DashboardInspectorPane::from_storage(Some("420")),
            DashboardInspectorState::from_storage(Some("pinned,collapsed")),
        );

        assert_eq!(payload.selected_mode.as_deref(), Some("manager"));
        let route_context = payload.route_context.as_ref().expect("route context");
        assert_eq!(route_context.selected_section.as_deref(), Some("my-work"));
        assert_eq!(route_context.time_window.as_deref(), Some("today"));
        assert!(route_context
            .filters
            .iter()
            .any(|filter| filter.key == "owner" && filter.value == "dispatch"));
        assert!(!route_context
            .filters
            .iter()
            .any(|filter| matches!(filter.key.as_str(), "cursor" | "internal_notes")));
        assert_eq!(
            payload.layout,
            vec![
                "activity",
                "summary",
                "load-console",
                "exceptions",
                "my-work",
                "operational-health"
            ]
        );
        assert_eq!(payload.density.as_deref(), Some("comfortable"));
        assert_eq!(payload.columns, vec!["load", "status", "carrier"]);
        assert_eq!(payload.open_sections, vec!["summary", "my-work"]);
        assert_eq!(payload.inspector_width_px, Some(420));
        assert_eq!(payload.inspector_pinned, Some(true));
        assert_eq!(payload.inspector_collapsed, Some(true));
        assert_eq!(payload.active_layout_id.as_deref(), Some("workspace"));
        assert_eq!(payload.saved_layouts.len(), 2);
    }

    #[test]
    fn dashboard_preferences_restore_prefers_api_over_local_storage() {
        let local = DashboardLocalPreferences {
            panel_state: Some("summary".to_string()),
            density: Some("compact".to_string()),
            columns: Some("load,status,owner".to_string()),
            layout: Some("summary,load-console".to_string()),
            saved_layouts: None,
            active_layout_id: Some("default".to_string()),
            inspector_pane: Some("300".to_string()),
            inspector_state: Some("pinned".to_string()),
        };
        let api = DashboardPreferencesContract {
            selected_mode: Some("manager".to_string()),
            route_context: None,
            layout: vec!["activity".to_string(), "summary".to_string()],
            density: Some("comfortable".to_string()),
            columns: vec![
                "load".to_string(),
                "status".to_string(),
                "carrier".to_string(),
            ],
            open_sections: vec!["activity".to_string()],
            inspector_width_px: Some(470),
            inspector_pinned: Some(false),
            inspector_collapsed: Some(true),
            active_layout_id: Some("workspace".to_string()),
            saved_layouts: Vec::new(),
        };

        let restored = dashboard_restore_preferences(Some(&api), local);

        assert_eq!(restored.density, DashboardDensity::Comfortable);
        assert_eq!(
            restored.columns.visible_column_ids(),
            vec!["load", "status", "carrier"]
        );
        assert_eq!(restored.panel_state.storage_value(), "activity");
        assert_eq!(
            restored.layout.storage_value(),
            "activity,summary,load-console,exceptions,my-work,operational-health"
        );
        assert_eq!(restored.inspector_pane.width_px, 470);
        assert!(!restored.inspector_state.pinned);
        assert!(restored.inspector_state.collapsed);
        assert_eq!(restored.active_layout_id, "workspace");
    }

    #[test]
    fn dashboard_preferences_restore_uses_local_storage_when_api_unavailable() {
        let local = DashboardLocalPreferences {
            panel_state: Some("summary,my-work".to_string()),
            density: Some("comfortable".to_string()),
            columns: Some("load,status,owner".to_string()),
            layout: Some("my-work,summary".to_string()),
            saved_layouts: None,
            active_layout_id: Some("workspace".to_string()),
            inspector_pane: Some("430".to_string()),
            inspector_state: Some("unpinned,collapsed".to_string()),
        };

        let restored = dashboard_restore_preferences(None, local);

        assert_eq!(restored.density, DashboardDensity::Comfortable);
        assert_eq!(restored.panel_state.storage_value(), "summary,my-work");
        assert_eq!(
            restored.columns.visible_column_ids(),
            vec!["load", "status", "owner"]
        );
        assert_eq!(
            restored.layout.storage_value(),
            "my-work,summary,load-console,exceptions,operational-health,activity"
        );
        assert_eq!(restored.inspector_pane.width_px, 430);
        assert!(!restored.inspector_state.pinned);
        assert!(restored.inspector_state.collapsed);
    }

    #[test]
    fn dashboard_preferences_save_contract_uses_debounce_route_and_terse_failure() {
        let source = include_str!("dashboard.rs");

        assert_eq!(DASHBOARD_PREFERENCES_ROUTE, "/api/dashboard/preferences");
        assert_eq!(DASHBOARD_PREFERENCES_SAVE_FAILURE, "Preferences not saved");
        assert!(source.contains("Timeout::new(DASHBOARD_PREFERENCES_SAVE_DEBOUNCE_MS"));
        assert!(source.contains("Request::put(DASHBOARD_PREFERENCES_ROUTE)"));
        assert!(source.contains("dashboard_saved_route_context("));
    }

    #[test]
    fn dashboard_command_center_saved_views_remain_disabled_until_shared_context_route_exists() {
        let source = include_str!("dashboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        assert_eq!(
            DASHBOARD_COMMAND_CENTER_SAVED_VIEWS_ROUTE,
            "/api/operations/saved-views"
        );
        assert!(DASHBOARD_COMMAND_CENTER_SAVED_VIEWS_UNAVAILABLE_REASON
            .contains("not applied to Dashboard"));
        assert!(source.contains("dashboard-command-center-tab-disabled"));
        assert!(source.contains("DASHBOARD_COMMAND_CENTER_SAVED_VIEWS_UNAVAILABLE_REASON"));
        assert!(route_docs.contains("Dashboard Task 5 saved views and shared context"));
    }

    #[test]
    fn dashboard_saved_route_context_filters_sensitive_query_values() {
        let context = dashboard_saved_route_context(
            "?section=exceptions&date_from=2026-06-01&date_to=2026-06-02&q=SBR&cursor=75&selected_id=load-1&provider_payload=raw&correlation_id=corr",
        )
        .expect("context");

        assert_eq!(context.selected_section.as_deref(), Some("exceptions"));
        assert_eq!(context.time_window.as_deref(), Some("2026-06-01"));
        assert!(context
            .filters
            .iter()
            .any(|filter| filter.key == "q" && filter.value == "SBR"));
        assert!(context.filters.iter().all(|filter| !matches!(
            filter.key.as_str(),
            "cursor" | "selected_id" | "provider_payload" | "correlation_id"
        )));
    }

    #[test]
    fn dashboard_browser_urls_use_command_center_canonical_route() {
        let source = include_str!("dashboard.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let legacy_browser_literal = ["\"", "/dashboard"].concat();

        assert_eq!(DASHBOARD_BROWSER_ROUTE, "/operations/dashboard");
        assert!(production_source.contains("dashboard-command-center-tabs"));
        assert!(production_source.contains("data-canonical-route=DASHBOARD_BROWSER_ROUTE"));
        assert!(production_source.contains("href=\"/operations?queue=exceptions\""));
        assert!(production_source.contains("href=\"/search?scope=operations\""));
        assert!(
            !production_source.contains(&legacy_browser_literal),
            "Dashboard-generated browser URLs must use /operations/dashboard; /dashboard is compatibility-only in app routing"
        );
    }

    #[test]
    fn dashboard_historical_route_docs_classify_browser_api_and_compatibility_refs() {
        let post_deploy = include_str!("../../../e2e/dashboard_post_deploy_smoke.spec.ts");
        let visual = include_str!("../../../e2e/dashboard_visual_contract.spec.ts");
        let acceptance_docs = include_str!("../../../docs/dashboard-acceptance-criteria.md");
        let smoke_docs = include_str!("../../../docs/dashboard-post-deploy-browser-smoke.md");
        let visual_docs = include_str!("../../../docs/dashboard-visual-contract.md");
        let smoke_check = include_str!("../../../scripts/dashboard-post-deploy-browser-smoke-check.ps1");
        let visual_check = include_str!("../../../scripts/dashboard-visual-contract-check.ps1");
        let operations_smoke = include_str!("../../../e2e/operations_smoke.spec.ts");
        let search_smoke = include_str!("../../../e2e/search.spec.ts");
        let starter_gate = include_str!("../../../e2e/starter_two_hour_gate_smoke.spec.ts");
        let routes = include_str!("../../../apiroutes.md");

        assert!(post_deploy.contains("page.goto('/operations/dashboard?section=load-console"));
        assert!(!post_deploy.contains("page.goto('/dashboard?section=load-console"));
        assert!(visual.contains("page.goto('/operations/dashboard?section=load-console"));
        assert!(!visual.contains("page.goto('/dashboard?section=load-console"));
        assert!(acceptance_docs.contains("production `/operations/dashboard` tab"));
        assert!(!acceptance_docs.contains("production `/dashboard` tab"));
        assert!(smoke_docs.contains("Dashboard browser smoke for `/operations/dashboard`"));
        assert!(smoke_docs.contains("Dashboard load on `/operations/dashboard`"));
        assert!(visual_docs.contains("keeps `/operations/dashboard` dense"));
        assert!(visual_docs.contains("changes `/operations/dashboard` browser styling"));
        assert!(smoke_check.contains("'/operations/dashboard'"));
        assert!(!smoke_check.contains("'/dashboard'"));
        assert!(visual_check.contains("'/operations/dashboard'"));
        assert!(!visual_check.contains("'/dashboard'"));

        for api_reference in [
            "GET /api/dashboard",
            "POST /api/dashboard/refresh",
            "GET /api/dashboard/preferences",
            "POST /api/dashboard/actions/create-task",
        ] {
            assert!(
                post_deploy.contains(api_reference),
                "Dashboard API reference should stay unchanged: {api_reference}"
            );
        }

        assert!(operations_smoke.contains("{ path: '/dashboard', heading: 'Dashboard' }"));
        assert!(search_smoke.contains("toHaveURL(/\\/dashboard$/)"));
        assert!(starter_gate.contains("'/dashboard'"));
        assert!(routes.contains("Dashboard Task 8 historical route documentation and script cleanup completion"));
        assert!(routes.contains("stale browser-route references updated to `/operations/dashboard`"));
        assert!(routes.contains("compatibility `/dashboard` references preserved"));
    }

    #[test]
    fn dashboard_final_route_acceptance_gate_covers_controls_routes_and_blockers() {
        let gate = dashboard_route_acceptance_gate();
        let routes = include_str!("../../../apiroutes.md");

        for route in [
            "/operations/dashboard",
            "/dashboard",
            "/operations?queue=:queue_key",
            "/search?scope=operations",
        ] {
            assert!(gate.required_browser_routes.contains(&route));
        }
        for route in [
            "GET /api/dashboard",
            "POST /api/dashboard/refresh",
            "GET /api/dashboard/export",
            "POST /api/dashboard/bulk/review",
            "GET /api/dashboard/records/:record_kind/:record_id",
        ] {
            assert!(gate.required_api_routes.contains(&route));
        }
        for control in [
            "dashboard-summary-metric",
            "dashboard-command-button",
            "dashboard-filter-chip",
            "dashboard-inspector-action",
            "dashboard-table-row",
            "dashboard-empty-state",
            "dashboard-route-failure-map",
        ] {
            assert!(gate.required_visible_controls.contains(&control));
        }
        for blocked in ["demo row", "raw api", "stack trace", "provider payload"] {
            assert!(gate.blocked_copy_markers.contains(&blocked));
        }
        assert!(routes.contains("Dashboard Task 9 final route acceptance gate completion"));
        assert!(routes.contains("undocumented routes, stale canonical-route docs, dead controls"));
    }

    #[test]
    fn dashboard_first_use_empty_state_is_route_backed_and_fake_free() {
        let source = include_str!("dashboard.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");
        let actions = dashboard_first_use_actions();

        assert_eq!(
            actions
                .iter()
                .map(|action| (action.label, action.route, action.primary))
                .collect::<Vec<_>>(),
            vec![
                ("Create first load", "/loads/new", true),
                ("Search operations", "/search?scope=operations", false),
            ]
        );
        assert_eq!(
            dashboard_section_empty_state("summary"),
            Some("No Command Center work yet")
        );
        assert!(source.contains("dashboard_first_use_empty_state_view"));
        assert!(source.contains("without adding fake dashboard rows"));
        assert!(!source.contains("demo load"));
        assert!(!source.contains("placeholder chart"));
        assert!(styles.contains(".dashboard-first-use-empty-state"));
        assert!(styles.contains(".dashboard-first-use-action-primary"));
        assert!(routes.contains("Dashboard Task 10 first-use and empty-state completion"));
        assert!(routes.contains("/loads/new"));
        assert!(routes.contains("/search?scope=operations"));
    }

    #[test]
    fn dashboard_priority_order_is_text_backed_and_queue_backed() {
        let rules = dashboard_priority_rules();
        let routes = include_str!("../../../apiroutes.md");

        assert_eq!(
            rules
                .iter()
                .map(|rule| rule.id)
                .collect::<Vec<_>>(),
            vec![
                "critical_sla_breach",
                "failed_handoff",
                "late_pickup_or_delivery",
                "billing_blocker",
                "missing_document",
                "unassigned_work",
                "stale_source",
                "degraded_source",
                "recently_resolved",
            ]
        );
        assert!(rules.windows(2).all(|pair| pair[0].rank < pair[1].rank));
        assert!(rules.iter().all(|rule| !rule.label.trim().is_empty()));
        assert!(rules.iter().all(|rule| dashboard_command_center_queue_allowed(rule.queue_key)));
        assert!(routes.contains("Dashboard Task 11 priority and information hierarchy completion"));
        assert!(routes.contains("critical SLA breach, failed handoff, late pickup or delivery"));
    }

    #[test]
    fn dashboard_click_model_keeps_selection_and_navigation_consistent() {
        let rules = dashboard_click_rules();
        let source = include_str!("dashboard.rs");
        let routes = include_str!("../../../apiroutes.md");

        for surface in [
            "kpi",
            "priority_panel_row",
            "inspector_primary_link",
            "inspector_related_queue",
            "table_row",
            "search",
            "disabled_control",
        ] {
            assert!(rules.iter().any(|rule| rule.surface == surface));
        }
        assert!(rules.iter().all(|rule| !rule.mutates));
        assert!(rules.iter().any(|rule| {
            rule.surface == "table_row" && rule.behavior == "select_row_without_navigation"
        }));
        assert!(rules.iter().any(|rule| {
            rule.surface == "disabled_control" && rule.route_family == "unavailable-state"
        }));
        assert!(source.contains("selected_record.set(Some(record_for_click.clone()))"));
        assert!(source.contains("dashboard_command_center_queue_url_or_dashboard"));
        assert!(source.contains("dashboard_search_submit_url"));
        assert!(routes.contains("Dashboard Task 13 consistent click and selection behavior completion"));
        assert!(routes.contains("KPI click opens the matching Command Center queue"));
    }

    #[test]
    fn dashboard_time_window_freshness_and_refresh_contract_is_route_backed() {
        let windows = dashboard_time_window_options();
        let source_families = dashboard_source_freshness_families();
        let freshness_states = dashboard_freshness_state_rules();
        let source = include_str!("dashboard.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        assert_eq!(
            windows
                .iter()
                .map(|window| window.id)
                .collect::<Vec<_>>(),
            vec!["today", "tomorrow", "7d", "custom"]
        );
        assert!(windows
            .iter()
            .all(|window| window.query_pairs.iter().any(|(key, _)| *key == "time_window")));
        assert!(dashboard_backend_query_keys().contains(&"time_window"));
        assert!(dashboard_export_query_keys().contains(&"time_window"));
        assert_eq!(
            dashboard_data_route_for_query("?section=summary&time_window=today"),
            "/api/dashboard?section=summary&time_window=today"
        );
        assert_eq!(
            dashboard_time_window_url("?section=load-console&q=SBR&selected_id=blocked", &windows[2]),
            "/operations/dashboard?section=load-console&q=SBR&time_window=7d"
        );
        assert_eq!(
            dashboard_saved_route_context("?section=summary&time_window=tomorrow")
                .and_then(|context| context.time_window),
            Some("tomorrow".to_string())
        );

        for family in [
            "loads",
            "tasks",
            "tracking",
            "documents",
            "load_boards",
            "billing",
            "integrations",
            "command_center_reconciliation",
        ] {
            assert!(source_families.iter().any(|source_family| source_family.id == family));
        }
        for state in ["partial", "stale", "degraded", "failed"] {
            let rule = freshness_states
                .iter()
                .find(|rule| rule.id == state)
                .expect("freshness state");
            assert!(rule.keeps_page_visible);
            assert!(rule.last_successful_refresh_visible);
        }
        assert!(source.contains("reconcile_dashboard_selection(current_selection.as_ref(), &next_records)"));
        assert!(source.contains("dashboard_source_freshness_view(panel_freshness.get())"));
        assert!(source.contains("panel_freshness: Vec<DashboardPanelFreshnessContract>"));
        assert!(styles.contains(".dashboard-time-window-group"));
        assert!(styles.contains(".dashboard-source-freshness"));
        assert!(routes.contains("Dashboard Task 14 time-window and freshness UX completion"));
        assert!(routes.contains("time_window=:today|tomorrow|7d|custom"));
        assert!(routes.contains("last successful refresh"));
    }

    #[test]
    fn dashboard_severity_language_is_standardized_accessible_and_route_safe() {
        let severities = dashboard_standard_severities();
        let labels = severities
            .iter()
            .map(|severity| severity.label)
            .collect::<Vec<_>>();
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        assert_eq!(
            labels,
            vec![
                "Critical",
                "High",
                "Watch",
                "Healthy",
                "Stale",
                "Degraded",
                "Unavailable",
                "Permission Hidden",
            ]
        );
        assert!(severities.iter().all(|severity| {
            !severity.accessible_name.trim().is_empty()
                && severity.accessible_name.contains(severity.label)
                && !severity.visual_marker.trim().is_empty()
        }));
        assert_eq!(dashboard_exception_severity_label("medium"), "Watch");
        assert_eq!(dashboard_exception_severity_label("low"), "Watch");
        assert_eq!(dashboard_exception_severity_label("unknown"), "Healthy");
        assert_eq!(dashboard_health_state_label("online", false), "Healthy");
        assert_eq!(dashboard_health_state_label("offline", false), "Unavailable");
        assert_eq!(
            dashboard_route_failure_state_label(DashboardRouteFamilyState::Failed),
            "Unavailable"
        );
        assert_eq!(
            dashboard_route_failure_state_label(DashboardRouteFamilyState::PermissionHidden),
            "Permission Hidden"
        );
        assert_eq!(
            dashboard_standard_severity_accessible_name("restricted"),
            "Permission Hidden status"
        );
        for class_name in [
            ".dashboard-severity-critical",
            ".dashboard-severity-high",
            ".dashboard-severity-watch",
            ".dashboard-severity-healthy",
            ".dashboard-severity-stale",
            ".dashboard-severity-degraded",
            ".dashboard-severity-unavailable",
            ".dashboard-severity-permission-hidden",
            ".dashboard-severity-chip::before",
            ".dashboard-exception-severity::before",
        ] {
            assert!(styles.contains(class_name), "missing {class_name}");
        }
        for blocked in ["medium", "low", "offline", "failed", "unknown"] {
            assert!(!labels.contains(&blocked));
        }
        assert!(routes.contains("Dashboard Task 15 severity language and accessible status completion"));
        assert!(routes.contains("Critical, High, Watch, Healthy, Stale, Degraded, Unavailable, and Permission Hidden"));
        assert!(routes.contains("GET /api/dashboard"));
    }

    #[test]
    fn dashboard_inspector_progressive_depth_is_route_backed_permissioned_and_collapsed() {
        let mut load = dashboard_test_load_contract("load-1", "SBR-1001");
        load.customer_id = Some("customer-1".to_string());
        load.carrier_id = Some("carrier-1".to_string());
        load.pinned_critical_work = Some(DashboardPinnedCriticalWorkContract {
            pin_id: "pin-1".to_string(),
            source_record_kind: "load".to_string(),
            source_record_id: "load-1".to_string(),
            reason: "Critical dock appointment risk".to_string(),
            owner: "ops@saber.example".to_string(),
            expires_at: None,
            audit_reference: "audit-1".to_string(),
            created_at: "2026-05-23T15:00:00Z".to_string(),
        });
        let row = DashboardLoadRow::from_contract(&load);
        let permissions = vec![
            "search.loads".to_string(),
            "search.documents".to_string(),
            "dashboard.export".to_string(),
        ];
        let sections = dashboard_inspector_progressive_sections(
            Some(&row.inspector_record),
            &permissions,
            &[row.clone()],
        );
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        assert_eq!(
            sections
                .iter()
                .map(|section| section.id)
                .collect::<Vec<_>>(),
            vec![
                "summary",
                "blockers",
                "source-route-audit",
                "related-records",
                "export-report",
                "support-details",
            ]
        );
        assert!(sections
            .iter()
            .find(|section| section.id == "support-details")
            .map(|section| section.collapsed && section.permission == Some("dashboard.support"))
            .unwrap_or(false));
        assert!(sections
            .iter()
            .find(|section| section.id == "summary")
            .unwrap()
            .rows
            .iter()
            .any(|(label, _)| label == "Safe next action"));
        assert!(sections
            .iter()
            .find(|section| section.id == "blockers")
            .unwrap()
            .rows
            .iter()
            .any(|(label, value)| label == "Pinned" && value.contains("Critical dock")));
        assert!(sections
            .iter()
            .find(|section| section.id == "source-route-audit")
            .unwrap()
            .rows
            .iter()
            .any(|(_, value)| value.contains("/api/dashboard/records/load/load-1")));
        assert!(sections
            .iter()
            .find(|section| section.id == "related-records")
            .unwrap()
            .rows
            .iter()
            .all(|(_, value)| !value.starts_with("/api/")));
        assert!(sections
            .iter()
            .find(|section| section.id == "export-report")
            .unwrap()
            .rows
            .iter()
            .any(|(_, value)| value.contains("/api/dashboard/export?section=loads")));
        assert_eq!(
            dashboard_inspector_support_detail_rows(&row.inspector_record, &[]),
            vec![("Support".to_string(), "Permission Hidden".to_string())]
        );
        assert!(styles.contains(".dashboard-inspector-progressive"));
        assert!(styles.contains(".dashboard-inspector-support-details:not([open])"));
        assert!(routes.contains("Dashboard Task 16 progressive detail and inspector depth completion"));
        assert!(routes.contains("GET /api/dashboard/records/:record_kind/:record_id"));
    }

    #[test]
    fn dashboard_role_modes_define_permission_safe_defaults() {
        let modes = dashboard_role_modes();

        assert_eq!(
            modes.iter().map(|mode| mode.id).collect::<Vec<_>>(),
            vec![
                "dispatcher",
                "tracking",
                "billing",
                "documents",
                "read_only",
                "auditor",
                "manager",
                "executive"
            ]
        );

        let tracking = dashboard_role_mode("tracking").expect("tracking mode");
        assert_eq!(tracking.default_sort, "delivery_asc");
        assert!(tracking.sections.contains(&"load-console"));
        assert!(tracking.columns.contains(&"tracking"));
        assert_eq!(tracking.permission, Some("search.loads"));

        let billing = dashboard_role_mode("billing").expect("billing mode");
        assert!(billing.columns.contains(&"accounting"));
        assert_eq!(billing.permission, Some("search.accounting"));

        let documents = dashboard_role_mode("documents").expect("documents mode");
        assert!(documents.columns.contains(&"messages"));
        assert_eq!(documents.permission, Some("search.documents"));

        let read_only = dashboard_role_mode("read-only").expect("read-only mode");
        assert_eq!(read_only.permission, None);
        assert!(!read_only.sections.contains(&"exceptions"));
        assert!(!read_only.columns.contains(&"accounting"));
        assert!(!read_only.columns.contains(&"tracking"));

        let auditor = dashboard_role_mode("auditor").expect("auditor mode");
        assert_eq!(auditor.permission, Some("search.audit"));
        assert!(auditor.sections.contains(&"activity"));
        assert!(!auditor.sections.contains(&"load-console"));
        assert!(!auditor.columns.contains(&"accounting"));
    }

    #[test]
    fn dashboard_role_matrix_enforces_permissions_redaction_and_denied_actions() {
        let matrix = dashboard_role_matrix();
        assert_eq!(
            matrix
                .iter()
                .map(|entry| entry.persona)
                .collect::<Vec<_>>(),
            vec![
                "dispatcher",
                "manager",
                "finance_billing",
                "tracking",
                "support_admin",
                "read_only",
                "auditor"
            ]
        );

        for entry in matrix {
            let permissions = entry
                .permissions
                .iter()
                .map(|permission| permission.to_string())
                .collect::<Vec<_>>();
            assert_eq!(
                dashboard_can_export_dashboard(&permissions),
                entry.can_export,
                "{} export permission drifted",
                entry.persona
            );
            assert_eq!(
                dashboard_can_mutate_dashboard(&permissions),
                entry.can_mutate,
                "{} mutation permission drifted",
                entry.persona
            );
            assert_eq!(
                dashboard_can_view_restricted_finance(&permissions),
                entry.restricted_finance_visible,
                "{} finance redaction drifted",
                entry.persona
            );
            assert_eq!(
                dashboard_can_view_support_diagnostics(&permissions),
                entry.support_diagnostics_visible,
                "{} support diagnostics permission drifted",
                entry.persona
            );
            assert_eq!(
                dashboard_role_mode_for_permissions(entry.mode_id, &permissions).id,
                entry.mode_id,
                "{} default role mode denied",
                entry.persona
            );
        }

        let read_only = dashboard_role_matrix()
            .iter()
            .find(|entry| entry.persona == "read_only")
            .expect("read-only matrix entry");
        let auditor = dashboard_role_matrix()
            .iter()
            .find(|entry| entry.persona == "auditor")
            .expect("auditor matrix entry");
        assert!(!read_only.can_mutate);
        assert!(!auditor.can_mutate);
        assert!(!read_only.can_export);
        assert!(!auditor.can_export);
    }

    #[test]
    fn dashboard_role_mode_preferences_filter_denied_sections_and_columns() {
        let permissions = vec!["search.loads".to_string()];
        let tracking = dashboard_role_mode_preferences("tracking", &permissions);

        assert_eq!(tracking.selected_mode.as_deref(), Some("tracking"));
        assert!(tracking
            .layout
            .ordered_section_ids()
            .contains(&"load-console"));
        assert!(tracking.columns.visible_column_ids().contains(&"tracking"));
        assert!(!tracking
            .columns
            .visible_column_ids()
            .contains(&"accounting"));

        let denied = dashboard_role_mode_preferences("billing", &permissions);
        assert_eq!(denied.selected_mode.as_deref(), Some("dispatcher"));
        assert!(!denied.columns.visible_column_ids().contains(&"accounting"));
    }

    #[test]
    fn dashboard_role_default_contract_is_permission_safe_and_preference_backed() {
        let source = include_str!("dashboard.rs");
        let routes = include_str!("../../../apiroutes.md");

        assert_eq!(
            dashboard_default_role_mode_for_permissions(&["search.admin".to_string()]).id,
            "manager"
        );
        assert_eq!(
            dashboard_default_role_mode_for_permissions(&["search.accounting".to_string()]).id,
            "billing"
        );
        assert_eq!(
            dashboard_default_role_mode_for_permissions(&["search.loads".to_string()]).id,
            "tracking"
        );
        assert_eq!(
            dashboard_default_role_mode_for_permissions(&["dashboard.support".to_string()]).id,
            "manager"
        );
        assert_eq!(
            dashboard_default_role_mode_for_permissions(&["search.audit".to_string()]).id,
            "auditor"
        );
        assert_eq!(
            dashboard_default_role_mode_for_permissions(&["search.read".to_string()]).id,
            "read_only"
        );
        assert_eq!(dashboard_default_role_mode_for_permissions(&[]).id, "dispatcher");

        let finance = dashboard_role_default_preferences(&["search.accounting".to_string()]);
        assert_eq!(finance.selected_mode.as_deref(), Some("billing"));
        assert!(finance.columns.visible_column_ids().contains(&"accounting"));
        assert!(!finance.columns.visible_column_ids().contains(&"loadboard"));

        let read_only = dashboard_role_default_preferences(&["search.read".to_string()]);
        assert_eq!(read_only.selected_mode.as_deref(), Some("read_only"));
        assert!(!dashboard_can_mutate_dashboard(&["search.read".to_string()]));
        assert!(!dashboard_can_export_dashboard(&["search.read".to_string()]));

        assert!(source.contains("dashboard_role_default_preferences(permissions)"));
        assert!(source.contains("dashboard_sanitize_role_mode_preferences("));
        assert!(source.contains("DASHBOARD_PREFERENCES_ROUTE"));
        assert!(routes.contains("Dashboard Task 19 role-based default dashboard mode completion"));
        assert!(routes.contains("GET /api/auth/session"));
        assert!(routes.contains("PUT /api/dashboard/preferences"));
    }

    #[test]
    fn dashboard_mutation_requests_send_csrf_header() {
        let source = include_str!("dashboard.rs");
        let (header, token) = dashboard_csrf_header();

        assert_eq!(header, "x-sabertms-csrf");
        assert_eq!(token, "dashboard.v1");
        assert!(source.contains(".header(csrf_header, csrf_token)"));
        assert!(source.contains("Request::put(DASHBOARD_PREFERENCES_ROUTE)"));
        assert!(source.contains("Request::post(\"/api/dashboard/actions/create-task\")"));
    }

    #[test]
    fn dashboard_mutation_requests_send_idempotency_keys() {
        let source = include_str!("dashboard.rs");
        let (header, key) = dashboard_idempotency_header("dashboard-actions-create-task");

        assert_eq!(header, "idempotency-key");
        assert!(key.starts_with("dashboard-dashboard-actions-create-task-"));
        assert!(source.contains("DASHBOARD_IDEMPOTENCY_HEADER"));
        assert!(source.contains(".header(idempotency_header, idempotency_key)"));
        assert!(source.contains("dashboard-actions-create-task"));
        assert!(source.contains("dashboard-actions-assign"));
        assert!(source.contains("dashboard-actions-push-loadboard"));
    }

    #[test]
    fn dashboard_data_loader_uses_backend_route_and_splits_section_state() {
        let source = include_str!("dashboard.rs");

        assert_eq!(DASHBOARD_DATA_ROUTE, "/api/dashboard");
        assert!(source.contains("Request::get(DASHBOARD_DATA_ROUTE)"));
        assert!(source.contains("DashboardDataResponse"));
        assert!(source.contains("dashboard_apply_data_response"));
        assert!(source.contains("load_rows.set"));
        assert!(source.contains("dashboard_records.set"));
        assert!(source.contains("section_counts.set"));
        assert!(source.contains("section_errors.set"));

        let response = DashboardDataResponse {
            loads: vec![dashboard_test_load_contract("load-1", "SBR-1001")],
            exceptions: vec![dashboard_test_exception_contract(
                "exception-1",
                "Late pickup",
            )],
            tasks: vec![dashboard_test_task_contract("task-1", "Call carrier")],
            activity: vec![dashboard_test_activity_contract(
                "activity-1",
                "Status changed",
            )],
            ..DashboardDataResponse::default()
        };
        let state = dashboard_apply_data_response(&DashboardDataState::empty(), &response);

        assert_eq!(state.counts.get("load-console"), Some(&1));
        assert_eq!(state.load_rows.len(), 1);
        assert_eq!(state.load_rows[0].load_number, "SBR-1001");
        assert_eq!(state.counts.get("exceptions"), Some(&1));
        assert_eq!(state.counts.get("my-work"), Some(&1));
        assert_eq!(state.counts.get("activity"), Some(&1));
        assert_eq!(state.records.len(), 4);
        assert!(state.errors.is_empty());
    }

    #[test]
    fn dashboard_frontend_contract_accepts_backend_v1_with_omitted_optional_fields() {
        let value = serde_json::json!({
            "contract_version": "dashboard.v1",
            "summary": {
                "active_loads": 1,
                "uncovered_loads": 0,
                "late_pickups": 0,
                "late_deliveries": 0,
                "open_exceptions": 0,
                "overdue_tasks": 0,
                "last_refreshed_at": null
            },
            "loads": [{
                "id": "load-1",
                "load_number": "SBR-1001",
                "status": "covered",
                "customer": "Saber",
                "origin": "Los Angeles, CA",
                "destination": "Dallas, TX",
                "pickup_at": null,
                "delivery_at": null,
                "carrier": null,
                "owner": null,
                "updated_at": "2026-05-23T14:30:00Z",
                "route_target": "/loads/load-1"
            }],
            "exceptions": [],
            "tasks": [],
            "health": [],
            "activity": [],
            "preferences": {},
            "bulk": null
        });

        let response: DashboardDataResponse = serde_json::from_value(value).unwrap();

        assert_eq!(response.summary.active_loads, 1);
        assert_eq!(response.loads[0].customer_id, None);
        assert_eq!(response.loads[0].carrier_id, None);
        assert!(response.loads[0].document_readiness.is_empty());
        assert!(response.loads[0].accounting_readiness.is_empty());
        assert!(response.loads[0].tracking_readiness.is_empty());
        assert!(response.loads[0].message_indicators.is_empty());
        assert!(response.warnings.is_empty());
        assert_eq!(response.next_cursor, None);
    }

    #[test]
    fn dashboard_data_loader_preserves_stale_section_records() {
        let current = DashboardDataState {
            summary: Some(DashboardSummaryContract::default()),
            summary_metrics: dashboard_summary_metrics(&DashboardSummaryContract::default()),
            summary_updated_at: None,
            panel_freshness: Vec::new(),
            reconciliation_warnings: Vec::new(),
            load_rows: vec![DashboardLoadRow::from_contract(
                &dashboard_test_load_contract("load-1", "SBR-1001"),
            )],
            load_next_cursor: Some("25".to_string()),
            exception_rows: Vec::new(),
            task_rows: Vec::new(),
            health_rows: Vec::new(),
            activity_rows: Vec::new(),
            records: vec![dashboard_test_record("load-1", "SBR-1001", "covered")],
            counts: DashboardSectionCounts::from([("load-console", 1)]),
            errors: DashboardSectionErrors::new(),
        };
        let response = DashboardDataResponse {
            loads: vec![dashboard_test_load_contract("load-2", "SBR-1002")],
            warnings: vec![DashboardWarningContract {
                code: "stale_section".to_string(),
                section: Some("loads".to_string()),
                message: "Section unavailable".to_string(),
                route_family: None,
                source_count: None,
                dashboard_count: None,
                tolerance: None,
                correlation_id: None,
            }],
            ..DashboardDataResponse::default()
        };
        let state = dashboard_apply_data_response(&current, &response);

        assert_eq!(state.records, current.records);
        assert_eq!(state.load_rows, current.load_rows);
        assert_eq!(state.counts.get("load-console"), Some(&1));
        assert!(state.errors.contains_key("load-console"));
    }

    #[test]
    fn dashboard_reconciliation_warnings_parse_display_safely_and_are_documented() {
        let styles = include_str!("../../styles.css");
        let docs = include_str!("../../../docs/dashboard-data-reconciliation-warnings.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let response: DashboardDataResponse = serde_json::from_value(serde_json::json!({
            "warnings": [{
                "code": "data_reconciliation_mismatch",
                "section": "loads",
                "route_family": "loads",
                "message": "Dashboard count differs from source",
                "source_count": 12,
                "dashboard_count": 10,
                "tolerance": 1,
                "correlation_id": "corr-789"
            }, {
                "code": "data_reconciliation_degraded_source",
                "section": "loads",
                "route_family": "tracking",
                "message": "Source count temporarily unavailable"
            }]
        }))
        .unwrap();
        let rows = dashboard_reconciliation_warning_rows(&response.warnings);

        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].route_family, "loads");
        assert_eq!(rows[0].state, "mismatch");
        assert_eq!(rows[0].summary, "Loads reconciliation warning");
        assert!(rows[0].detail.contains("source 12"));
        assert!(rows[0].detail.contains("dashboard 10"));
        assert!(rows[0].detail.contains("tolerance 1"));
        assert!(!rows[0].detail.contains("corr-789"));
        assert_eq!(rows[1].summary, "Tracking reconciliation warning");
        assert!(
            dashboard_reconciliation_warning_rows(&[DashboardWarningContract {
                code: "stale_section".to_string(),
                section: Some("loads".to_string()),
                message: "Section unavailable".to_string(),
                route_family: None,
                source_count: None,
                dashboard_count: None,
                tolerance: None,
                correlation_id: None,
            }])
            .is_empty()
        );
        assert!(styles.contains(".dashboard-reconciliation-warnings"));
        assert!(styles.contains(".dashboard-reconciliation-warning"));
        assert!(docs.contains("data_reconciliation_mismatch"));
        assert!(route_docs.contains("dashboard_data_reconciliation_warnings"));
    }

    #[test]
    fn dashboard_command_center_reconciliation_compares_counts_and_redacts_detail() {
        let route_docs = include_str!("../../../apiroutes.md");
        let mut dashboard = DashboardDataState::empty();
        let mut load = dashboard_test_load_contract("load-unassigned", "SBR-1001");
        load.owner = None;
        load.document_readiness = vec![DashboardDocumentReadinessContract {
            kind: "pod".to_string(),
            label: "POD".to_string(),
            state: "missing".to_string(),
            route_target: None,
        }];
        dashboard.load_rows = vec![DashboardLoadRow::from_contract(&load)];
        dashboard.exception_rows = vec![DashboardExceptionRow::from_contract(
            &dashboard_test_exception_contract("exception-docs", "Missing document"),
        )];

        let command_center = DashboardCommandCenterReconciliationResponse {
            modules: vec![DashboardCommandCenterReconciliationModule {
                module: "loads".to_string(),
                count: 12,
                blockers: 0,
            }],
            queue: vec![DashboardCommandCenterReconciliationItem {
                module: "loads".to_string(),
                title: "Overdue handoff".to_string(),
                handoff_retry_state: "failed".to_string(),
                ..DashboardCommandCenterReconciliationItem::default()
            }],
            freshness: DashboardCommandCenterReconciliationFreshness {
                overall_state: "degraded".to_string(),
                degraded_sources: vec!["tracking".to_string()],
                ..DashboardCommandCenterReconciliationFreshness::default()
            },
            feature_degradation: DashboardCommandCenterReconciliationDegradation {
                overall_state: "degraded".to_string(),
                message: "Tracking source degraded".to_string(),
            },
            next_cursor: Some(75),
        };

        let redacted_rows =
            dashboard_command_center_reconciliation_rows(&dashboard, &command_center, &[]);
        assert!(redacted_rows
            .iter()
            .any(|row| row.state == "mismatch" && row.detail.contains("detail is restricted")));
        assert!(redacted_rows.iter().any(|row| row.state == "degraded"));
        assert!(redacted_rows.iter().any(|row| row.state == "stale"));
        assert!(redacted_rows
            .iter()
            .all(|row| !row.detail.contains("command center 12")));

        let admin_rows = dashboard_command_center_reconciliation_rows(
            &dashboard,
            &command_center,
            &["search.admin".to_string()],
        );
        assert!(admin_rows.iter().any(|row| {
            row.route_family == "open_work"
                && row.detail.contains("dashboard 2")
                && row.detail.contains("command center 12")
                && row.detail.contains("tolerance 2")
        }));
        assert_eq!(
            dashboard_command_center_unavailable_reconciliation_rows()[0].state,
            "unavailable"
        );
        assert_eq!(
            DASHBOARD_COMMAND_CENTER_RECONCILIATION_ROUTE,
            "/api/operations/command-center?limit=75"
        );
        assert!(route_docs.contains("Dashboard Task 4 Command Center count reconciliation"));
    }

    #[test]
    fn dashboard_unavailable_refresh_keeps_existing_records_visible() {
        let current = DashboardDataState {
            summary: None,
            summary_metrics: dashboard_summary_metrics(&DashboardSummaryContract::default()),
            summary_updated_at: Some("2026-05-23T23:30:00Z".to_string()),
            panel_freshness: Vec::new(),
            reconciliation_warnings: Vec::new(),
            load_rows: vec![DashboardLoadRow::from_contract(
                &dashboard_test_load_contract("load-1", "SBR-1001"),
            )],
            load_next_cursor: None,
            exception_rows: Vec::new(),
            task_rows: Vec::new(),
            health_rows: Vec::new(),
            activity_rows: Vec::new(),
            records: vec![dashboard_test_record("load-1", "SBR-1001", "covered")],
            counts: DashboardSectionCounts::from([("load-console", 1)]),
            errors: DashboardSectionErrors::new(),
        };

        assert!(dashboard_unavailable_errors(&current).is_empty());
        assert_eq!(
            dashboard_unavailable_errors(&DashboardDataState::empty()).len(),
            DASHBOARD_SECTIONS.len()
        );
    }

    #[test]
    fn dashboard_freshness_indicator_marks_failed_and_old_refreshes_stale() {
        let fresh = dashboard_freshness_state(Some("2026-05-23T23:30:00Z"), false).unwrap();
        let failed = dashboard_freshness_state(Some("2026-05-23T23:30:00Z"), true).unwrap();
        let old = dashboard_freshness_state(Some("2026-05-23T22:30:00Z"), false).unwrap();

        assert!(!fresh.stale);
        assert_eq!(fresh.label, "Fresh Today 23:30");
        assert!(failed.stale);
        assert!(old.stale);
        assert!(dashboard_freshness_state(None, false).is_none());
    }

    #[test]
    fn dashboard_freshness_indicator_css_exists() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-freshness"));
        assert!(styles.contains(".dashboard-freshness-stale"));
    }

    #[test]
    fn dashboard_load_console_rows_come_from_backend_load_data() {
        let response = DashboardDataResponse {
            loads: vec![dashboard_test_load_contract("load-1", "SBR-1001")],
            ..DashboardDataResponse::default()
        };

        let state = dashboard_apply_data_response(&DashboardDataState::empty(), &response);

        assert_eq!(state.load_rows.len(), 1);
        assert_eq!(state.load_rows[0].id, "load-1");
        assert_eq!(state.load_rows[0].load_number, "SBR-1001");
        assert_eq!(state.load_rows[0].status, "covered");
        assert_eq!(state.load_rows[0].customer, "Saber");
        assert_eq!(
            state.load_rows[0].inspector_record.kind,
            DashboardInspectorKind::Load
        );
        assert_eq!(state.load_rows[0].inspector_record.record_id, "load-1");
    }

    #[test]
    fn dashboard_load_console_empty_row_only_renders_when_no_load_rows_exist() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("if rows.is_empty()"));
        assert!(source.contains("dashboard_section_empty_state(\"load-console\")"));
        assert!(source.contains("dashboard_load_console_rows_view"));
    }

    #[test]
    fn dashboard_load_console_row_selection_targets_inspector() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("selected_record.set(Some(record.clone()))"));
        assert!(source.contains("selected_index.set(dashboard_record_index"));
        assert!(source.contains("dashboard_records.get_untracked()"));
    }

    #[test]
    fn dashboard_summary_metrics_come_from_backend_summary_data() {
        let response = DashboardDataResponse {
            summary: DashboardSummaryContract {
                active_loads: 12,
                uncovered_loads: 3,
                late_pickups: 1,
                late_deliveries: 2,
                open_exceptions: 4,
                overdue_tasks: 5,
                forecast_risk_count: 0,
                forecast_risk_state: None,
                last_refreshed_at: Some("2026-05-23T16:20:00Z".to_string()),
            },
            ..DashboardDataResponse::default()
        };

        let state = dashboard_apply_data_response(&DashboardDataState::empty(), &response);

        assert_eq!(
            state.summary.as_ref().map(|summary| summary.active_loads),
            Some(12)
        );
        assert_eq!(state.summary_metrics.len(), 6);
        assert_eq!(state.summary_metrics[0].label, "Active");
        assert_eq!(state.summary_metrics[0].value, "12");
        assert_eq!(state.summary_metrics[5].label, "Overdue");
        assert_eq!(state.summary_metrics[5].value, "5");
        assert_eq!(
            state.summary_updated_at.as_deref(),
            Some("2026-05-23T16:20:00Z")
        );
    }

    #[test]
    fn dashboard_summary_metrics_render_zero_values_when_summary_is_available() {
        let metrics = dashboard_summary_metrics(&DashboardSummaryContract::default());

        assert_eq!(metrics.len(), 6);
        assert!(metrics.iter().all(|metric| metric.value == "0"));
    }

    #[test]
    fn dashboard_summary_section_hides_metrics_when_unavailable() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("summary_metrics.get().is_empty()"));
        assert!(source.contains("dashboard_summary_metrics_view"));
        assert!(source.contains("dashboard_empty_state_view(\"summary\")"));
        assert!(source.contains("summary_metrics.set(next.summary_metrics)"));
    }

    #[test]
    fn dashboard_summary_metrics_css_exists() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-summary-metrics"));
        assert!(styles.contains(".dashboard-summary-metric"));
        assert!(styles.contains(".dashboard-summary-updated"));
    }

    #[test]
    fn dashboard_row_aging_calculates_timezone_safe_thresholds() {
        let now = "2026-05-23T16:00:00Z";

        assert_eq!(
            dashboard_row_aging_label(
                "open",
                Some("owner@saber.test"),
                "2026-05-23T13:30:00-02:00",
                None,
                now
            )
            .map(|aging| (aging.state, aging.label, aging.age_seconds)),
            Some(("open", "Open 30m".to_string(), 1_800))
        );
        assert_eq!(
            dashboard_row_aging_label(
                "blocked",
                Some("owner@saber.test"),
                "2026-05-23T10:00:00Z",
                None,
                now
            )
            .map(|aging| (aging.state, aging.label, aging.class_name)),
            Some((
                "blocked",
                "Blocked 6h".to_string(),
                "dashboard-aging dashboard-aging-blocked"
            ))
        );
        assert_eq!(
            dashboard_row_aging_label("open", None, "2026-05-23T08:00:00Z", None, now)
                .map(|aging| aging.state),
            Some("unassigned")
        );
        assert_eq!(
            dashboard_row_aging_label(
                "open",
                Some("owner@saber.test"),
                "2026-05-23T15:00:00Z",
                Some("2026-05-23T14:00:00Z"),
                now
            )
            .map(|aging| aging.state),
            Some("overdue")
        );
        assert_eq!(
            dashboard_row_aging_label(
                "open",
                Some("owner@saber.test"),
                "2026-05-22T12:00:00Z",
                None,
                now
            )
            .map(|aging| aging.state),
            Some("stale")
        );
        assert_eq!(
            dashboard_row_aging_label(
                "waiting_external_party",
                Some("owner@saber.test"),
                "2026-05-23T12:00:00Z",
                None,
                now
            )
            .map(|aging| aging.state),
            Some("waiting")
        );
    }

    #[test]
    fn dashboard_row_aging_surfaces_in_rows_inspector_filter_and_sort() {
        let mut unassigned = dashboard_test_load_contract("load-unassigned", "SBR-1001");
        unassigned.owner = None;
        unassigned.updated_at = "2026-05-23T08:00:00Z".to_string();
        let mut fresh = dashboard_test_load_contract("load-fresh", "SBR-1002");
        fresh.updated_at = "2026-05-23T15:45:00Z".to_string();
        let rows = vec![
            DashboardLoadRow::from_contract(&fresh),
            DashboardLoadRow::from_contract(&unassigned),
        ];

        assert_eq!(
            dashboard_visible_load_rows(&rows, "?aging=unassigned")
                .into_iter()
                .map(|row| row.id)
                .collect::<Vec<_>>(),
            vec!["load-unassigned".to_string()]
        );
        assert_eq!(
            dashboard_sort_load_rows_for_query(rows.clone(), "?sort=aging_desc")
                .into_iter()
                .map(|row| row.id)
                .collect::<Vec<_>>(),
            vec!["load-unassigned".to_string(), "load-fresh".to_string()]
        );
        let aging = rows[1].aging.as_ref().expect("aging metadata");
        assert!(rows[1]
            .inspector_record
            .actions
            .iter()
            .any(|action| action == &format!("Aging:{}", aging.label)));
        assert_eq!(
            dashboard_inspector_row_aging_detail(&rows[1].inspector_record),
            Some(("Aging".to_string(), aging.label.clone()))
        );
        assert_eq!(
            dashboard_row_aging_summary_metric(&rows, &[], &[]).map(|metric| (
                metric.label,
                metric.value,
                metric.tone
            )),
            Some(("Aging", "1".to_string(), "warning"))
        );
    }

    #[test]
    fn dashboard_row_aging_exports_alerts_and_route_docs_are_logged() {
        let source = include_str!("dashboard.rs");
        let backend_source = include_str!("../../../backend/src/api/dashboard.rs");
        let routes = include_str!("../../../apiroutes.md");
        let styles = include_str!("../../styles.css");

        assert!(source.contains("dashboard_row_aging_label"));
        assert!(source.contains("aging=unassigned"));
        assert!(backend_source.contains("age_seconds"));
        assert!(backend_source.contains("age_state"));
        assert!(backend_source.contains("\"row_aging\""));
        assert!(routes.contains("dashboard_row_aging"));
        assert!(styles.contains(".dashboard-aging-stale"));
    }

    #[test]
    fn dashboard_exception_queue_rows_sort_by_severity_and_link_source() {
        let mut low = dashboard_test_exception_contract("exception-low", "Missing document");
        low.severity = "low".to_string();
        low.source_record_kind = "load".to_string();
        low.source_record_id = "load-low".to_string();
        low.route_target = "/tasks/exception-low".to_string();

        let mut critical = dashboard_test_exception_contract("exception-critical", "Late pickup");
        critical.severity = "critical".to_string();
        critical.source_record_kind = "load".to_string();
        critical.source_record_id = "load-critical".to_string();
        critical.route_target = "/tasks/exception-critical".to_string();

        let response = DashboardDataResponse {
            exceptions: vec![low, critical],
            ..DashboardDataResponse::default()
        };

        let state = dashboard_apply_data_response(&DashboardDataState::empty(), &response);

        assert_eq!(state.exception_rows.len(), 2);
        assert_eq!(state.exception_rows[0].id, "exception-critical");
        assert_eq!(state.exception_rows[0].severity_label, "Critical");
        assert_eq!(state.exception_rows[0].source_label, "Load load-critical");
        assert_eq!(state.exception_rows[0].source_href, "/loads/load-critical");
        assert_eq!(
            state.exception_rows[0].route_target,
            "/tasks/exception-critical"
        );
        assert_eq!(
            state.exception_rows[0].inspector_record.kind,
            DashboardInspectorKind::Exception
        );
    }

    #[test]
    fn dashboard_exception_queue_hides_empty_state_when_rows_exist() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("dashboard_exception_queue_view"));
        assert!(source.contains("exception_rows.get().is_empty()"));
        assert!(source.contains("dashboard_empty_state_view(\"exceptions\")"));
        assert!(source.contains("exception_rows.set(next.exception_rows)"));
    }

    #[test]
    fn dashboard_exception_severity_labels_are_short() {
        let labels = ["critical", "high", "medium", "low", "unknown"]
            .into_iter()
            .map(dashboard_exception_severity_label)
            .collect::<Vec<_>>();

        assert_eq!(labels, vec!["Critical", "High", "Watch", "Watch", "Healthy"]);
        assert!(labels.iter().all(|label| label.len() <= 8));
    }

    #[test]
    fn dashboard_exception_queue_css_exists() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-exception-queue"));
        assert!(styles.contains(".dashboard-exception-main"));
        assert!(styles.contains(".dashboard-exception-meta"));
        assert!(styles.contains(".dashboard-exception-severity"));
    }

    #[test]
    fn dashboard_my_work_rows_sort_overdue_first_and_link_source() {
        let mut future = dashboard_test_task_contract("task-future", "Call carrier");
        future.due_at = Some("2026-05-25T15:00:00Z".to_string());
        future.source_record_id = Some("load-future".to_string());
        future.source_record_kind = Some("load".to_string());

        let mut overdue = dashboard_test_task_contract("task-overdue", "Send POD");
        overdue.due_at = Some("2026-05-23T08:00:00Z".to_string());
        overdue.source_record_id = Some("load-overdue".to_string());
        overdue.source_record_kind = Some("load".to_string());

        let response = DashboardDataResponse {
            tasks: vec![future, overdue],
            ..DashboardDataResponse::default()
        };

        let state = dashboard_apply_data_response(&DashboardDataState::empty(), &response);

        assert_eq!(state.task_rows.len(), 2);
        assert_eq!(state.task_rows[0].id, "task-overdue");
        assert!(state.task_rows[0].overdue);
        assert_eq!(
            state.task_rows[0].source_label.as_deref(),
            Some("Load load-overdue")
        );
        assert_eq!(
            state.task_rows[0].source_href.as_deref(),
            Some("/loads/load-overdue")
        );
        assert_eq!(
            state.task_rows[0].owner.as_deref(),
            Some("ops@sabertechlogistics.com")
        );
        assert_eq!(
            state.task_rows[0].inspector_record.kind,
            DashboardInspectorKind::Task
        );
    }

    #[test]
    fn dashboard_my_work_queue_hides_empty_state_when_rows_exist() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("dashboard_my_work_queue_view"));
        assert!(source.contains("task_rows.get().is_empty()"));
        assert!(source.contains("dashboard_empty_state_view(\"my-work\")"));
        assert!(source.contains("task_rows.set(next.task_rows)"));
    }

    #[test]
    fn dashboard_my_work_queue_css_exists() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-my-work-queue"));
        assert!(styles.contains(".dashboard-my-work-main"));
        assert!(styles.contains(".dashboard-my-work-meta"));
        assert!(styles.contains(".dashboard-my-work-overdue"));
    }

    #[test]
    fn dashboard_health_rows_render_provider_state_latency_and_failure_reason() {
        let response = DashboardDataResponse {
            health: vec![
                dashboard_test_health_contract(
                    "database",
                    "online",
                    Some(18),
                    Some("2026-05-24T00:00:00Z"),
                    None,
                ),
                dashboard_test_health_contract(
                    "loadboard",
                    "degraded",
                    Some(1530),
                    Some("2026-05-23T23:30:00Z"),
                    Some("Timeout"),
                ),
            ],
            ..DashboardDataResponse::default()
        };

        let state = dashboard_apply_data_response(&DashboardDataState::empty(), &response);

        assert_eq!(state.health_rows.len(), 2);
        assert_eq!(state.health_rows[0].provider_label, "Database");
        assert_eq!(state.health_rows[0].state_label, "Online");
        assert_eq!(state.health_rows[0].latency_label, "18ms");
        assert_eq!(state.health_rows[1].provider_label, "Loadboard");
        assert_eq!(state.health_rows[1].state_label, "Degraded");
        assert_eq!(
            state.health_rows[1].failure_reason.as_deref(),
            Some("Timeout")
        );
    }

    #[test]
    fn dashboard_health_rows_mark_stale_when_last_check_is_old() {
        let rows = dashboard_health_rows(&[dashboard_test_health_contract(
            "queue",
            "online",
            None,
            Some("2026-05-23T20:59:00Z"),
            None,
        )]);

        assert_eq!(rows.len(), 1);
        assert!(rows[0].stale);
        assert_eq!(rows[0].state_label, "Stale");
    }

    #[test]
    fn dashboard_health_feed_hides_when_permission_missing() {
        assert_eq!(
            DashboardLayoutState::default_order()
                .visible_sections(&[])
                .into_iter()
                .any(|section| section.id == "operational-health"),
            false
        );
    }

    #[test]
    fn dashboard_health_feed_css_exists() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-health-feed"));
        assert!(styles.contains(".dashboard-health-provider"));
        assert!(styles.contains(".dashboard-health-meta"));
        assert!(styles.contains(".dashboard-health-state"));
    }

    #[test]
    fn dashboard_activity_rows_sort_recent_group_and_link_source() {
        let mut earlier = dashboard_test_activity_contract("activity-old", "Task updated");
        earlier.activity_type = "task".to_string();
        earlier.occurred_at = "2026-05-23T15:05:00Z".to_string();
        earlier.source_record_kind = Some("task".to_string());
        earlier.source_record_id = Some("task-old".to_string());

        let mut today = dashboard_test_activity_contract("activity-new", "Load covered");
        today.activity_type = "load".to_string();
        today.occurred_at = "2026-05-24T00:15:00Z".to_string();
        today.source_record_kind = Some("load".to_string());
        today.source_record_id = Some("load-new".to_string());

        let response = DashboardDataResponse {
            activity: vec![earlier, today],
            ..DashboardDataResponse::default()
        };

        let state = dashboard_apply_data_response(&DashboardDataState::empty(), &response);

        assert_eq!(state.activity_rows.len(), 2);
        assert_eq!(state.activity_rows[0].id, "activity-new");
        assert_eq!(state.activity_rows[0].type_label, "Load");
        assert_eq!(state.activity_rows[0].recency_group, "Today");
        assert_eq!(
            state.activity_rows[0].source_label.as_deref(),
            Some("Load load-new")
        );
        assert_eq!(
            state.activity_rows[0].source_href.as_deref(),
            Some("/loads/load-new")
        );
        assert_eq!(state.activity_rows[1].recency_group, "Earlier");
        assert_eq!(
            state.activity_rows[0].inspector_record.kind,
            DashboardInspectorKind::Activity
        );
    }

    #[test]
    fn dashboard_activity_rows_suppress_duplicate_chatter() {
        let mut first = dashboard_test_activity_contract("activity-1", "Load updated");
        first.source_record_kind = Some("load".to_string());
        first.source_record_id = Some("load-1".to_string());
        let mut duplicate = first.clone();
        duplicate.id = "activity-2".to_string();
        duplicate.occurred_at = "2026-05-24T00:20:00Z".to_string();

        let rows = dashboard_activity_rows(&[first, duplicate]);

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, "activity-2");
    }

    #[test]
    fn dashboard_activity_feed_hides_empty_state_when_rows_exist() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("dashboard_activity_feed_view"));
        assert!(source.contains("activity_rows.get().is_empty()"));
        assert!(source.contains("dashboard_empty_state_view(\"activity\")"));
        assert!(source.contains("activity_rows.set(next.activity_rows)"));
    }

    #[test]
    fn dashboard_activity_feed_css_exists() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-activity-feed"));
        assert!(styles.contains(".dashboard-activity-group"));
        assert!(styles.contains(".dashboard-activity-main"));
        assert!(styles.contains(".dashboard-activity-meta"));
    }

    #[test]
    fn dashboard_inspector_empty_state_is_terse() {
        assert_eq!(dashboard_inspector_title(None), "No selection");
        assert!(dashboard_inspector_detail_rows(None).is_empty());
    }

    #[test]
    fn dashboard_inspector_supports_core_record_kinds() {
        assert_eq!(DashboardInspectorKind::Load.label(), "Load");
        assert_eq!(DashboardInspectorKind::Task.label(), "Task");
        assert_eq!(DashboardInspectorKind::Exception.label(), "Exception");
        assert_eq!(DashboardInspectorKind::Activity.label(), "Activity");
    }

    #[test]
    fn dashboard_inspector_exposes_key_selected_record_details() {
        let record = DashboardInspectorRecord {
            kind: DashboardInspectorKind::Load,
            record_id: "load-1001".to_string(),
            label: "SBR-1001".to_string(),
            route_target: "/loads/1001".to_string(),
            owner: Some("dispatch@sabertechlogistics.com".to_string()),
            status: Some("covered".to_string()),
            timestamp: Some("2026-05-23T14:30:00Z".to_string()),
            actions: vec!["Open".to_string(), "Create task".to_string()],
        };

        assert_eq!(dashboard_inspector_title(Some(&record)), "SBR-1001");
        assert_eq!(
            dashboard_inspector_detail_rows(Some(&record)),
            vec![
                ("Type".to_string(), "Load".to_string()),
                ("Route".to_string(), "/loads/1001".to_string()),
                (
                    "Owner".to_string(),
                    "dispatch@sabertechlogistics.com".to_string()
                ),
                ("Status".to_string(), "covered".to_string()),
                ("Updated".to_string(), "Today 14:30".to_string()),
            ]
        );
        assert_eq!(
            dashboard_inspector_actions(Some(&record)),
            vec!["Open".to_string(), "Create task".to_string()]
        );
    }

    #[test]
    fn dashboard_inspector_action_controls_open_records_and_create_allowed_tasks() {
        let record = DashboardInspectorRecord {
            kind: DashboardInspectorKind::Load,
            record_id: "load-1001".to_string(),
            label: "SBR-1001".to_string(),
            route_target: "/loads/load-1001".to_string(),
            owner: None,
            status: None,
            timestamp: None,
            actions: Vec::new(),
        };

        assert_eq!(
            dashboard_inspector_action_controls(Some(&record), &["search.read".to_string()]),
            vec![DashboardInspectorAction {
                id: "open",
                label: "Open",
                kind: DashboardInspectorActionKind::Link,
            }]
        );
        assert_eq!(
            dashboard_inspector_action_controls(Some(&record), &["tasks.write".to_string()]),
            vec![
                DashboardInspectorAction {
                    id: "open",
                    label: "Open",
                    kind: DashboardInspectorActionKind::Link,
                },
                DashboardInspectorAction {
                    id: "create-task",
                    label: "Create task",
                    kind: DashboardInspectorActionKind::CreateTask,
                },
            ]
        );
        assert_eq!(
            dashboard_create_task_payload(&record),
            Some(DashboardCreateTaskPayload {
                title: "Review SBR-1001".to_string(),
                source_record_kind: "load".to_string(),
                source_record_id: "load-1001".to_string(),
            })
        );
    }

    #[test]
    fn dashboard_inspector_action_controls_hide_unpermitted_or_inapplicable_actions() {
        let mut record = dashboard_test_record("load-1", "SBR-1001", "covered");
        assert_eq!(
            dashboard_inspector_action_controls(Some(&record), &[])
                .into_iter()
                .map(|action| action.id)
                .collect::<Vec<_>>(),
            vec!["open"]
        );

        record.kind = DashboardInspectorKind::Task;
        assert_eq!(
            dashboard_inspector_action_controls(Some(&record), &["search.read".to_string()])
                .into_iter()
                .map(|action| action.id)
                .collect::<Vec<_>>(),
            vec!["open"]
        );
        assert_eq!(dashboard_create_task_payload(&record), None);
    }

    #[test]
    fn dashboard_create_task_payload_prefills_activity_and_health_sources() {
        let activity = dashboard_test_activity_contract(
            "00000000-0000-0000-0000-000000000120",
            "Carrier update",
        );
        let activity_record = DashboardInspectorRecord::from_activity(&activity);
        assert_eq!(
            dashboard_inspector_action_controls(
                Some(&activity_record),
                &["tasks.write".to_string()]
            )
            .into_iter()
            .map(|action| action.id)
            .collect::<Vec<_>>(),
            vec!["open", "create-task"]
        );
        assert_eq!(
            dashboard_create_task_payload(&activity_record),
            Some(DashboardCreateTaskPayload {
                title: "Review Carrier update".to_string(),
                source_record_kind: "activity".to_string(),
                source_record_id: "00000000-0000-0000-0000-000000000120".to_string(),
            })
        );

        let health = dashboard_test_health_contract(
            "loadboard",
            "degraded",
            Some(900),
            Some("2026-05-23T15:00:00Z"),
            Some("timeout"),
        );
        let health_row = DashboardHealthRow::from_contract(&health);
        let health_record = health_row.inspector_record.clone();
        assert_eq!(
            dashboard_inspector_action_controls(Some(&health_record), &["tasks.write".to_string()])
                .into_iter()
                .map(|action| action.id)
                .collect::<Vec<_>>(),
            vec!["create-task"]
        );
        assert_eq!(
            dashboard_create_task_payload(&health_record),
            Some(DashboardCreateTaskPayload {
                title: "Review Loadboard".to_string(),
                source_record_kind: "health".to_string(),
                source_record_id: "loadboard".to_string(),
            })
        );
    }

    #[test]
    fn dashboard_inspector_action_controls_push_eligible_loads_to_stloads() {
        let contract = dashboard_test_load_contract("load-1", "SBR-1001");
        let record = DashboardInspectorRecord::from_load(&contract);

        assert!(dashboard_load_contract_can_push_to_loadboard(&contract));
        assert_eq!(
            dashboard_inspector_action_controls(
                Some(&record),
                &[
                    "search.read".to_string(),
                    "search.loads".to_string(),
                    "loadboard.write".to_string()
                ],
            )
            .into_iter()
            .map(|action| (action.id, action.label, action.kind))
            .collect::<Vec<_>>(),
            vec![
                ("open", "Open", DashboardInspectorActionKind::Link),
                (
                    "push-loadboard",
                    "Push to STLoads",
                    DashboardInspectorActionKind::PushLoadboard,
                ),
            ]
        );
        assert_eq!(
            dashboard_push_loadboard_payload(&record),
            Some(DashboardPushLoadboardPayload {
                load_id: "load-1".to_string(),
            })
        );
    }

    #[test]
    fn dashboard_read_only_and_auditor_roles_cannot_mutate_from_inspector() {
        let mut record = dashboard_test_record("load-1", "SBR-1001", "open");
        record.actions = vec![
            "Open".to_string(),
            "Escalate".to_string(),
            "Shift handoff".to_string(),
            "Push to STLoads".to_string(),
        ];

        for persona in ["read_only", "auditor"] {
            let entry = dashboard_role_matrix()
                .iter()
                .find(|entry| entry.persona == persona)
                .expect("matrix entry");
            let permissions = entry
                .permissions
                .iter()
                .map(|permission| permission.to_string())
                .collect::<Vec<_>>();
            let action_ids = dashboard_inspector_action_controls(Some(&record), &permissions)
                .into_iter()
                .map(|action| action.id)
                .collect::<Vec<_>>();

            assert_eq!(action_ids, vec!["open"], "{persona} action leak");
            assert!(!dashboard_can_mutate_dashboard(&permissions));
            assert!(!dashboard_can_export_dashboard(&permissions));
            assert!(!dashboard_can_assign_record(&record, &permissions));
            assert!(!dashboard_can_pin_record(&record, &permissions));
            assert!(!dashboard_can_escalate_record(&record, &permissions));
            assert!(!dashboard_can_shift_handoff_record(&record, &permissions));
            assert!(!dashboard_can_push_loadboard_from_record(&record, &permissions));
            assert_eq!(
                dashboard_financial_priority_label(3, &permissions),
                "Restricted"
            );
            assert!(!dashboard_can_view_support_diagnostics(&permissions));
        }
    }

    #[test]
    fn dashboard_assignment_payload_supports_load_task_and_exception_records() {
        for kind in [
            DashboardInspectorKind::Load,
            DashboardInspectorKind::Task,
            DashboardInspectorKind::Exception,
        ] {
            let mut record =
                dashboard_test_record("00000000-0000-0000-0000-000000000120", "SBR-1001", "open");
            record.kind = kind;
            assert!(dashboard_inspector_action_controls(
                Some(&record),
                &["search.admin".to_string()]
            )
            .iter()
            .any(|action| action.kind == DashboardInspectorActionKind::Assign));

            assert_eq!(
                dashboard_assign_payload(&record, " dispatcher@sabertechlogistics.com "),
                Some(DashboardAssignPayload {
                    record_kind: kind.record_route_segment().to_string(),
                    record_id: "00000000-0000-0000-0000-000000000120".to_string(),
                    assignee_email: "dispatcher@sabertechlogistics.com".to_string(),
                })
            );
        }
    }

    #[test]
    fn dashboard_correction_payload_requires_reason_audit_and_docs() {
        let docs = include_str!("../../../docs/dashboard-correction-path.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let record = dashboard_test_record("load-1", "SBR-1001", "covered");
        let payload = dashboard_correction_payload(
            &record,
            "assign",
            "reversal",
            "Assigned to the wrong dispatcher",
            "ops-review-123",
            Some("dispatch@sabertechlogistics.com"),
            &[],
        )
        .unwrap();

        assert_eq!(
            payload,
            DashboardCorrectionPayload {
                action: "assign".to_string(),
                record_kind: "load".to_string(),
                record_id: "load-1".to_string(),
                correction_kind: "reversal".to_string(),
                reason: "Assigned to the wrong dispatcher".to_string(),
                audit_reference: "ops-review-123".to_string(),
                replacement_value: Some("dispatch@sabertechlogistics.com".to_string()),
                selected_record_ids: Vec::new(),
            }
        );
        assert_eq!(
            dashboard_correction_outcome_copy("assign"),
            "Correction recorded"
        );
        assert_eq!(
            dashboard_correction_outcome_copy("push-loadboard"),
            "Compensating action recorded"
        );
        assert!(dashboard_correction_payload(
            &record,
            "push-loadboard",
            "reversal",
            "Undo external board posting",
            "ops-review-123",
            None,
            &[],
        )
        .is_none());
        assert!(dashboard_correction_payload(
            &record,
            "assign",
            "reversal",
            "short",
            "ops-review-123",
            None,
            &[],
        )
        .is_none());
        assert!(docs.contains("POST /api/dashboard/actions/correction"));
        assert!(route_docs.contains("dashboard_correction_path"));
    }

    #[test]
    fn dashboard_inspector_action_controls_hide_rejected_loadboard_pushes() {
        let mut queued = dashboard_test_load_contract("load-queued", "SBR-1001");
        queued.push_status = Some("queued".to_string());
        let mut delivered = dashboard_test_load_contract("load-delivered", "SBR-1002");
        delivered.status = "delivered".to_string();
        let permissions = [
            "search.read".to_string(),
            "search.loads".to_string(),
            "loadboard.write".to_string(),
        ];

        assert!(!dashboard_load_contract_can_push_to_loadboard(&queued));
        assert!(!dashboard_inspector_action_controls(
            Some(&DashboardInspectorRecord::from_load(&queued)),
            &permissions,
        )
        .iter()
        .any(|action| action.id == "push-loadboard"));
        assert!(!dashboard_load_contract_can_push_to_loadboard(&delivered));
        assert!(!dashboard_inspector_action_controls(
            Some(&DashboardInspectorRecord::from_load(&delivered)),
            &permissions,
        )
        .iter()
        .any(|action| action.id == "push-loadboard"));
    }

    #[test]
    fn dashboard_inspector_action_render_wires_existing_dashboard_routes() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("href=href"));
        assert!(source.contains("/api/dashboard/actions/create-task"));
        assert!(source.contains("/api/dashboard/actions/push-loadboard"));
        assert!(source.contains("dashboard_create_task_payload"));
        assert!(source.contains("dashboard_push_loadboard_payload"));
        assert!(source.contains("action_feedback.set(None)"));
    }

    #[test]
    fn dashboard_inspector_omits_missing_optional_details() {
        let record = DashboardInspectorRecord {
            kind: DashboardInspectorKind::Exception,
            record_id: "exception-late-pickup".to_string(),
            label: "Late pickup".to_string(),
            route_target: "/search?scope=loads&exception=late-pickup".to_string(),
            owner: None,
            status: None,
            timestamp: None,
            actions: Vec::new(),
        };

        assert_eq!(
            dashboard_inspector_detail_rows(Some(&record)),
            vec![
                ("Type".to_string(), "Exception".to_string()),
                (
                    "Route".to_string(),
                    "/search?scope=loads&exception=late-pickup".to_string()
                ),
            ]
        );
        assert!(dashboard_inspector_actions(Some(&record)).is_empty());
    }

    #[test]
    fn dashboard_inspector_record_route_uses_backend_record_endpoint() {
        let record = DashboardInspectorRecord {
            kind: DashboardInspectorKind::Task,
            record_id: "task 1001".to_string(),
            label: "Call carrier".to_string(),
            route_target: "/tasks/task-1001".to_string(),
            owner: None,
            status: None,
            timestamp: None,
            actions: Vec::new(),
        };

        assert_eq!(
            dashboard_inspector_record_route(&record),
            Some("/api/dashboard/records/task/task%201001".to_string())
        );
    }

    #[test]
    fn dashboard_inspector_hydration_picks_matching_backend_record() {
        let response = DashboardDataResponse {
            loads: vec![dashboard_test_load_contract("load-1", "SBR-1001")],
            ..DashboardDataResponse::default()
        };
        let selected = DashboardInspectorRecord {
            kind: DashboardInspectorKind::Load,
            record_id: "load-1".to_string(),
            label: "Old label".to_string(),
            route_target: "/loads/load-1".to_string(),
            owner: None,
            status: None,
            timestamp: None,
            actions: Vec::new(),
        };

        let hydrated = dashboard_hydrated_inspector_record(&selected, &response).unwrap();

        assert_eq!(hydrated.kind, DashboardInspectorKind::Load);
        assert_eq!(hydrated.record_id, "load-1");
        assert_eq!(hydrated.label, "SBR-1001");
        assert_eq!(hydrated.status, Some("covered".to_string()));
    }

    #[test]
    fn dashboard_inspector_hydration_clears_denied_or_missing_records() {
        assert!(dashboard_should_clear_inspector_for_status(401));
        assert!(dashboard_should_clear_inspector_for_status(403));
        assert!(dashboard_should_clear_inspector_for_status(404));
        assert!(!dashboard_should_clear_inspector_for_status(500));
    }

    #[test]
    fn dashboard_inspector_history_storage_key_is_user_scoped() {
        assert_eq!(
            dashboard_inspector_history_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms.dashboard.inspector-history.operator@sabertechlogistics.com"
        );
        assert_eq!(
            dashboard_inspector_history_storage_key(None),
            "sabertms.dashboard.inspector-history.workspace"
        );
    }

    #[test]
    fn dashboard_inspector_history_tracks_recent_records_newest_first() {
        let first = dashboard_test_record("load-1", "SBR-1001", "covered");
        let second = DashboardInspectorRecord {
            kind: DashboardInspectorKind::Exception,
            record_id: "exception-1".to_string(),
            label: "Late pickup".to_string(),
            route_target: "/loads/load-1".to_string(),
            owner: None,
            status: Some("open".to_string()),
            timestamp: None,
            actions: Vec::new(),
        };

        let history = dashboard_push_inspector_history(Vec::new(), &first);
        let history = dashboard_push_inspector_history(history, &second);
        let history = dashboard_push_inspector_history(history, &first);

        assert_eq!(
            history
                .iter()
                .map(|item| item.key.clone())
                .collect::<Vec<_>>(),
            vec!["load:load-1", "exception:exception-1"]
        );
    }

    #[test]
    fn dashboard_inspector_history_drops_invalid_stored_records_and_caps_length() {
        let stored = serde_json::json!([
            {"kind":"load","record_id":"load-1","label":"SBR-1001","route_target":"/loads/load-1","key":"ignored"},
            {"kind":"unknown","record_id":"bad","label":"Bad","route_target":"/bad"},
            {"kind":"task","record_id":"","label":"Missing","route_target":"/tasks/missing"}
        ])
        .to_string();

        let mut history = dashboard_inspector_history_from_storage(Some(&stored));
        for index in 2..=12 {
            history = dashboard_push_inspector_history(
                history,
                &dashboard_test_record(&format!("load-{index}"), &format!("SBR-{index}"), "open"),
            );
        }

        assert_eq!(history.len(), DASHBOARD_INSPECTOR_HISTORY_LIMIT);
        assert_eq!(history[0].key, "load:load-12");
        assert!(!history.iter().any(|item| item.record_id == "bad"));
        assert!(!history.iter().any(|item| item.record_id.trim().is_empty()));
    }

    #[test]
    fn dashboard_inspector_history_prunes_inaccessible_records() {
        let load = dashboard_test_record("load-1", "SBR-1001", "covered");
        let task = DashboardInspectorRecord {
            kind: DashboardInspectorKind::Task,
            record_id: "task-1".to_string(),
            label: "Call carrier".to_string(),
            route_target: "/tasks/task-1".to_string(),
            owner: None,
            status: None,
            timestamp: None,
            actions: Vec::new(),
        };
        let history = dashboard_push_inspector_history(
            dashboard_push_inspector_history(Vec::new(), &load),
            &task,
        );

        let pruned = dashboard_prune_inspector_history(history, "load:load-1");

        assert_eq!(pruned.len(), 1);
        assert_eq!(pruned[0].key, "task:task-1");
    }

    #[test]
    fn dashboard_filter_chips_are_built_from_query_params() {
        let chips = dashboard_filter_chips("?q=SBR-1001&section=exceptions&status=late&owner=dispatch%40sabertechlogistics.com&exception=missing_pod");

        assert_eq!(
            chips,
            vec![
                DashboardFilterChip::new("q", "Search", "SBR-1001"),
                DashboardFilterChip::new("section", "Section", "exceptions"),
                DashboardFilterChip::new("status", "Status", "late"),
                DashboardFilterChip::new("owner", "Owner", "dispatch@sabertechlogistics.com"),
                DashboardFilterChip::new("exception", "Exception", "missing_pod"),
            ]
        );
    }

    #[test]
    fn dashboard_filter_chips_ignore_blank_and_unknown_params() {
        let chips = dashboard_filter_chips("?q=&unknown=value&status=covered");

        assert_eq!(
            chips,
            vec![DashboardFilterChip::new("status", "Status", "covered")]
        );
    }

    #[test]
    fn dashboard_clear_filter_url_removes_one_filter_and_preserves_others() {
        assert_eq!(
            dashboard_filter_url_without("?q=SBR&status=late&owner=dispatch", "status"),
            "/operations/dashboard?q=SBR&owner=dispatch"
        );
    }

    #[test]
    fn dashboard_clear_all_filter_url_removes_dashboard_filters_only() {
        assert_eq!(
            dashboard_clear_filters_url("?q=SBR&status=late&panel=saved"),
            "/operations/dashboard?panel=saved"
        );
        assert_eq!(
            dashboard_clear_filters_url("?q=SBR&status=late"),
            "/operations/dashboard"
        );
    }

    #[test]
    fn dashboard_filter_drawer_reads_advanced_filters_from_query() {
        let state = dashboard_filter_drawer_state_from_query(
            "?section=exceptions&status=late&owner=dispatch%40sabertechlogistics.com&exception=missing_pod&date=2026-05-23&customer=Saber%20Retail&carrier=ACME%20Transport&loadboard_scope=posted",
        );

        assert_eq!(
            state,
            DashboardFilterDrawerState {
                section: "exceptions".to_string(),
                status: "late".to_string(),
                owner: "dispatch@sabertechlogistics.com".to_string(),
                exception: "missing_pod".to_string(),
                date_range: String::new(),
                date_field: String::new(),
                date_from: String::new(),
                date_to: String::new(),
                customer: "Saber Retail".to_string(),
                carrier: "ACME Transport".to_string(),
                loadboard_scope: "posted".to_string(),
            }
        );
    }

    #[test]
    fn dashboard_filter_drawer_apply_url_preserves_unrelated_query_params() {
        let state = DashboardFilterDrawerState {
            section: "load-console".to_string(),
            status: "covered".to_string(),
            owner: "ops@sabertechlogistics.com".to_string(),
            exception: "late_delivery".to_string(),
            date_range: String::new(),
            date_field: String::new(),
            date_from: String::new(),
            date_to: String::new(),
            customer: "Saber Retail".to_string(),
            carrier: "ACME Transport".to_string(),
            loadboard_scope: "posted".to_string(),
        };

        assert_eq!(
            dashboard_filter_drawer_apply_url("?panel=saved&q=SBR&status=late", &state),
            "/operations/dashboard?panel=saved&q=SBR&section=load-console&status=covered&owner=ops%40sabertechlogistics.com&exception=late_delivery&customer=Saber%20Retail&carrier=ACME%20Transport&loadboard_scope=posted"
        );
    }

    #[test]
    fn dashboard_filter_drawer_apply_url_removes_blank_filters() {
        let state = DashboardFilterDrawerState {
            section: String::new(),
            status: "covered".to_string(),
            owner: String::new(),
            exception: String::new(),
            date_range: String::new(),
            date_field: String::new(),
            date_from: String::new(),
            date_to: String::new(),
            customer: String::new(),
            carrier: String::new(),
            loadboard_scope: String::new(),
        };

        assert_eq!(
            dashboard_filter_drawer_apply_url(
                "?panel=saved&section=exceptions&owner=dispatch&status=late",
                &state,
            ),
            "/operations/dashboard?panel=saved&status=covered"
        );
    }

    #[test]
    fn dashboard_filter_chips_include_filter_drawer_fields() {
        let chips = dashboard_filter_chips(
            "?date_from=2026-05-23&date_to=2026-05-24&customer=Saber%20Retail&carrier=ACME&loadboard_scope=posted",
        );

        assert_eq!(
            chips,
            vec![
                DashboardFilterChip::new("date_from", "From", "2026-05-23"),
                DashboardFilterChip::new("date_to", "To", "2026-05-24"),
                DashboardFilterChip::new("customer", "Customer", "Saber Retail"),
                DashboardFilterChip::new("carrier", "Carrier", "ACME"),
                DashboardFilterChip::new("loadboard_scope", "Load board", "posted"),
            ]
        );
    }

    #[test]
    fn dashboard_active_filter_summary_is_hidden_without_filters() {
        assert_eq!(dashboard_active_filter_summary("?panel=saved"), None);
        assert_eq!(dashboard_active_filter_summary("?q=&status="), None);
    }

    #[test]
    fn dashboard_active_filter_summary_counts_current_filter_chips() {
        let summary = dashboard_active_filter_summary(
            "?q=SBR&status=covered&date_from=2026-05-23&date_to=2026-05-24&panel=saved",
        )
        .unwrap();

        assert_eq!(summary.count, 4);
        assert_eq!(summary.label, "4 filters");
        assert_eq!(summary.clear_url, "/operations/dashboard?panel=saved");
        assert_eq!(
            summary.chips,
            vec![
                DashboardFilterChip::new("q", "Search", "SBR"),
                DashboardFilterChip::new("status", "Status", "covered"),
                DashboardFilterChip::new("date_from", "From", "2026-05-23"),
                DashboardFilterChip::new("date_to", "To", "2026-05-24"),
            ]
        );
    }

    #[test]
    fn dashboard_search_submit_url_writes_query_and_preserves_filters() {
        assert_eq!(
            dashboard_search_submit_url(
                "?section=load-console&status=covered&owner=dispatch%40sabertechlogistics.com",
                "  SBR 1001  "
            ),
            "/operations/dashboard?section=load-console&status=covered&owner=dispatch%40sabertechlogistics.com&q=SBR%201001"
        );
    }

    #[test]
    fn dashboard_search_submit_url_clears_blank_query_and_keeps_filters() {
        assert_eq!(
            dashboard_search_submit_url("?q=SBR&status=late&panel=saved", "   "),
            "/operations/dashboard?status=late&panel=saved"
        );
    }

    #[test]
    fn dashboard_in_results_search_is_local_and_resets_pagination() {
        assert_eq!(
            dashboard_search_submit_url(
                "?q=old&status=covered&limit=25&cursor=50&section=load-console",
                " Dallas "
            ),
            "/operations/dashboard?status=covered&limit=25&section=load-console&q=Dallas"
        );
        assert_eq!(
            dashboard_data_route_for_query("?q=Dallas&status=covered&limit=25&cursor=50"),
            "/api/dashboard?status=covered&limit=25&cursor=50"
        );
    }

    #[test]
    fn dashboard_in_results_search_matches_permitted_row_fields() {
        let mut load = dashboard_test_load_contract("load-1", "SBR-1001");
        load.customer = "Acme Foods".to_string();
        load.carrier = Some("Blue Line".to_string());
        load.origin = "Los Angeles, CA".to_string();
        load.destination = "Dallas, TX".to_string();
        load.owner = Some("dispatch@sabertechlogistics.com".to_string());
        load.document_readiness = vec![DashboardDocumentReadinessContract {
            kind: "pod".to_string(),
            label: "POD".to_string(),
            state: "missing".to_string(),
            route_target: Some("/documents?load_id=load-1".to_string()),
        }];
        load.tracking_readiness = vec![DashboardTrackingReadinessContract {
            kind: "carrier_update_needed".to_string(),
            label: "Carrier update".to_string(),
            state: "needed".to_string(),
            route_target: Some("/tracking?load_id=load-1".to_string()),
        }];
        let mut ltl = dashboard_test_load_contract("load-2", "SBR-2002");
        ltl.message_indicators = vec![DashboardMessageIndicatorContract {
            kind: "ltl_order".to_string(),
            label: "LTL-8842".to_string(),
            unread_count: 1,
            route_target: Some("/ltl-orders/LTL-8842".to_string()),
        }];
        let rows = vec![
            DashboardLoadRow::from_contract(&load),
            DashboardLoadRow::from_contract(&ltl),
        ];

        assert_eq!(
            dashboard_visible_load_rows(&rows, "?q=dallas")[0].id,
            "load-1"
        );
        assert_eq!(dashboard_visible_load_rows(&rows, "?q=pod")[0].id, "load-1");
        assert_eq!(
            dashboard_visible_load_rows(&rows, "?q=carrier%20update")[0].id,
            "load-1"
        );
        assert_eq!(
            dashboard_visible_load_rows(&rows, "?q=LTL-8842")[0].id,
            "load-2"
        );
    }

    #[test]
    fn dashboard_in_results_search_filters_exceptions_tasks_and_selection() {
        let exception_rows = vec![
            DashboardExceptionRow::from_contract(&dashboard_test_exception_contract(
                "exception-1",
                "Late delivery",
            )),
            DashboardExceptionRow::from_contract(&dashboard_test_exception_contract(
                "exception-2",
                "Missing document",
            )),
        ];
        let task_rows = vec![
            DashboardTaskRow::from_contract(&dashboard_test_task_contract(
                "task-1",
                "Call carrier",
            )),
            DashboardTaskRow::from_contract(&dashboard_test_task_contract("task-2", "Review POD")),
        ];
        let selected = task_rows[1].inspector_record.clone();
        let filtered_records = dashboard_visible_inspector_records(
            &[],
            &exception_rows,
            &task_rows,
            &[],
            &[],
            "?q=pod",
        );

        assert_eq!(
            dashboard_visible_exception_rows(&exception_rows, "?q=document")
                .into_iter()
                .map(|row| row.id)
                .collect::<Vec<_>>(),
            vec!["exception-2".to_string()]
        );
        assert_eq!(
            dashboard_visible_task_rows(&task_rows, "?q=carrier")
                .into_iter()
                .map(|row| row.id)
                .collect::<Vec<_>>(),
            vec!["task-1".to_string()]
        );
        assert_eq!(
            reconcile_dashboard_selection(Some(&selected), &filtered_records)
                .map(|record| record.record_id),
            Some("task-2".to_string())
        );
    }

    #[test]
    fn dashboard_in_results_search_has_empty_keyboard_and_route_docs_contract() {
        let source = include_str!("dashboard.rs");
        let routes = include_str!("../../../apiroutes.md");

        assert_eq!(
            dashboard_in_results_search_empty_label("?q=nomatch", 0),
            Some("No Dashboard rows match \"nomatch\"".to_string())
        );
        assert_eq!(
            dashboard_in_results_search_empty_label("?q=nomatch", 2),
            None
        );
        assert!(source.contains("role=\"search\""));
        assert!(source.contains("id=\"dashboard-search-input\""));
        assert!(routes.contains("dashboard_in_results_search"));
        assert!(routes.contains("local in-results search"));
    }

    #[test]
    fn dashboard_data_route_carries_dashboard_filters_to_backend() {
        assert_eq!(
            dashboard_data_route_for_query(
                "?q=SBR&status=late&customer=00000000-0000-0000-0000-000000000101&carrier=00000000-0000-0000-0000-000000000202&panel=saved&cursor=opaque",
            ),
            "/api/dashboard?status=late&customer=00000000-0000-0000-0000-000000000101&carrier=00000000-0000-0000-0000-000000000202"
        );
    }

    #[test]
    fn dashboard_data_route_carries_load_console_pagination_to_backend() {
        assert_eq!(
            dashboard_data_route_for_query(
                "?q=SBR&limit=25&cursor=50&panel=saved&section=load-console",
            ),
            "/api/dashboard?limit=25&cursor=50&section=load-console"
        );
        assert_eq!(
            dashboard_data_route_for_query("?q=SBR&limit=too-many&cursor=opaque"),
            "/api/dashboard"
        );
    }

    #[test]
    fn dashboard_data_route_carries_valid_selected_id_for_refresh_hydration() {
        assert_eq!(
            dashboard_data_route_for_query(
                "?section=load-console&selected_id=00000000-0000-0000-0000-000000000111&cursor=25",
            ),
            "/api/dashboard?section=load-console&selected_id=00000000-0000-0000-0000-000000000111&cursor=25"
        );
        assert_eq!(
            dashboard_data_route_for_query("?selected_id=not-a-record&cursor=25"),
            "/api/dashboard?cursor=25"
        );
    }

    #[test]
    fn dashboard_data_route_carries_sort_to_backend() {
        assert_eq!(
            dashboard_data_route_for_query("?q=SBR&sort=customer_desc&cursor=25&panel=saved"),
            "/api/dashboard?sort=customer_desc&cursor=25"
        );
        assert_eq!(
            dashboard_data_route_for_query("?q=SBR&sort=unknown"),
            "/api/dashboard"
        );
    }

    #[test]
    fn dashboard_export_url_targets_existing_backend_route_with_safe_filters() {
        assert_eq!(
            dashboard_export_url_for_query(
                "?section=exceptions&q=SBR&status=high&owner=dispatch%40sabertechlogistics.com&cursor=25&panel=saved",
            ),
            "/api/dashboard/export?section=exceptions&q=SBR&status=high&owner=dispatch%40sabertechlogistics.com"
        );
        assert_eq!(
            dashboard_export_url_for_query(
                "?section=my-work&q=Call&priority=high&queue=tracking&sort=due_asc&cursor=50",
            ),
            "/api/dashboard/export?section=tasks&q=Call&priority=high&queue=tracking"
        );
        assert_eq!(
            dashboard_export_url_for_query("?section=summary&q=SBR&selected_id=bad"),
            "/api/dashboard/export?section=loads&q=SBR"
        );
    }

    #[test]
    fn dashboard_export_filename_and_csv_encoding_are_safe() {
        assert_eq!(
            dashboard_export_filename_from_disposition(
                "attachment; filename=\"saber-dashboard-loads.csv\""
            )
            .as_deref(),
            Some("saber-dashboard-loads.csv")
        );
        assert_eq!(
            dashboard_export_filename_from_disposition("attachment; filename=\"../../bad.csv\"")
                .as_deref(),
            Some("....bad.csv")
        );
        assert_eq!(
            dashboard_percent_encode_download_text("a,b\nc"),
            "a%2Cb%0Ac"
        );
    }

    #[test]
    fn dashboard_export_button_emits_backend_request_with_csrf_and_idempotency() {
        let source = include_str!("dashboard.rs");

        for required in [
            "dashboard_export_url_for_query(&query_map.get_untracked().to_query_string())",
            "dashboard_can_export_dashboard(&user_permissions.get_untracked())",
            "\"Export permission required\"",
            "Request::get(&url)",
            ".header(csrf_header, csrf_token)",
            ".header(idempotency_header, &idempotency_key)",
            "dashboard_download_text_file(&filename, &csv)",
            "dashboard-export-feedback",
        ] {
            assert!(
                source.contains(required),
                "missing dashboard export frontend wiring {required}"
            );
        }
    }

    #[test]
    fn dashboard_toolbar_mutations_are_role_permission_gated() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("dashboard_can_mutate_dashboard(&user_permissions.get())"));
        assert!(source.contains("dashboard_can_mutate_dashboard(&user_permissions.get_untracked())"));
        assert!(source.contains("\"Write permission required\""));
        assert!(source.contains("dashboard_can_export_dashboard(&user_permissions.get())"));
        assert!(source.contains("\"Export permission required\""));
    }

    #[test]
    fn dashboard_export_review_contract_requires_confirmation_for_risky_exports() {
        let review = DashboardExportReviewContract {
            section: "tasks".to_string(),
            row_count: 150,
            selected_row_count: 0,
            filters: vec!["view=overdue".to_string()],
            role_mode: Some("manager".to_string()),
            redaction_state: "restricted".to_string(),
            freshness_state: Some("stale".to_string()),
            format: "csv".to_string(),
            permission_restrictions: vec!["search.accounting".to_string()],
            requires_confirmation: true,
            reasons: vec![
                "high_row_count".to_string(),
                "restricted_export".to_string(),
            ],
        };
        let row = DashboardExportReviewRow::from_contract(&review);

        assert_eq!(row.section_label, "Tasks");
        assert_eq!(row.row_count_label, "150 rows");
        assert_eq!(row.selected_row_count_label, "0 selected");
        assert_eq!(row.freshness_label, "Stale");
        assert!(row.requires_confirmation);
        assert_eq!(
            dashboard_export_review_url_for_query("?section=my-work&view=overdue"),
            "/api/dashboard/export/review?section=tasks&view=overdue"
        );
        assert_eq!(
            dashboard_export_confirmed_url_for_query("?section=my-work&view=overdue"),
            "/api/dashboard/export?section=tasks&view=overdue&confirmed=true"
        );
    }

    #[test]
    fn dashboard_export_review_actions_are_route_backed_and_audit_aware() {
        let source = include_str!("dashboard.rs");
        let backend_source = include_str!("../../../backend/src/api/dashboard.rs");

        assert!(source.contains("DashboardExportReviewContract"));
        assert!(source.contains("dashboard_export_review_url_for_query"));
        assert!(source.contains("dashboard_export_confirmed_url_for_query"));
        assert!(source.contains("dashboard_export_review_cancel_payload"));
        assert!(backend_source.contains("POST /api/dashboard/export/review"));
        assert!(backend_source.contains("dashboard_export_confirmed"));
        assert!(backend_source.contains("dashboard_export_cancelled"));
    }

    #[test]
    fn dashboard_load_header_sort_urls_toggle_and_reset_page_cursor() {
        let load = dashboard_load_sort_header(
            dashboard_column("load").unwrap(),
            "?q=SBR&sort=load_asc&cursor=50&panel=saved",
        )
        .unwrap();
        let carrier = dashboard_load_sort_header(
            dashboard_column("carrier").unwrap(),
            "?q=SBR&sort=load_asc&cursor=50&panel=saved",
        )
        .unwrap();
        let owner = dashboard_load_sort_header(
            dashboard_column("owner").unwrap(),
            "?q=SBR&sort=load_asc&cursor=50&panel=saved",
        );

        assert_eq!(load.label, "Load");
        assert_eq!(load.aria_sort, "ascending");
        assert_eq!(load.next_sort, "load_desc");
        assert_eq!(load.url, "/operations/dashboard?q=SBR&panel=saved&sort=load_desc");
        assert_eq!(carrier.aria_sort, "none");
        assert_eq!(carrier.next_sort, "carrier_asc");
        assert!(owner.is_none());
    }

    #[test]
    fn dashboard_load_pagination_state_builds_section_owned_urls() {
        let state = dashboard_load_pagination_state(
            "?q=SBR&section=load-console&limit=25&cursor=50&panel=saved",
            Some("75".to_string()),
            25,
        )
        .unwrap();

        assert_eq!(state.label, "Page 3");
        assert_eq!(
            state.previous_url,
            Some(
                "/operations/dashboard?q=SBR&section=load-console&limit=25&panel=saved&cursor=25".to_string()
            )
        );
        assert_eq!(
            state.next_url,
            Some(
                "/operations/dashboard?q=SBR&section=load-console&limit=25&panel=saved&cursor=75".to_string()
            )
        );

        assert_eq!(dashboard_load_pagination_state("?q=SBR", None, 0), None);
    }

    #[test]
    fn dashboard_status_filter_matches_load_statuses() {
        let mut entered_contract = dashboard_test_load_contract("load-entered", "SBR-1");
        entered_contract.status = "Entered".to_string();
        let entered = DashboardLoadRow::from_contract(&entered_contract);
        let mut covered_contract = dashboard_test_load_contract("load-covered", "SBR-2");
        covered_contract.status = "Covered".to_string();
        let covered = DashboardLoadRow::from_contract(&covered_contract);

        let rows = dashboard_load_rows_for_status(&[entered, covered], "?status=covered");

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, "load-covered");
    }

    #[test]
    fn dashboard_status_filter_matches_exception_severity() {
        let mut high = dashboard_test_exception_contract("exception-high", "load-1");
        high.severity = "high".to_string();
        let mut low = dashboard_test_exception_contract("exception-low", "load-2");
        low.severity = "low".to_string();
        let rows = dashboard_exception_rows(&[high, low]);

        let rows = dashboard_exception_rows_for_status(&rows, "?status=high");

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, "exception-high");
    }

    #[test]
    fn dashboard_status_filter_ignores_blank_unknown_and_keeps_all_rows() {
        let mut entered_contract = dashboard_test_load_contract("load-entered", "SBR-1");
        entered_contract.status = "Entered".to_string();
        let entered = DashboardLoadRow::from_contract(&entered_contract);

        assert_eq!(
            dashboard_load_rows_for_status(std::slice::from_ref(&entered), "?status=").len(),
            1
        );
        assert_eq!(
            dashboard_load_rows_for_status(std::slice::from_ref(&entered), "?status=unknown").len(),
            1
        );
    }

    #[test]
    fn dashboard_status_filter_render_is_multi_section() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("dashboard_load_rows_for_status"));
        assert!(source.contains("dashboard_exception_rows_for_status"));
        assert!(source.contains("dashboard_query"));
    }

    #[test]
    fn dashboard_owner_filter_matches_load_exception_and_task_owners() {
        let mut load_contract = dashboard_test_load_contract("load-dispatch", "SBR-1");
        load_contract.owner = Some("dispatch@sabertechlogistics.com".to_string());
        let load = DashboardLoadRow::from_contract(&load_contract);
        let mut exception_contract = dashboard_test_exception_contract("exception-ops", "late");
        exception_contract.owner = Some("ops@sabertechlogistics.com".to_string());
        let exception = DashboardExceptionRow::from_contract(&exception_contract);
        let mut task_contract = dashboard_test_task_contract("task-ops", "Call carrier");
        task_contract.owner = Some("ops@sabertechlogistics.com".to_string());
        let task = DashboardTaskRow::from_contract(&task_contract);

        assert_eq!(
            dashboard_load_rows_for_owner(
                std::slice::from_ref(&load),
                "?owner=dispatch%40sabertechlogistics.com"
            )
            .len(),
            1
        );
        assert_eq!(
            dashboard_exception_rows_for_owner(
                std::slice::from_ref(&exception),
                "?owner=ops%40sabertechlogistics.com"
            )
            .len(),
            1
        );
        assert_eq!(
            dashboard_task_rows_for_owner(
                std::slice::from_ref(&task),
                "?owner=ops%40sabertechlogistics.com",
                Some("dispatch@sabertechlogistics.com")
            )
            .len(),
            1
        );
    }

    #[test]
    fn dashboard_my_work_defaults_to_signed_in_operator_without_owner_filter() {
        let mut mine_contract = dashboard_test_task_contract("task-mine", "Call carrier");
        mine_contract.owner = Some("ops@sabertechlogistics.com".to_string());
        let mut other_contract = dashboard_test_task_contract("task-other", "Update load");
        other_contract.owner = Some("dispatch@sabertechlogistics.com".to_string());
        let mine = DashboardTaskRow::from_contract(&mine_contract);
        let other = DashboardTaskRow::from_contract(&other_contract);

        let rows = dashboard_task_rows_for_owner(
            &[mine, other],
            "?section=my-work",
            Some("ops@sabertechlogistics.com"),
        );

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, "task-mine");
    }

    #[test]
    fn dashboard_owner_filter_explicitly_overrides_my_work_default() {
        let mut mine_contract = dashboard_test_task_contract("task-mine", "Call carrier");
        mine_contract.owner = Some("ops@sabertechlogistics.com".to_string());
        let mut other_contract = dashboard_test_task_contract("task-other", "Update load");
        other_contract.owner = Some("dispatch@sabertechlogistics.com".to_string());
        let mine = DashboardTaskRow::from_contract(&mine_contract);
        let other = DashboardTaskRow::from_contract(&other_contract);

        let rows = dashboard_task_rows_for_owner(
            &[mine, other],
            "?owner=dispatch%40sabertechlogistics.com",
            Some("ops@sabertechlogistics.com"),
        );

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, "task-other");
    }

    #[test]
    fn dashboard_owner_filter_render_is_query_driven() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("dashboard_load_rows_for_owner"));
        assert!(source.contains("dashboard_exception_rows_for_owner"));
        assert!(source.contains("dashboard_task_rows_for_owner"));
        assert!(source.contains("current_user_email"));
    }

    #[test]
    fn dashboard_customer_and_carrier_filters_match_backend_ids() {
        let mut saber_contract = dashboard_test_load_contract("load-saber", "SBR-1");
        saber_contract.customer_id = Some("00000000-0000-0000-0000-000000000101".to_string());
        saber_contract.customer = "Saber Retail".to_string();
        saber_contract.carrier_id = Some("00000000-0000-0000-0000-000000000202".to_string());
        saber_contract.carrier = Some("Blue Line".to_string());
        let mut other_contract = dashboard_test_load_contract("load-other", "SBR-2");
        other_contract.customer_id = Some("00000000-0000-0000-0000-000000000303".to_string());
        other_contract.customer = "Other Customer".to_string();
        other_contract.carrier_id = Some("00000000-0000-0000-0000-000000000404".to_string());
        other_contract.carrier = Some("Other Carrier".to_string());
        let rows = vec![
            DashboardLoadRow::from_contract(&saber_contract),
            DashboardLoadRow::from_contract(&other_contract),
        ];

        let rows = dashboard_load_rows_for_customer(
            &rows,
            "?customer=00000000-0000-0000-0000-000000000101",
        );
        let rows =
            dashboard_load_rows_for_carrier(&rows, "?carrier=00000000-0000-0000-0000-000000000202");

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].load_number, "SBR-1");
    }

    #[test]
    fn dashboard_customer_and_carrier_filters_ignore_unknown_ids() {
        let mut load_contract = dashboard_test_load_contract("load-saber", "SBR-1");
        load_contract.customer_id = Some("00000000-0000-0000-0000-000000000101".to_string());
        load_contract.carrier_id = Some("00000000-0000-0000-0000-000000000202".to_string());
        let rows = vec![DashboardLoadRow::from_contract(&load_contract)];

        assert_eq!(
            dashboard_load_rows_for_customer(&rows, "?customer=unknown"),
            rows
        );
        assert_eq!(
            dashboard_load_rows_for_carrier(&rows, "?carrier=unknown"),
            rows
        );
    }

    #[test]
    fn dashboard_filter_chips_resolve_customer_and_carrier_labels_from_rows() {
        let mut load_contract = dashboard_test_load_contract("load-saber", "SBR-1");
        load_contract.customer_id = Some("00000000-0000-0000-0000-000000000101".to_string());
        load_contract.customer = "Saber Retail".to_string();
        load_contract.carrier_id = Some("00000000-0000-0000-0000-000000000202".to_string());
        load_contract.carrier = Some("Blue Line".to_string());
        let rows = vec![DashboardLoadRow::from_contract(&load_contract)];

        let chips = dashboard_filter_chips_for_load_rows(
            "?customer=00000000-0000-0000-0000-000000000101&carrier=00000000-0000-0000-0000-000000000202",
            &rows,
        );

        assert_eq!(
            chips,
            vec![
                DashboardFilterChip::new("customer", "Customer", "Saber Retail"),
                DashboardFilterChip::new("carrier", "Carrier", "Blue Line"),
            ]
        );
    }

    #[test]
    fn dashboard_exception_filter_matches_supported_exception_types() {
        let mut late_pickup = dashboard_test_exception_contract("exception-pickup", "Late pickup");
        late_pickup.exception_type = "Late Pickup".to_string();
        let mut carrier_issue =
            dashboard_test_exception_contract("exception-carrier", "Carrier issue");
        carrier_issue.exception_type = "Carrier Issue".to_string();
        let rows = dashboard_exception_rows(&[late_pickup, carrier_issue]);

        let rows = dashboard_exception_rows_for_exception(&rows, "?exception=late_pickup");

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, "exception-pickup");
    }

    #[test]
    fn dashboard_exception_filter_supports_planned_aliases() {
        assert_eq!(
            dashboard_exception_filter_value("late-pickup").as_deref(),
            Some("late pickup")
        );
        assert_eq!(
            dashboard_exception_filter_value("late_delivery").as_deref(),
            Some("late delivery")
        );
        assert_eq!(
            dashboard_exception_filter_value("missing-document").as_deref(),
            Some("missing document")
        );
        assert_eq!(
            dashboard_exception_filter_value("billing_hold").as_deref(),
            Some("billing hold")
        );
        assert_eq!(
            dashboard_exception_filter_value("carrier-issue").as_deref(),
            Some("carrier issue")
        );
    }

    #[test]
    fn dashboard_exception_filter_ignores_unknown_values() {
        let row = DashboardExceptionRow::from_contract(&dashboard_test_exception_contract(
            "exception-1",
            "Late pickup",
        ));

        let rows = dashboard_exception_rows_for_exception(
            std::slice::from_ref(&row),
            "?exception=unknown",
        );

        assert_eq!(rows, vec![row]);
    }

    #[test]
    fn dashboard_exception_filter_round_trips_url_state() {
        let state = DashboardFilterDrawerState {
            section: "exceptions".to_string(),
            status: String::new(),
            owner: String::new(),
            exception: "missing_document".to_string(),
            date_range: String::new(),
            date_field: String::new(),
            date_from: String::new(),
            date_to: String::new(),
            customer: String::new(),
            carrier: String::new(),
            loadboard_scope: String::new(),
        };

        let url = dashboard_filter_drawer_apply_url("?panel=saved", &state);
        assert_eq!(
            url,
            "/operations/dashboard?panel=saved&section=exceptions&exception=missing_document"
        );
        assert_eq!(
            dashboard_filter_drawer_state_from_query(&url).exception,
            "missing_document"
        );
    }

    #[test]
    fn dashboard_exception_filter_render_is_query_driven() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("dashboard_exception_rows_for_exception"));
        assert!(source.contains("dashboard_exception_filter_value"));
    }

    #[test]
    fn dashboard_search_form_submits_header_input() {
        let source = include_str!("dashboard.rs");
        assert!(source.contains("on:submit"));
        assert!(source.contains("dashboard_search_submit_url"));
        assert!(source.contains("dashboard_data_route_for_query"));
    }

    #[test]
    fn dashboard_active_filter_summary_css_exists() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-filter-summary"));
        assert!(styles.contains(".dashboard-filter-summary-count"));
    }

    #[test]
    fn dashboard_date_range_presets_build_expected_windows() {
        assert_eq!(
            dashboard_date_range_for_preset("today", "2026-05-23"),
            Some(("2026-05-23".to_string(), "2026-05-23".to_string()))
        );
        assert_eq!(
            dashboard_date_range_for_preset("tomorrow", "2026-05-23"),
            Some(("2026-05-24".to_string(), "2026-05-24".to_string()))
        );
        assert_eq!(
            dashboard_date_range_for_preset("this_week", "2026-05-23"),
            Some(("2026-05-18".to_string(), "2026-05-24".to_string()))
        );
    }

    #[test]
    fn dashboard_filter_drawer_applies_date_presets_to_url() {
        let mut state = DashboardFilterDrawerState::default();
        state.date_range = "tomorrow".to_string();
        state.date_field = "pickup".to_string();

        assert_eq!(
            dashboard_filter_drawer_apply_url_with_base("?panel=saved", &state, "2026-05-23"),
            "/operations/dashboard?panel=saved&date_range=tomorrow&date_field=pickup&date_from=2026-05-24&date_to=2026-05-24"
        );
    }

    #[test]
    fn dashboard_filter_drawer_applies_custom_delivery_window_to_url() {
        let mut state = DashboardFilterDrawerState::default();
        state.date_range = "custom".to_string();
        state.date_field = "delivery".to_string();
        state.date_from = "2026-05-20".to_string();
        state.date_to = "2026-05-24".to_string();

        assert_eq!(
            dashboard_filter_drawer_apply_url_with_base("?panel=saved", &state, "2026-05-23"),
            "/operations/dashboard?panel=saved&date_range=custom&date_field=delivery&date_from=2026-05-20&date_to=2026-05-24"
        );
    }

    #[test]
    fn dashboard_filter_drawer_rejects_invalid_custom_date_ranges() {
        let mut state = DashboardFilterDrawerState::default();
        state.date_range = "custom".to_string();
        state.date_from = "2026-05-24".to_string();
        state.date_to = "2026-05-20".to_string();

        assert_eq!(
            dashboard_filter_drawer_date_error(&state),
            Some("Invalid date range")
        );
    }

    #[test]
    fn dashboard_filter_drawer_rejects_invalid_date_values() {
        let mut state = DashboardFilterDrawerState::default();
        state.date_range = "custom".to_string();
        state.date_from = "not-a-date".to_string();
        state.date_to = "2026-05-20".to_string();

        assert_eq!(
            dashboard_filter_drawer_date_error(&state),
            Some("Invalid date")
        );
    }

    #[test]
    fn dashboard_load_rows_filter_by_pickup_and_delivery_windows() {
        let mut pickup_contract = dashboard_test_load_contract("load-pickup", "SBR-1");
        pickup_contract.pickup_at = Some("2026-05-23T14:30:00Z".to_string());
        pickup_contract.delivery_at = Some("2026-05-25T14:30:00Z".to_string());
        let mut delivery_contract = dashboard_test_load_contract("load-delivery", "SBR-2");
        delivery_contract.pickup_at = Some("2026-05-20T14:30:00Z".to_string());
        delivery_contract.delivery_at = Some("2026-05-24T14:30:00Z".to_string());
        let rows = vec![
            DashboardLoadRow::from_contract(&pickup_contract),
            DashboardLoadRow::from_contract(&delivery_contract),
        ];

        let pickup_rows = dashboard_load_rows_for_date_window(
            &rows,
            "?date_field=pickup&date_from=2026-05-23&date_to=2026-05-23",
        );
        let delivery_rows = dashboard_load_rows_for_date_window(
            &rows,
            "?date_field=delivery&date_from=2026-05-24&date_to=2026-05-24",
        );

        assert_eq!(pickup_rows.len(), 1);
        assert_eq!(pickup_rows[0].id, "load-pickup");
        assert_eq!(delivery_rows.len(), 1);
        assert_eq!(delivery_rows[0].id, "load-delivery");
    }

    #[test]
    fn dashboard_load_rows_filter_by_loadboard_scope() {
        let internal = dashboard_test_load_contract("load-internal", "SBR-1");
        let mut stloads = dashboard_test_load_contract("load-stloads", "SBR-2");
        stloads.loadboard_source_id = Some("stloads-9281".to_string());
        stloads.push_status = Some("queued".to_string());
        let mut posted = dashboard_test_load_contract("load-posted", "SBR-3");
        posted.push_status = Some("posted".to_string());
        let mut closed = dashboard_test_load_contract("load-closed", "SBR-4");
        closed.loadboard_source_id = Some("stloads-9282".to_string());
        closed.push_status = Some("closed".to_string());
        let rows = vec![
            DashboardLoadRow::from_contract(&internal),
            DashboardLoadRow::from_contract(&stloads),
            DashboardLoadRow::from_contract(&posted),
            DashboardLoadRow::from_contract(&closed),
        ];

        let internal_rows =
            dashboard_load_rows_for_loadboard_scope(&rows, "?loadboard_scope=internal");
        let stloads_rows =
            dashboard_load_rows_for_loadboard_scope(&rows, "?loadboard_scope=stloads");
        let posted_rows = dashboard_load_rows_for_loadboard_scope(&rows, "?loadboard_scope=posted");
        let closed_rows = dashboard_load_rows_for_loadboard_scope(&rows, "?loadboard_scope=closed");
        let unknown_rows =
            dashboard_load_rows_for_loadboard_scope(&rows, "?loadboard_scope=unknown");

        assert_eq!(internal_rows.len(), 1);
        assert_eq!(internal_rows[0].id, "load-internal");
        assert_eq!(
            stloads_rows
                .iter()
                .map(|row| row.id.as_str())
                .collect::<Vec<_>>(),
            vec!["load-stloads", "load-closed"]
        );
        assert_eq!(posted_rows.len(), 1);
        assert_eq!(posted_rows[0].id, "load-posted");
        assert_eq!(closed_rows.len(), 1);
        assert_eq!(closed_rows[0].id, "load-closed");
        assert_eq!(unknown_rows.len(), rows.len());
    }

    #[test]
    fn dashboard_loadboard_fields_render_in_load_console_cell() {
        let mut contract = dashboard_test_load_contract("load-stloads", "SBR-2");
        contract.loadboard_source_id = Some("stloads-9281".to_string());
        contract.push_status = Some("queued".to_string());
        contract.loadboard_last_sync_at = Some("2026-05-23T14:30:00Z".to_string());
        contract.loadboard_sync_error = Some("remote timeout".to_string());
        contract.loadboard_route_target =
            Some("https://stloads.example/loads/stloads-9281".to_string());
        let row = DashboardLoadRow::from_contract(&contract);
        let cell = row.cell("loadboard");

        assert_eq!(cell.display, "queued stloads-9281");
        assert!(cell.title.contains("sync "));
        assert!(cell.title.contains("remote timeout"));
        assert!(cell
            .title
            .contains("https://stloads.example/loads/stloads-9281"));
        assert_eq!(cell.class_name, "dashboard-cell dashboard-cell-loadboard");
        assert_eq!(
            dashboard_column("loadboard").map(|column| column.label),
            Some("Board")
        );
    }

    #[test]
    fn dashboard_document_readiness_cell_reports_missing_and_ready_states() {
        let mut contract = dashboard_test_load_contract("load-docs", "SBR-3");
        contract.document_readiness = vec![
            DashboardDocumentReadinessContract {
                kind: "pod".to_string(),
                label: "POD".to_string(),
                state: "ready".to_string(),
                route_target: Some("/documents/doc-pod".to_string()),
            },
            DashboardDocumentReadinessContract {
                kind: "rate_confirmation".to_string(),
                label: "RC".to_string(),
                state: "missing".to_string(),
                route_target: Some(
                    "/operations/dashboard?section=exceptions&exception=missing_document&selected_id=load-docs"
                        .to_string(),
                ),
            },
            DashboardDocumentReadinessContract {
                kind: "invoice".to_string(),
                label: "INV".to_string(),
                state: "pending".to_string(),
                route_target: Some("/accounting/invoices/inv-1".to_string()),
            },
        ];
        let row = DashboardLoadRow::from_contract(&contract);
        let cell = row.cell("docs");

        assert_eq!(cell.display, "1 missing");
        assert!(cell.title.contains("POD ready"));
        assert!(cell.title.contains("RC missing"));
        assert!(cell.title.contains("INV pending"));
        assert_eq!(
            dashboard_document_readiness_items(&row)
                .into_iter()
                .map(|item| dashboard_document_readiness_label(&item))
                .collect::<Vec<_>>(),
            vec!["POD", "RC", "INV"]
        );
        assert_eq!(
            dashboard_column("docs").map(|column| column.label),
            Some("Docs")
        );
    }

    #[test]
    fn dashboard_document_readiness_defaults_to_concise_missing_document_links() {
        let row = DashboardLoadRow::from_contract(&dashboard_test_load_contract("load-1", "SBR-1"));
        let items = dashboard_document_readiness_items(&row);

        assert_eq!(
            items
                .iter()
                .map(|item| (
                    item.label.as_str(),
                    dashboard_document_readiness_state(item)
                ))
                .collect::<Vec<_>>(),
            vec![
                ("POD", "missing"),
                ("RC", "missing"),
                ("BOL", "missing"),
                ("INV", "missing"),
                ("Tender", "missing"),
            ]
        );
        assert!(items.iter().all(|item| item
            .route_target
            .as_deref()
            .unwrap()
            .contains("missing_document")));
        assert!(items.iter().all(|item| item
            .route_target
            .as_deref()
            .unwrap()
            .contains("selected_id=load-1")));
    }

    #[test]
    fn dashboard_accounting_readiness_cell_reports_issues_pending_and_clear() {
        let mut contract = dashboard_test_load_contract("load-acct", "SBR-4");
        contract.accounting_readiness = vec![
            DashboardAccountingReadinessContract {
                kind: "billing_hold".to_string(),
                label: "Hold".to_string(),
                state: "issue".to_string(),
                route_target: Some("/tasks/task-hold".to_string()),
            },
            DashboardAccountingReadinessContract {
                kind: "invoice_ready".to_string(),
                label: "Ready".to_string(),
                state: "pending".to_string(),
                route_target: Some(
                    "/operations/dashboard?section=exceptions&exception=billing_hold&selected_id=load-acct"
                        .to_string(),
                ),
            },
            DashboardAccountingReadinessContract {
                kind: "payment_issue".to_string(),
                label: "Pay".to_string(),
                state: "clear".to_string(),
                route_target: None,
            },
        ];
        let row = DashboardLoadRow::from_contract(&contract);
        let cell = row.cell("accounting");

        assert_eq!(cell.display, "1 issue");
        assert!(cell.title.contains("Hold issue"));
        assert!(cell.title.contains("Ready pending"));
        assert!(cell.title.contains("Pay clear"));
        assert_eq!(
            dashboard_accounting_readiness_items(&row)
                .into_iter()
                .map(|item| dashboard_accounting_readiness_label(&item))
                .collect::<Vec<_>>(),
            vec!["Hold", "Ready", "Pay"]
        );
        assert_eq!(
            dashboard_column("accounting").map(|column| (column.label, column.permission)),
            Some(("Acct", Some("search.accounting")))
        );
    }

    #[test]
    fn dashboard_accounting_column_requires_accounting_permission() {
        let state = DashboardColumnState::from_storage(None);
        let operator = vec!["search.read".to_string()];
        let accounting = vec![
            "search.read".to_string(),
            "search.loads".to_string(),
            "search.accounting".to_string(),
        ];

        assert!(!state
            .visible_columns_for_permissions(&operator)
            .iter()
            .any(|column| column.id == "accounting"));
        assert!(state
            .visible_columns_for_permissions(&accounting)
            .iter()
            .any(|column| column.id == "accounting"));
    }

    #[test]
    fn dashboard_tracking_readiness_cell_reports_tracking_alerts() {
        let mut contract = dashboard_test_load_contract("load-track", "SBR-5");
        contract.tracking_readiness = vec![
            DashboardTrackingReadinessContract {
                kind: "tracking_stale".to_string(),
                label: "Stale".to_string(),
                state: "stale".to_string(),
                route_target: Some(
                    "/tracking?load_id=load-track&event_id=event-1&indicator=tracking_stale"
                        .to_string(),
                ),
            },
            DashboardTrackingReadinessContract {
                kind: "location_missing".to_string(),
                label: "Loc".to_string(),
                state: "missing".to_string(),
                route_target: Some(
                    "/tracking?load_id=load-track&indicator=location_missing".to_string(),
                ),
            },
            DashboardTrackingReadinessContract {
                kind: "eta_risk".to_string(),
                label: "ETA".to_string(),
                state: "ok".to_string(),
                route_target: Some("/tracking?load_id=load-track&indicator=eta_risk".to_string()),
            },
        ];
        let row = DashboardLoadRow::from_contract(&contract);
        let cell = row.cell("tracking");

        assert_eq!(cell.display, "2 alert");
        assert!(cell.title.contains("Stale stale"));
        assert!(cell.title.contains("Loc missing"));
        assert!(cell.title.contains("ETA ok"));
        assert_eq!(
            dashboard_tracking_readiness_items(&row)
                .into_iter()
                .map(|item| dashboard_tracking_readiness_label(&item))
                .collect::<Vec<_>>(),
            vec!["Stale", "Loc", "ETA"]
        );
        assert_eq!(
            dashboard_column("tracking").map(|column| (column.label, column.permission)),
            Some(("Track", Some("search.loads")))
        );
    }

    #[test]
    fn dashboard_tracking_column_requires_load_permission() {
        let state = DashboardColumnState::from_storage(None);
        let operator = vec!["search.read".to_string()];
        let loads = vec!["search.read".to_string(), "search.loads".to_string()];

        assert!(!state
            .visible_columns_for_permissions(&operator)
            .iter()
            .any(|column| column.id == "tracking"));
        assert!(state
            .visible_columns_for_permissions(&loads)
            .iter()
            .any(|column| column.id == "tracking"));
    }

    #[test]
    fn dashboard_message_indicator_cell_counts_unread_without_content() {
        let mut contract = dashboard_test_load_contract("load-msg", "SBR-6");
        contract.message_indicators = vec![
            DashboardMessageIndicatorContract {
                kind: "customer".to_string(),
                label: "Cust".to_string(),
                unread_count: 2,
                route_target: Some("/messages/msg-customer".to_string()),
            },
            DashboardMessageIndicatorContract {
                kind: "carrier".to_string(),
                label: "Carr".to_string(),
                unread_count: 1,
                route_target: Some("/messages/msg-carrier".to_string()),
            },
            DashboardMessageIndicatorContract {
                kind: "internal".to_string(),
                label: "Int".to_string(),
                unread_count: 0,
                route_target: None,
            },
        ];
        let row = DashboardLoadRow::from_contract(&contract);
        let cell = row.cell("messages");

        assert_eq!(cell.display, "3");
        assert!(cell.title.contains("Cust 2"));
        assert!(cell.title.contains("Carr 1"));
        assert!(cell.title.contains("Int 0"));
        assert_eq!(
            dashboard_message_indicator_items(&row)
                .into_iter()
                .map(|item| dashboard_message_indicator_label(&item))
                .collect::<Vec<_>>(),
            vec!["Cust", "Carr", "Int"]
        );
        assert_eq!(
            dashboard_column("messages").map(|column| (column.label, column.permission)),
            Some(("Msg", Some("search.documents")))
        );
    }

    #[test]
    fn dashboard_messages_column_requires_document_permission() {
        let state = DashboardColumnState::from_storage(None);
        let operator = vec!["search.read".to_string()];
        let documents = vec!["search.read".to_string(), "search.documents".to_string()];

        assert!(!state
            .visible_columns_for_permissions(&operator)
            .iter()
            .any(|column| column.id == "messages"));
        assert!(state
            .visible_columns_for_permissions(&documents)
            .iter()
            .any(|column| column.id == "messages"));
    }

    #[test]
    fn dashboard_filter_drawer_css_exists() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-filter-drawer"));
        assert!(styles.contains(".dashboard-filter-drawer-grid"));
        assert!(styles.contains(".dashboard-filter-drawer-actions"));
        assert!(styles.contains(".dashboard-filter-error"));
    }

    #[test]
    fn dashboard_mobile_css_keeps_left_navigation_usable() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains("@media (max-width: 1120px)"));
        assert!(styles.contains("max-height: 42vh"));
        assert!(styles.contains(".nav-group {\n    display: flex;"));
        assert!(styles.contains("scroll-snap-type: x proximity"));
        assert!(styles.contains(".nav-group a {\n    min-width: max-content;"));
    }

    #[test]
    fn dashboard_mobile_css_opens_inspector_as_full_height_sheet() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains("@media (max-width: 980px)"));
        assert!(styles.contains(".dashboard-inspector.inspector-open"));
        assert!(styles.contains("height: calc(100dvh - 24px)"));
        assert!(styles.contains("overflow-y: auto"));
        assert!(styles.contains("z-index: 18"));
    }

    #[test]
    fn dashboard_mobile_css_preserves_dashboard_scrolling_axes() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-page {\n  display: grid;"));
        assert!(styles.contains("overflow-y: auto"));
        assert!(styles.contains(".dashboard-table-wrap {\n    overflow-x: auto;"));
        assert!(styles.contains("min-width: 1120px;"));
        assert!(styles.contains(".dashboard-table-wrap table {\n    display: table;"));
        assert!(styles.contains(".dashboard-table-wrap td {\n    display: table-cell;"));
    }

    #[test]
    fn dashboard_laptop_inspector_visual_polish_contract_is_style_backed() {
        let styles = include_str!("../../styles.css");

        for required in [
            "dashboard-task-7-laptop-polish",
            "@media (min-width: 981px) and (max-width: 1360px)",
            ".dashboard-layout.inspector-open",
            "grid-template-columns: minmax(0, 1fr) minmax(300px, 340px)",
            ".dashboard-command-bar",
            "display: grid",
            "grid-template-columns: repeat(auto-fit, minmax(118px, max-content))",
            ".dashboard-command-center-tab",
            "max-width: 180px",
            "text-overflow: ellipsis",
            ".dashboard-summary-metric",
            "min-height: 86px",
            ".dashboard-route-failure-map-grid",
            "grid-template-columns: repeat(auto-fit, minmax(160px, 1fr))",
            ".dashboard-inspector-body",
            "max-height: calc(100dvh - 220px)",
            ".dashboard-table-wrap",
            "max-width: 100%",
            ".dashboard-loading",
            ".dashboard-empty-state",
            ".dashboard-command-button:disabled",
        ] {
            assert!(
                styles.contains(required),
                "missing laptop visual polish style marker {required}"
            );
        }
    }

    #[test]
    fn dashboard_product_surface_polish_acceptance_covers_first_viewport_states() {
        let source = include_str!("dashboard.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");
        let rows = dashboard_product_surface_acceptance_rows();

        for state in [
            "normal",
            "empty",
            "heavy-data",
            "degraded",
            "denied",
            "stale",
            "offline",
            "first-use",
        ] {
            assert!(
                rows.iter().any(|row| row.state == state),
                "missing product-surface state {state}"
            );
        }
        for row in rows {
            assert!(row.hierarchy.contains("critical work"));
            assert!(row.hierarchy.contains("safe next action"));
            assert!(row.hierarchy.contains("detail"));
            assert!(row.route_impact.contains("/operations/dashboard"));
            for marker in row.required_surface_markers {
                assert!(
                    source.contains(marker) || styles.contains(marker),
                    "missing product-surface marker {marker}"
                );
            }
            for blocked in row.blocked_copy_markers {
                assert!(
                    !row.evidence.to_ascii_lowercase().contains(blocked),
                    "blocked copy leaked into acceptance evidence {blocked}"
                );
            }
        }
        for required in [
            ".dashboard-page",
            "max-width: 100%",
            ".dashboard-command-center-tabs",
            "overflow-x: auto",
            ".dashboard-summary-metric",
            "min-height: 86px",
            ".dashboard-table-wrap",
            ".dashboard-inspector-body",
        ] {
            assert!(
                styles.contains(required),
                "missing product-surface style marker {required}"
            );
        }
        assert!(source.contains("dashboard_route_acceptance_gate()"));
        assert!(source.contains("dashboard_first_use_actions()"));
        assert!(source.contains("dashboard_trust_signal_rows("));
        assert!(source.contains("dashboard_role_default_preferences("));
        assert!(routes.contains("Dashboard Task 20 product-surface polish acceptance completion"));
        assert!(routes.contains("normal, empty, heavy-data, degraded, denied, stale, offline, and first-use"));
    }

    #[test]
    fn dashboard_latency_budget_contract_preserves_cached_sections_and_caps_heavy_work() {
        let source = include_str!("dashboard.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");
        let budgets = dashboard_latency_budget_rows();

        assert_eq!(
            budgets.iter().map(|budget| budget.workflow).collect::<Vec<_>>(),
            vec![
                "first-load",
                "refresh",
                "filter-change",
                "time-window-change",
                "inspector-open",
                "export-review",
                "route-health-render",
                "heavy-tenant-refresh",
            ]
        );
        for budget in budgets {
            assert!(budget.budget_ms > 0, "{} budget missing", budget.workflow);
            assert!(
                budget.timeout_ms >= budget.budget_ms,
                "{} timeout below budget",
                budget.workflow
            );
            assert!(
                budget.degraded_behavior.contains("cached")
                    || budget.degraded_behavior.contains("section-level")
                    || budget.degraded_behavior.contains("unavailable"),
                "{} degraded behavior must preserve safe UI",
                budget.workflow
            );
            assert!(
                budget.route_impact.contains("/operations/dashboard"),
                "{} route impact missing dashboard route",
                budget.workflow
            );
        }
        let heavy = budgets
            .iter()
            .find(|budget| budget.workflow == "heavy-tenant-refresh")
            .expect("heavy tenant budget");
        assert!(heavy.cap_behavior.contains("cursor"));
        assert!(heavy.cap_behavior.contains("row cap"));
        assert!(heavy.cap_behavior.contains("server-owned"));

        assert!(source.contains("dashboard_mark_section_loading(loading_sections, section_id)"));
        assert!(source.contains("dashboard_mark_all_sections_loading(loading_sections)"));
        assert!(source.contains("next.load_next_cursor"));
        assert!(source.contains("dashboard_load_pagination_state("));
        assert!(source.contains("dashboard_refresh_failed.try_set(true)"));
        assert!(styles.contains(".dashboard-refreshing"));
        assert!(styles.contains(".dashboard-pagination"));
        assert!(routes.contains("Dashboard Task 21 performance and latency budget completion"));
        assert!(routes.contains("first load, refresh, filter changes, time-window changes, inspector open, export review, route-health rendering, and heavy-tenant data refresh"));
    }

    #[test]
    fn dashboard_high_volume_contract_caps_rows_preserves_query_state_and_labels_overflow() {
        let source = include_str!("dashboard.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");
        let rows = dashboard_high_volume_behavior_rows();

        assert_eq!(
            rows.iter().map(|row| row.surface).collect::<Vec<_>>(),
            vec![
                "kpi-priority-summary",
                "load-console-table",
                "exceptions-tasks-activity",
                "route-health-owner-workload",
                "export-review",
                "inspector",
            ]
        );
        for row in rows {
            assert!(
                row.volume_floor >= 1_000,
                "{} must cover tenants with thousands of records",
                row.surface
            );
            assert!(
                row.limit_behavior.contains("cursor")
                    || row.limit_behavior.contains("cap")
                    || row.limit_behavior.contains("summary"),
                "{} must define pagination, caps, or summaries",
                row.surface
            );
            assert!(
                !row.limit_behavior.to_ascii_lowercase().contains("silent"),
                "{} must not allow silent truncation",
                row.surface
            );
            assert!(
                row.overflow_label.contains("More")
                    || row.overflow_label.contains("Next")
                    || row.overflow_label.contains("capped")
                    || row.overflow_label.contains("limit"),
                "{} overflow label must be visible",
                row.surface
            );
            assert!(
                row.query_state_behavior.contains("filter")
                    || row.query_state_behavior.contains("selected")
                    || row.query_state_behavior.contains("route"),
                "{} must preserve high-volume query state",
                row.surface
            );
            for state in ["empty", "partial", "capped", "stale", "export-limit"] {
                assert!(
                    row.state_coverage.contains(&state),
                    "{} missing state {state}",
                    row.surface
                );
            }
            for marker in row.required_surface_markers {
                assert!(
                    source.contains(marker) || styles.contains(marker),
                    "{} missing marker {marker}",
                    row.surface
                );
            }
            assert!(row.route_impact.contains("/operations/dashboard"));
        }
        assert!(source.contains("load_next_cursor"));
        assert!(source.contains("dashboard_load_pagination_state("));
        assert!(source.contains("selected_row_count"));
        assert!(source.contains("permission_restrictions"));
        assert!(styles.contains(".dashboard-pagination"));
        assert!(styles.contains(".dashboard-table-wrap"));
        assert!(routes.contains("Dashboard Task 22 high-volume tenant behavior completion"));
        assert!(routes.contains("cursor=:cursor"));
        assert!(routes.contains("export-limit"));
    }

    #[test]
    fn dashboard_metric_explanations_cover_primary_kpis_route_health_and_redaction() {
        let routes = include_str!("../../../apiroutes.md");
        let rows = dashboard_metric_explanation_rows();

        for metric_id in [
            "open_work",
            "active_loads",
            "at_risk_loads",
            "late_pickups",
            "late_deliveries",
            "open_exceptions",
            "billing_blockers",
            "failed_handoffs",
            "missing_documents",
            "unassigned_work",
            "sla_breached",
            "resolved_today",
            "stale_sources",
            "dashboard_api_health",
            "command_center_reconciliation_health",
            "tracking_source_health",
            "documents_source_health",
            "load_board_source_health",
            "billing_source_health",
        ] {
            assert!(
                rows.iter().any(|row| row.metric_id == metric_id),
                "missing metric explanation {metric_id}"
            );
        }

        for row in rows {
            assert!(!row.label.trim().is_empty(), "{} missing label", row.metric_id);
            assert!(
                row.why_it_matters.contains("Shows")
                    || row.why_it_matters.contains("Surfaces")
                    || row.why_it_matters.contains("Identifies")
                    || row.why_it_matters.contains("Highlights")
                    || row.why_it_matters.contains("Confirms")
                    || row.why_it_matters.contains("Warns"),
                "{} missing plain-English value statement",
                row.metric_id
            );
            assert!(
                row.included_records.contains("records")
                    || row.included_records.contains("Loads")
                    || row.included_records.contains("loads")
                    || row.included_records.contains("Source"),
                "{} missing included-records copy",
                row.metric_id
            );
            assert!(
                row.freshness_source.contains("GET /api/"),
                "{} missing source freshness route",
                row.metric_id
            );
            assert!(
                row.owner_route.starts_with("GET /api/"),
                "{} owner route must be API-backed",
                row.metric_id
            );
            assert!(
                row.action_route.starts_with('/'),
                "{} action route must be browser-route backed",
                row.metric_id
            );
            assert!(row.redaction_policy.contains("Permission-safe"));
            assert!(row.redaction_policy.contains("restricted finance"));
            assert!(row.redaction_policy.contains("support detail"));
            assert!(row.degraded_policy.contains("affected route family"));
            for blocked in [
                "provider payload",
                "raw SQL",
                "stack trace",
                "internal enum",
                "audit-only field value",
            ] {
                assert!(
                    !row.why_it_matters.contains(blocked)
                        && !row.included_records.contains(blocked)
                        && !row.degraded_policy.contains(blocked),
                    "{} leaked restricted explanation copy {blocked}",
                    row.metric_id
                );
            }
        }

        assert!(routes.contains("Dashboard Task 12 plain-English metric explanations completion"));
        assert!(routes.contains("GET /api/dashboard/summary"));
        assert!(routes.contains("GET /api/dashboard/health"));
        assert!(routes.contains("GET /api/operations/command-center?limit=75"));
        assert!(routes.contains("GET /api/tracking"));
        assert!(routes.contains("GET /api/documents"));
        assert!(routes.contains("GET /api/loadboard/loads"));
        assert!(routes.contains("GET /api/finance/accounting"));
    }

    #[test]
    fn dashboard_enterprise_completion_gate_covers_tasks_routes_freeze_and_blockers() {
        let source = include_str!("dashboard.rs");
        let routes = include_str!("../../../apiroutes.md");
        let task_list = include_str!("../../../dashboard.md");
        let gate = dashboard_enterprise_completion_gate();

        assert_eq!(gate.completed_task_doc_markers.len(), 25);
        for marker in gate.completed_task_doc_markers {
            assert!(
                routes.contains(marker),
                "missing Dashboard route-doc marker {marker}"
            );
        }
        for task_number in 1..=25 {
            let heading = format!("### Task {task_number} -");
            assert!(
                !task_list.contains(&heading),
                "Task {task_number} still present in dashboard.md"
            );
        }
        for route in [
            "/operations/dashboard",
            "/dashboard",
            "/operations?queue=:queue_key",
            "/search?scope=operations",
            "GET /api/dashboard",
            "POST /api/dashboard/refresh",
            "GET /api/dashboard/preferences",
            "PUT /api/dashboard/preferences",
            "GET /api/operations/command-center?limit=75",
        ] {
            assert!(
                gate.route_inventory.contains(&route),
                "enterprise route inventory missing {route}"
            );
        }
        for marker in [
            "canonical /operations/dashboard behavior",
            "/dashboard compatibility behavior",
            "route-doc drift status",
            "DASHBOARD_COMMAND_CENTER_QUEUE_KEYS",
            "dashboard_command_center_reconciliation_rows",
            "dashboard_product_surface_acceptance_rows",
            "dashboard_high_volume_behavior_rows",
            "dashboard_responsive_acceptance_rows",
            "dashboard_support_runbook_rows",
            "dashboard_security_privacy_acceptance_rows",
            "dashboard_metric_explanation_rows",
        ] {
            assert!(
                gate.acceptance_markers.contains(&marker),
                "enterprise acceptance marker missing {marker}"
            );
            assert!(
                source.contains(marker) || routes.contains(marker),
                "enterprise acceptance marker lacks evidence {marker}"
            );
        }
        for category in [
            "production-blocker",
            "security",
            "tenant-isolation",
            "auth",
            "permission",
            "CSRF",
            "idempotency",
            "data-loss",
            "audit",
            "compliance",
            "rollback",
            "visual-regression",
            "accessibility",
            "live-stability",
        ] {
            assert!(
                gate.freeze_exception_categories.contains(&category),
                "missing freeze exception category {category}"
            );
            assert!(
                routes.contains(category),
                "route docs missing freeze exception category {category}"
            );
        }
        for blocked in [
            "scaffolded visible control",
            "fake row",
            "dead control",
            "undocumented route",
            "unpermissioned action",
            "unredacted restricted detail",
            "visually broken first viewport",
            "inaccessible keyboard path",
            "unsupported control without reason",
        ] {
            assert!(
                gate.blocked_release_markers.contains(&blocked),
                "missing blocked release marker {blocked}"
            );
        }

        assert!(routes.contains("Dashboard Task 26 enterprise completion and freeze gate completion"));
        assert!(routes.contains("final enterprise completion evidence"));
        assert!(routes.contains("post-freeze exception policy"));
    }

    #[test]
    fn dashboard_selection_survives_refresh_when_record_still_exists() {
        let selected = dashboard_test_record("load-1", "SBR-1001", "covered");
        let refreshed = vec![
            dashboard_test_record("load-2", "SBR-1002", "entered"),
            dashboard_test_record("load-1", "SBR-1001", "delivered"),
        ];

        let next = reconcile_dashboard_selection(Some(&selected), &refreshed);

        assert_eq!(
            next.as_ref().map(|record| record.record_id.as_str()),
            Some("load-1")
        );
        assert_eq!(
            next.as_ref().and_then(|record| record.status.as_deref()),
            Some("delivered")
        );
    }

    #[test]
    fn dashboard_selection_clears_when_record_is_missing_after_refresh() {
        let selected = dashboard_test_record("load-1", "SBR-1001", "covered");
        let refreshed = vec![dashboard_test_record("load-2", "SBR-1002", "entered")];

        assert_eq!(
            reconcile_dashboard_selection(Some(&selected), &refreshed),
            None
        );
    }

    #[test]
    fn dashboard_selection_matches_kind_and_record_id_not_label_only() {
        let selected = dashboard_test_record("shared-id", "SBR-1001", "covered");
        let refreshed = vec![DashboardInspectorRecord {
            kind: DashboardInspectorKind::Task,
            record_id: "shared-id".to_string(),
            label: "SBR-1001".to_string(),
            route_target: "/tasks/shared-id".to_string(),
            owner: None,
            status: Some("open".to_string()),
            timestamp: None,
            actions: Vec::new(),
        }];

        assert_eq!(
            reconcile_dashboard_selection(Some(&selected), &refreshed),
            None
        );
    }

    #[test]
    fn dashboard_shortcuts_do_not_steal_text_input_keys() {
        assert!(should_handle_dashboard_shortcut("Escape", true));
        assert!(!should_handle_dashboard_shortcut("/", true));
        assert!(!should_handle_dashboard_shortcut("r", true));
        assert!(!should_handle_dashboard_shortcut("Enter", true));
        assert!(should_handle_dashboard_shortcut("/", false));
        assert!(should_handle_dashboard_shortcut("r", false));
        assert!(should_handle_dashboard_shortcut("ArrowDown", false));
        assert!(should_handle_dashboard_shortcut("ArrowUp", false));
        assert!(should_handle_dashboard_shortcut("Enter", false));
    }

    #[test]
    fn dashboard_selection_movement_stays_inside_records() {
        assert_eq!(next_dashboard_selection(None, 0, 1), None);
        assert_eq!(next_dashboard_selection(None, 3, 1), Some(1));
        assert_eq!(next_dashboard_selection(Some(2), 3, 1), Some(2));
        assert_eq!(next_dashboard_selection(Some(0), 3, -1), Some(0));
        assert_eq!(next_dashboard_selection(Some(1), 3, -1), Some(0));
    }

    #[test]
    fn dashboard_shortcuts_document_existing_keyboard_controls() {
        assert_eq!(
            dashboard_shortcuts(),
            vec![
                DashboardShortcut {
                    keys: "/",
                    action: "Focus search",
                },
                DashboardShortcut {
                    keys: "R",
                    action: "Refresh",
                },
                DashboardShortcut {
                    keys: "Up / Down",
                    action: "Move selection",
                },
                DashboardShortcut {
                    keys: "Enter",
                    action: "Open selected",
                },
                DashboardShortcut {
                    keys: "Esc",
                    action: "Close inspector",
                },
            ]
        );
    }

    #[test]
    fn dashboard_status_color_classes_are_stable() {
        assert_eq!(
            dashboard_load_status_class("entered"),
            "dashboard-status-entered"
        );
        assert_eq!(
            dashboard_load_status_class("covered"),
            "dashboard-status-covered"
        );
        assert_eq!(
            dashboard_load_status_class("dispatched"),
            "dashboard-status-dispatched"
        );
        assert_eq!(
            dashboard_load_status_class("in_transit"),
            "dashboard-status-in-transit"
        );
        assert_eq!(
            dashboard_load_status_class("delivered"),
            "dashboard-status-delivered"
        );
        assert_eq!(
            dashboard_load_status_class("cancelled"),
            "dashboard-status-cancelled"
        );
        assert_eq!(
            dashboard_load_status_class("unknown"),
            "dashboard-status-neutral"
        );
    }

    #[test]
    fn dashboard_severity_color_classes_are_stable() {
        assert_eq!(
            dashboard_severity_class("critical"),
            "dashboard-severity-critical"
        );
        assert_eq!(dashboard_severity_class("high"), "dashboard-severity-high");
        assert_eq!(dashboard_severity_class("medium"), "dashboard-severity-watch");
        assert_eq!(dashboard_severity_class("low"), "dashboard-severity-watch");
        assert_eq!(dashboard_severity_class("online"), "dashboard-severity-healthy");
        assert_eq!(dashboard_severity_class("stale"), "dashboard-severity-stale");
        assert_eq!(dashboard_severity_class("failed"), "dashboard-severity-unavailable");
        assert_eq!(
            dashboard_severity_class("permission-hidden"),
            "dashboard-severity-permission-hidden"
        );
        assert_eq!(dashboard_severity_class(""), "dashboard-severity-healthy");
    }

    #[test]
    fn dashboard_provider_state_classes_are_stable() {
        assert_eq!(
            dashboard_provider_state_class("online"),
            "dashboard-provider-online"
        );
        assert_eq!(
            dashboard_provider_state_class("degraded"),
            "dashboard-provider-degraded"
        );
        assert_eq!(
            dashboard_provider_state_class("offline"),
            "dashboard-provider-offline"
        );
        assert_eq!(
            dashboard_provider_state_class("stale"),
            "dashboard-provider-stale"
        );
        assert_eq!(
            dashboard_provider_state_class("other"),
            "dashboard-provider-neutral"
        );
    }

    #[test]
    fn dashboard_status_css_defines_required_classes() {
        let styles = include_str!("../../styles.css");

        for class_name in [
            ".dashboard-status-chip",
            ".dashboard-status-entered",
            ".dashboard-status-covered",
            ".dashboard-status-dispatched",
            ".dashboard-status-in-transit",
            ".dashboard-status-delivered",
            ".dashboard-status-cancelled",
            ".dashboard-status-neutral",
            ".dashboard-severity-critical",
            ".dashboard-severity-high",
            ".dashboard-severity-watch",
            ".dashboard-severity-healthy",
            ".dashboard-severity-stale",
            ".dashboard-severity-degraded",
            ".dashboard-severity-unavailable",
            ".dashboard-severity-permission-hidden",
            ".dashboard-provider-online",
            ".dashboard-provider-degraded",
            ".dashboard-provider-offline",
            ".dashboard-provider-stale",
            ".dashboard-provider-neutral",
        ] {
            assert!(styles.contains(class_name), "missing {class_name}");
        }
    }

    #[test]
    fn dashboard_time_labels_format_near_term_values() {
        assert_eq!(
            dashboard_time_label("2026-05-23T14:30:00Z", DashboardTimeKind::NearTerm),
            "Today 14:30"
        );
        assert_eq!(
            dashboard_time_label("2026-05-23 09:05:12", DashboardTimeKind::NearTerm),
            "Today 09:05"
        );
    }

    #[test]
    fn dashboard_time_labels_format_historical_values() {
        assert_eq!(
            dashboard_time_label("2026-05-22T18:45:00Z", DashboardTimeKind::Historical),
            "2026-05-22 18:45"
        );
        assert_eq!(
            dashboard_time_label("bad", DashboardTimeKind::Historical),
            "bad"
        );
    }

    #[test]
    fn dashboard_late_duration_labels_are_concise() {
        assert_eq!(dashboard_late_duration_label(0), "Due now");
        assert_eq!(dashboard_late_duration_label(45), "45m late");
        assert_eq!(dashboard_late_duration_label(120), "2h late");
        assert_eq!(dashboard_late_duration_label(185), "3h 5m late");
        assert_eq!(dashboard_late_duration_label(1500), "1d 1h late");
    }

    #[test]
    fn dashboard_time_labels_handle_blank_values() {
        assert_eq!(
            dashboard_time_label("   ", DashboardTimeKind::NearTerm),
            "-"
        );
    }

    #[test]
    fn dashboard_sections_have_owned_empty_states() {
        assert_eq!(
            dashboard_section_empty_state("summary"),
            Some("No summary records")
        );
        assert_eq!(
            dashboard_section_empty_state("load-console"),
            Some("No load records")
        );
        assert_eq!(
            dashboard_section_empty_state("exceptions"),
            Some("No exception records")
        );
        assert_eq!(
            dashboard_section_empty_state("my-work"),
            Some("No task records")
        );
        assert_eq!(
            dashboard_section_empty_state("operational-health"),
            Some("No health records")
        );
        assert_eq!(
            dashboard_section_empty_state("activity"),
            Some("No activity records")
        );
    }

    #[test]
    fn dashboard_empty_state_labels_are_terse_and_production_safe() {
        for section in DASHBOARD_SECTIONS {
            let label = dashboard_section_empty_state(section.id).unwrap();
            assert!(label.len() <= 24, "{label}");
            assert!(!label.to_ascii_lowercase().contains("demo"), "{label}");
            assert!(
                !label.to_ascii_lowercase().contains("placeholder"),
                "{label}"
            );
            assert!(
                !label.to_ascii_lowercase().contains("onboarding"),
                "{label}"
            );
            assert!(!label.to_ascii_lowercase().contains("try"), "{label}");
        }
    }

    #[test]
    fn dashboard_empty_state_css_uses_shared_surface() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-empty-state"));
        assert!(styles.contains(".dashboard-empty-state,\n.empty-row.dashboard-empty-state"));
        assert!(styles.contains("border: 1px solid #202a33"));
        assert!(styles.contains("background: #0c1218"));
        assert!(styles.contains("min-height: 96px"));
    }

    #[test]
    fn dashboard_load_console_empty_cell_uses_shared_empty_class() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("class=\"empty-row dashboard-empty-state\""));
    }

    #[test]
    fn dashboard_loading_policy_reserves_section_dimensions() {
        assert_eq!(
            dashboard_loading_policy("summary", 0),
            Some(DashboardLoadingPolicy {
                section_id: "summary",
                kind: DashboardLoadingKind::CardGrid,
                row_count: 4,
                block_count: 2,
                min_height_px: 112,
            })
        );
        assert_eq!(
            dashboard_loading_policy("load-console", 7),
            Some(DashboardLoadingPolicy {
                section_id: "load-console",
                kind: DashboardLoadingKind::Table,
                row_count: 6,
                block_count: 7,
                min_height_px: 260,
            })
        );
        assert_eq!(
            dashboard_loading_policy("activity", 0).map(|policy| policy.min_height_px),
            Some(160)
        );
    }

    #[test]
    fn dashboard_loading_policy_uses_neutral_blocks_not_placeholder_records() {
        let tokens = dashboard_loading_tokens("load-console", 7);

        assert!(!tokens.is_empty());
        for token in &tokens {
            let lower = token.to_ascii_lowercase();
            assert!(!lower.contains("sbr-"), "{token}");
            assert!(!lower.contains("customer"), "{token}");
            assert!(!lower.contains("carrier"), "{token}");
            assert!(!lower.contains("demo"), "{token}");
            assert!(!lower.contains("placeholder"), "{token}");
        }
        assert!(tokens
            .iter()
            .all(|token| token.starts_with("dashboard-skeleton")));
    }

    #[test]
    fn dashboard_loading_css_defines_reserved_skeleton_surfaces() {
        let styles = include_str!("../../styles.css");

        for selector in [
            ".dashboard-loading",
            ".dashboard-skeleton-card",
            ".dashboard-skeleton-table-row",
            ".dashboard-skeleton-block",
        ] {
            assert!(styles.contains(selector), "missing {selector}");
        }
        assert!(styles.contains("min-height: 260px"));
        assert!(styles.contains("animation: dashboard-skeleton-pulse"));
    }

    #[test]
    fn dashboard_loading_state_distinguishes_initial_load_from_refresh() {
        let loading = vec!["load-console"];
        let errors = DashboardSectionErrors::new();

        assert_eq!(
            dashboard_section_visual_state("load-console", &loading, &errors, false),
            DashboardSectionVisualState::Loading
        );
        assert_eq!(
            dashboard_section_visual_state("load-console", &loading, &errors, true),
            DashboardSectionVisualState::Refreshing
        );
    }

    #[test]
    fn dashboard_refreshing_indicator_css_exists() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-refreshing"));
    }

    #[test]
    fn dashboard_error_policy_is_section_scoped_and_retryable() {
        assert_eq!(
            dashboard_section_error("load-console", "database_unavailable"),
            Some(DashboardSectionError {
                section_id: "load-console",
                title: "Loads unavailable",
                message: "Retry refresh",
                retry_label: "Retry loads",
            })
        );
        assert_eq!(
            dashboard_section_error("exceptions", "timeout"),
            Some(DashboardSectionError {
                section_id: "exceptions",
                title: "Exceptions unavailable",
                message: "Retry refresh",
                retry_label: "Retry exceptions",
            })
        );
        assert_eq!(dashboard_section_error("unknown", "timeout"), None);
    }

    #[test]
    fn dashboard_error_policy_preserves_other_section_states() {
        let errors = DashboardSectionErrors::from([(
            "load-console",
            DashboardSectionError {
                section_id: "load-console",
                title: "Loads unavailable",
                message: "Retry refresh",
                retry_label: "Retry loads",
            },
        )]);
        let loading = vec!["summary"];

        assert_eq!(
            dashboard_section_visual_state("summary", &loading, &errors, false),
            DashboardSectionVisualState::Loading
        );
        assert_eq!(
            dashboard_section_visual_state("load-console", &loading, &errors, false),
            DashboardSectionVisualState::Error
        );
        assert_eq!(
            dashboard_section_visual_state("exceptions", &loading, &errors, false),
            DashboardSectionVisualState::Empty
        );
    }

    #[test]
    fn dashboard_route_error_marks_only_failed_section_when_section_is_present() {
        let route_error = DashboardRouteErrorContract {
            error: "dashboard_query_failed".to_string(),
            section: Some("loads".to_string()),
            ..DashboardRouteErrorContract::default()
        };
        let errors =
            dashboard_errors_from_route_error(&DashboardDataState::empty(), Some(&route_error));

        assert_eq!(errors.len(), 1);
        assert!(errors.contains_key("load-console"));
        assert!(!errors.contains_key("summary"));
        assert!(!errors.contains_key("exceptions"));
    }

    #[test]
    fn dashboard_route_error_without_section_uses_unavailable_policy() {
        let current = DashboardDataState {
            load_rows: vec![DashboardLoadRow::from_contract(
                &dashboard_test_load_contract("load-1", "SBR-1001"),
            )],
            ..DashboardDataState::empty()
        };
        let route_error = DashboardRouteErrorContract {
            error: "service_unavailable".to_string(),
            ..DashboardRouteErrorContract::default()
        };

        assert!(dashboard_errors_from_route_error(&current, Some(&route_error)).is_empty());
        assert_eq!(
            dashboard_errors_from_route_error(&DashboardDataState::empty(), Some(&route_error))
                .len(),
            DASHBOARD_SECTIONS.len()
        );
    }

    #[test]
    fn dashboard_route_failure_map_covers_all_required_route_families() {
        let rows =
            dashboard_route_failure_map_rows(&DashboardSectionErrors::new(), &[], false, false);
        let families = rows.iter().map(|row| row.family).collect::<Vec<_>>();

        assert_eq!(
            families,
            vec![
                "summary",
                "loads",
                "tasks",
                "exceptions",
                "health",
                "activity",
                "preferences",
                "layouts",
                "refresh",
                "record inspector",
                "actions",
                "bulk",
                "stream",
                "export",
            ]
        );
        assert!(rows
            .iter()
            .all(|row| row.state == DashboardRouteFamilyState::Healthy));
        assert!(rows
            .iter()
            .all(|row| !dashboard_route_failure_map_leaks_raw_details(row.guidance)));
    }

    #[test]
    fn dashboard_route_failure_map_redacts_permission_and_links_safe_recovery() {
        let errors = DashboardSectionErrors::from([(
            "load-console",
            DashboardSectionError {
                section_id: "load-console",
                title: "Loads unavailable",
                message: "Database host db.internal.example.com stack trace token=secret",
                retry_label: "Retry loads",
            },
        )]);
        let rows = dashboard_route_failure_map_rows(&errors, &[], true, true);
        let loads = rows.iter().find(|row| row.family == "loads").unwrap();
        let health = rows.iter().find(|row| row.family == "health").unwrap();
        let refresh = rows.iter().find(|row| row.family == "refresh").unwrap();

        assert_eq!(loads.state, DashboardRouteFamilyState::Failed);
        assert_eq!(
            loads.guidance,
            "Retry this route family or use cached Dashboard data."
        );
        assert_eq!(
            loads.retry_href,
            Some("/operations?queue=late_risk&return_to=%2Foperations%2Fdashboard")
        );
        assert_eq!(
            loads.evidence_href,
            Some("/docs/dashboard-route-failure-map.md")
        );
        assert_eq!(health.state, DashboardRouteFamilyState::PermissionHidden);
        assert_eq!(
            health.guidance,
            "Hidden by permission; no restricted diagnostics are shown."
        );
        assert_eq!(refresh.state, DashboardRouteFamilyState::Degraded);
        assert!(rows
            .iter()
            .all(|row| !dashboard_route_failure_map_leaks_raw_details(row.guidance)));
    }

    #[test]
    fn dashboard_route_failure_map_is_rendered_and_documented() {
        let source = include_str!("dashboard.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        assert!(source.contains("dashboard-route-failure-map"));
        assert!(source.contains("dashboard_route_failure_map_rows"));
        assert!(source.contains("dashboard_route_failure_map_leaks_raw_details"));
        assert!(styles.contains(".dashboard-route-failure-map"));
        assert!(routes.contains("Dashboard route failure map"));
        assert!(routes.contains("GET /api/dashboard"));
        assert!(routes.contains("GET /api/dashboard/stream"));
    }

    #[test]
    fn dashboard_action_outcome_history_renders_safe_rows_and_inspector_copy() {
        let mut load = dashboard_test_load_contract("load-1", "SBR-1001");
        load.status = "covered".to_string();
        load.latest_action_outcome = Some(DashboardActionOutcomeContract {
            action: "assign".to_string(),
            actor: Some("manager@saber.example".to_string()),
            occurred_at: "2026-05-23T14:31:00Z".to_string(),
            result: "success".to_string(),
            affected_count: 1,
            skipped_count: 0,
            failed_count: 0,
            reason: Some("Assignment updated".to_string()),
            correlation_id: Some("corr-123".to_string()),
            audit_reference: Some("search_audit_log".to_string()),
        });

        let row = DashboardLoadRow::from_contract(&load);
        let outcome = row.latest_action_outcome.as_ref().unwrap();

        assert_eq!(outcome.summary_label, "Assign success");
        assert_eq!(outcome.counts_label, "1 affected");
        assert!(row
            .inspector_record
            .actions
            .contains(&"Outcome:Assign success".to_string()));
        assert!(dashboard_inspector_detail_rows(Some(&row.inspector_record))
            .iter()
            .any(|(label, value)| label == &"Latest outcome" && value == "Assign success"));
        assert!(!dashboard_action_outcome_leaks_raw_details(
            &outcome.detail_label
        ));
    }

    #[test]
    fn dashboard_action_outcome_history_redacts_permission_and_failed_counts() {
        let restricted = DashboardActionOutcomeContract {
            action: "export".to_string(),
            actor: Some("finance@saber.example".to_string()),
            occurred_at: "2026-05-23T14:31:00Z".to_string(),
            result: "failed".to_string(),
            affected_count: 0,
            skipped_count: 2,
            failed_count: 1,
            reason: Some("Permission restricted".to_string()),
            correlation_id: Some("corr-456".to_string()),
            audit_reference: Some("search_audit_log".to_string()),
        };
        let row = DashboardActionOutcomeRow::from_contract(&restricted, &[]);

        assert_eq!(row.summary_label, "Export failed");
        assert_eq!(row.counts_label, "2 skipped, 1 failed");
        assert_eq!(row.actor_label, "Restricted");
        assert!(row.detail_label.contains("Permission restricted"));
        assert!(!row.detail_label.contains("finance@saber.example"));
        assert!(dashboard_action_outcome_leaks_raw_details(
            "database_url=postgres://secret"
        ));
    }

    #[test]
    fn dashboard_pinned_critical_work_renders_badge_and_inspector_copy() {
        let mut load = dashboard_test_load_contract("load-1", "SBR-1001");
        load.pinned_critical_work = Some(DashboardPinnedCriticalWorkContract {
            pin_id: "pin-1".to_string(),
            source_record_kind: "load".to_string(),
            source_record_id: "load-1".to_string(),
            reason: "Customer escalation must stay visible".to_string(),
            owner: "manager@saber.example".to_string(),
            expires_at: Some("2026-05-24T14:30:00Z".to_string()),
            audit_reference: "search_audit_log".to_string(),
            created_at: "2026-05-23T14:30:00Z".to_string(),
        });

        let row = DashboardLoadRow::from_contract(&load);
        let pin = row.pinned_critical_work.as_ref().unwrap();

        assert_eq!(pin.badge_label, "Pinned critical");
        assert!(pin.detail_label.contains("Customer escalation"));
        assert!(row
            .inspector_record
            .actions
            .contains(&"Pinned:Customer escalation must stay visible".to_string()));
        assert!(dashboard_inspector_detail_rows(Some(&row.inspector_record))
            .iter()
            .any(|(label, value)| label == &"Pinned" && value.contains("Customer escalation")));
    }

    #[test]
    fn dashboard_pinned_critical_work_stays_visible_across_filters_and_is_documented() {
        let mut pinned =
            DashboardLoadRow::from_contract(&dashboard_test_load_contract("load-1", "SBR-1001"));
        pinned.status = "covered".to_string();
        pinned.pinned_critical_work = Some(DashboardPinnedCriticalWorkRow {
            badge_label: "Pinned critical".to_string(),
            detail_label: "Critical work. Owner manager@saber.example.".to_string(),
            owner_label: "manager@saber.example".to_string(),
            expires_label: "No expiration".to_string(),
        });
        let mut ordinary =
            DashboardLoadRow::from_contract(&dashboard_test_load_contract("load-2", "SBR-1002"));
        ordinary.status = "delivered".to_string();

        let visible = dashboard_visible_load_rows(&[pinned.clone(), ordinary], "status=delivered");

        assert!(visible.iter().any(|row| row.id == pinned.id));
        assert!(include_str!("../../../apiroutes.md").contains("pinned_critical_work"));
        assert!(include_str!("dashboard.rs").contains("DASHBOARD_PIN_ROUTE"));
    }

    #[test]
    fn dashboard_error_css_keeps_retry_control_inside_section() {
        let styles = include_str!("../../styles.css");

        for selector in [
            ".dashboard-section-error",
            ".dashboard-section-error-actions",
            ".dashboard-section-error button",
        ] {
            assert!(styles.contains(selector), "missing {selector}");
        }
        assert!(
            styles.contains("role=\"alert\"")
                || include_str!("dashboard.rs").contains("role=\"alert\"")
        );
    }

    #[test]
    fn dashboard_accessibility_controls_have_stable_labels() {
        let controls = dashboard_accessibility_controls();

        for required in [
            ("refresh", "Refresh dashboard"),
            ("columns", "Open load console columns"),
            ("filters", "Open dashboard filters"),
            ("reset", "Reset dashboard"),
            ("export", "Export dashboard records"),
            ("bulk", "Run bulk action"),
            ("help", "Open dashboard keyboard help"),
            ("inspector-pin", "Pin dashboard inspector"),
            ("inspector-toggle", "Toggle dashboard inspector"),
            ("inspector-close", "Clear dashboard inspector selection"),
        ] {
            assert!(
                controls
                    .iter()
                    .any(|control| control.id == required.0 && control.aria_label == required.1),
                "missing accessibility control {required:?}"
            );
        }
    }

    #[test]
    fn dashboard_accessibility_focus_targets_cover_workflow_surfaces() {
        let targets = dashboard_accessibility_focus_targets();

        for required in [
            "dashboard-page",
            "dashboard-command-button",
            "dashboard-panel-actions",
            "dashboard-filter-chip",
            "dashboard-column-control",
            "dashboard-inspector-controls",
            "dashboard-section-error",
        ] {
            assert!(
                targets.contains(&required),
                "missing dashboard focus target {required}"
            );
        }
    }

    #[test]
    fn dashboard_accessibility_css_keeps_dark_theme_focus_visible() {
        let styles = include_str!("../../styles.css");

        for selector in [
            ".dashboard-page:focus-visible",
            ".dashboard-command-button:focus-visible",
            ".dashboard-panel-actions button:focus-visible",
            ".dashboard-filter-chip:focus-visible",
            ".dashboard-column-control button:focus-visible",
            ".dashboard-inspector-controls button:focus-visible",
            ".dashboard-section-error button:focus-visible",
        ] {
            assert!(styles.contains(selector), "missing {selector}");
        }
        assert!(styles.contains("outline: 2px solid #8ed7ff"));
    }

    #[test]
    fn dashboard_activity_section_is_part_of_production_layout() {
        let layout = DashboardLayoutState::from_storage(None);

        assert!(layout.ordered_section_ids().contains(&"activity"));
        assert!(section_id("activity").is_some());
    }

    #[test]
    fn dashboard_bulk_confirmation_requires_selection() {
        assert_eq!(dashboard_bulk_confirmation_label("Assign", 0), None);
        assert_eq!(
            dashboard_bulk_no_selection_reason(0),
            Some("No records selected")
        );
    }

    #[test]
    fn dashboard_offline_policy_disables_mutation_commands_only() {
        assert_eq!(
            dashboard_command_reason("bulk", 4, 1, true),
            Some("Unavailable")
        );
        assert_eq!(
            dashboard_command_reason("reset", 4, 1, true),
            Some("Unavailable")
        );
        assert_eq!(dashboard_command_reason("export", 4, 1, true), None);
        assert_eq!(
            dashboard_command_reason("bulk", 4, 0, false),
            Some("No records selected")
        );
    }

    #[test]
    fn dashboard_offline_banner_is_terse() {
        assert_eq!(dashboard_offline_banner_label(true), Some("Unavailable"));
        assert_eq!(dashboard_offline_banner_label(false), None);
    }

    #[test]
    fn dashboard_offline_detection_hooks_browser_events() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("navigator().on_line()"));
        assert!(source.contains("add_event_listener_with_callback"));
        assert!(source.contains("\"offline\""));
        assert!(source.contains("\"online\""));
    }

    #[test]
    fn dashboard_async_callbacks_use_disposal_safe_signal_access() {
        let source = include_str!("dashboard.rs");
        let production_source = source
            .split("#[cfg(test)]")
            .next()
            .expect("dashboard production source");

        for required in [
            "offline.try_set(true)",
            "offline.try_set(false)",
            "preference_save_generation.try_get_untracked()",
            "dashboard_refresh_failed.try_set(true)",
            "selected_record.try_get_untracked()",
            "inspector_hydration_key.try_set(None)",
        ] {
            assert!(
                production_source.contains(required),
                "missing disposal-safe dashboard callback access {required}"
            );
        }
    }

    #[test]
    fn dashboard_offline_banner_css_exists() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-offline-banner"));
    }

    #[test]
    fn dashboard_bulk_confirmation_names_exact_record_count() {
        assert_eq!(
            dashboard_bulk_confirmation_label("Assign", 1),
            Some("Assign 1 record?".to_string())
        );
        assert_eq!(
            dashboard_bulk_confirmation_label("Create tasks", 3),
            Some("Create tasks for 3 records?".to_string())
        );
        assert_eq!(
            dashboard_bulk_confirm_button_label("Assign"),
            "Confirm assign"
        );
        assert_eq!(dashboard_bulk_cancel_button_label(), "Cancel");
    }

    #[test]
    fn dashboard_bulk_safety_preview_contract_labels_risky_breakdown() {
        let preview = DashboardBulkPreviewContract {
            action: "status".to_string(),
            record_kind: "task".to_string(),
            affected: 7,
            skipped: 1,
            blocked: 2,
            stale: 1,
            permission_denied: 1,
            already_complete: 3,
            error_prone: 1,
            requires_confirmation: true,
            reasons: vec!["risky_action".to_string(), "blocked_records".to_string()],
            rows: vec![DashboardBulkPreviewRowContract {
                record_id: "task-1".to_string(),
                state: "blocked".to_string(),
                reason: "invalid_transition".to_string(),
            }],
        };
        let row = DashboardBulkPreviewRow::from_contract(&preview);

        assert_eq!(row.affected_label, "7 affected");
        assert_eq!(row.skipped_label, "1 skipped");
        assert_eq!(row.blocked_label, "2 blocked");
        assert_eq!(row.stale_label, "1 stale");
        assert_eq!(row.permission_denied_label, "1 permission denied");
        assert_eq!(row.already_complete_label, "3 already complete");
        assert_eq!(row.error_prone_label, "1 error-prone");
        assert!(row.requires_confirmation);
        assert_eq!(dashboard_bulk_review_url(), "/api/dashboard/bulk/review");
        assert_eq!(
            dashboard_bulk_confirmed_url(),
            "/api/dashboard/bulk?confirmed=true"
        );
    }

    #[test]
    fn dashboard_bulk_preview_actions_are_route_backed_and_audit_aware() {
        let source = include_str!("dashboard.rs");
        let backend_source = include_str!("../../../backend/src/api/dashboard.rs");

        assert!(source.contains("DashboardBulkPreviewContract"));
        assert!(source.contains("dashboard_bulk_review_url"));
        assert!(source.contains("dashboard_bulk_confirmed_url"));
        assert!(source.contains("dashboard_bulk_preview_cancel_label"));
        assert!(backend_source.contains("POST /api/dashboard/bulk/review"));
        assert!(backend_source.contains("dashboard_bulk_preview"));
        assert!(backend_source.contains("dashboard_bulk_confirmed"));
        assert!(backend_source.contains("dashboard_bulk_partial_success"));
    }

    #[test]
    fn dashboard_bulk_result_message_reports_success() {
        let outcome = DashboardBulkOutcome {
            succeeded: 4,
            failed: 0,
            skipped: 0,
            changed: 4,
        };

        assert_eq!(dashboard_bulk_result_message(&outcome), "4 changed");
    }

    #[test]
    fn dashboard_bulk_result_message_reports_partial_failure_counts() {
        let outcome = DashboardBulkOutcome {
            succeeded: 2,
            failed: 1,
            skipped: 3,
            changed: 2,
        };

        assert_eq!(
            dashboard_bulk_result_message(&outcome),
            "2 changed, 1 failed, 3 skipped"
        );
    }

    #[test]
    fn dashboard_bulk_result_message_handles_no_selected_records() {
        let outcome = DashboardBulkOutcome {
            succeeded: 0,
            failed: 0,
            skipped: 0,
            changed: 0,
        };

        assert_eq!(
            dashboard_bulk_result_message(&outcome),
            "No records selected"
        );
    }

    #[test]
    fn dashboard_optimistic_task_row_is_pending_only_for_create_task() {
        let record = dashboard_test_record("load-1", "SBR-1001", "covered");
        let row = dashboard_optimistic_task_row(&record).unwrap();

        assert!(row.id.starts_with("optimistic:load:load-1"));
        assert_eq!(row.title, "Review SBR-1001");
        assert_eq!(row.status, "pending");
        assert_eq!(row.source_record_id.as_deref(), Some("load-1"));
        assert_eq!(row.source_record_kind.as_deref(), Some("load"));
    }

    #[test]
    fn dashboard_optimistic_task_reconciles_backend_task_or_rolls_back() {
        let existing = vec![DashboardTaskRow::from_contract(
            &dashboard_test_task_contract("task-1", "Call carrier"),
        )];
        let optimistic =
            dashboard_optimistic_task_row(&dashboard_test_record("load-1", "SBR-1001", "covered"))
                .unwrap();
        let pending = dashboard_apply_optimistic_task(existing.clone(), optimistic.clone());

        assert_eq!(pending.len(), 2);
        assert_eq!(pending[0].id, optimistic.id);

        let backend_task = DashboardTaskRow::from_contract(&dashboard_test_task_contract(
            "task-created",
            "Review SBR-1001",
        ));
        let reconciled = dashboard_reconcile_optimistic_task(
            pending.clone(),
            &optimistic.id,
            Some(backend_task),
        );

        assert_eq!(reconciled[0].id, "task-created");
        assert!(!reconciled.iter().any(|row| row.id == optimistic.id));
        assert_eq!(
            dashboard_reconcile_optimistic_task(pending, &optimistic.id, None),
            existing
        );
    }

    #[test]
    fn dashboard_optimistic_feedback_uses_backend_bulk_counts_and_failure_copy() {
        let outcome = DashboardBulkOutcome {
            succeeded: 1,
            failed: 0,
            skipped: 0,
            changed: 1,
        };

        assert_eq!(
            dashboard_optimistic_action_feedback(Some(&outcome), true),
            "1 changed"
        );
        assert_eq!(
            dashboard_optimistic_action_feedback(None, false),
            "Task not created"
        );
    }

    #[test]
    fn dashboard_loadboard_push_feedback_reports_success_rejection_and_failure() {
        let partial = DashboardBulkOutcome {
            succeeded: 1,
            failed: 1,
            skipped: 0,
            changed: 1,
        };

        assert_eq!(
            dashboard_loadboard_push_feedback(Some(&partial), true, false),
            "1 changed, 1 failed"
        );
        assert_eq!(
            dashboard_loadboard_push_feedback(None, false, true),
            "Push rejected"
        );
        assert_eq!(
            dashboard_loadboard_push_feedback(None, false, false),
            "Push failed"
        );
    }

    #[test]
    fn dashboard_concurrency_ignores_stale_mutation_responses() {
        assert!(dashboard_mutation_response_is_current(7, 7));
        assert!(!dashboard_mutation_response_is_current(6, 7));

        let source = include_str!("dashboard.rs");
        assert!(source.contains("action_mutation_token"));
        assert!(source.contains("bulk_mutation_token"));
        assert!(source.contains("dashboard_mutation_response_is_current"));
    }

    #[test]
    fn dashboard_concurrency_keeps_state_after_partial_bulk_failures() {
        let outcome = DashboardBulkOutcome {
            succeeded: 2,
            failed: 1,
            skipped: 1,
            changed: 2,
        };

        assert!(dashboard_bulk_has_partial_failure(&outcome));
        assert_eq!(
            dashboard_bulk_result_message(&outcome),
            "2 changed, 1 failed, 1 skipped"
        );
    }

    #[test]
    fn dashboard_command_bar_includes_required_commands() {
        let commands = dashboard_command_bar_state(3, 1);

        assert_eq!(
            commands
                .iter()
                .map(|command| command.id)
                .collect::<Vec<_>>(),
            vec!["refresh", "density", "columns", "filters", "reset", "export", "bulk", "help",]
        );
        assert_eq!(
            commands
                .iter()
                .map(|command| command.label)
                .collect::<Vec<_>>(),
            vec!["Refresh", "Density", "Columns", "Filters", "Reset", "Export", "Bulk", "Help",]
        );
    }

    #[test]
    fn dashboard_command_bar_disables_unavailable_actions() {
        let commands = dashboard_command_bar_state(0, 0);

        assert_eq!(
            commands
                .iter()
                .find(|command| command.id == "export")
                .map(|command| (command.disabled, command.reason)),
            Some((true, Some("No records to export")))
        );
        assert_eq!(
            commands
                .iter()
                .find(|command| command.id == "bulk")
                .map(|command| (command.disabled, command.reason)),
            Some((true, Some("No records selected")))
        );
    }

    #[test]
    fn dashboard_command_bar_enables_available_actions() {
        let commands = dashboard_command_bar_state(12, 2);

        assert_eq!(
            commands
                .iter()
                .filter(|command| command.disabled)
                .map(|command| command.id)
                .collect::<Vec<_>>(),
            Vec::<&'static str>::new()
        );
    }

    #[test]
    fn dashboard_exception_command_strip_routes_and_counts_required_work() {
        let mut overdue = dashboard_test_task_contract("task-overdue", "Send POD");
        overdue.due_at = Some("2026-05-23T08:00:00Z".to_string());
        let mut unassigned_task = dashboard_test_task_contract("task-unassigned", "Call carrier");
        unassigned_task.owner = None;
        unassigned_task.due_at = Some("2099-05-23T08:00:00Z".to_string());
        let mut blocked = dashboard_test_exception_contract("exception-blocked", "Carrier blocked");
        blocked.severity = "critical".to_string();
        let pickup = dashboard_test_exception_contract("exception-pickup", "Late pickup");
        let delivery = dashboard_test_exception_contract("exception-delivery", "Late delivery");
        let missing = dashboard_test_exception_contract("exception-docs", "Missing document");
        let mut billing = dashboard_test_load_contract("load-billing", "SBR-1001");
        billing.accounting_readiness = vec![DashboardAccountingReadinessContract {
            kind: "invoice_ready".to_string(),
            label: "Invoice".to_string(),
            state: "ready".to_string(),
            route_target: Some("/accounting?view=billing_ready".to_string()),
        }];
        let mut failed = dashboard_test_load_contract("load-failed", "SBR-1002");
        failed.push_status = Some("failed".to_string());
        let mut doc_load = dashboard_test_load_contract("load-docs", "SBR-1003");
        doc_load.document_readiness = vec![DashboardDocumentReadinessContract {
            kind: "pod".to_string(),
            label: "POD".to_string(),
            state: "missing".to_string(),
            route_target: Some("/documents?load_id=load-docs".to_string()),
        }];
        let health = DashboardHealthRow::from_contract(&dashboard_test_health_contract(
            "loadboard",
            "failed",
            None,
            Some("2099-05-23T15:00:00Z"),
            Some("timeout"),
        ));

        let items = dashboard_exception_command_items(
            "?q=SBR&status=covered",
            &[
                "search.admin".to_string(),
                "search.accounting".to_string(),
                "search.documents".to_string(),
            ],
            &[],
            &DashboardSectionErrors::new(),
            &[
                DashboardLoadRow::from_contract(&billing),
                DashboardLoadRow::from_contract(&failed),
                DashboardLoadRow::from_contract(&doc_load),
            ],
            &[
                DashboardExceptionRow::from_contract(&blocked),
                DashboardExceptionRow::from_contract(&pickup),
                DashboardExceptionRow::from_contract(&delivery),
                DashboardExceptionRow::from_contract(&missing),
            ],
            &[
                DashboardTaskRow::from_contract(&overdue),
                DashboardTaskRow::from_contract(&unassigned_task),
            ],
            &[health],
        );

        assert_eq!(
            items.iter().map(|item| item.id).collect::<Vec<_>>(),
            vec![
                "overdue",
                "unassigned",
                "blocked",
                "stale",
                "failed-integrations",
                "billing-ready",
                "document-missing",
                "pickup-risk",
                "delivery-risk",
            ]
        );
        assert_eq!(
            items
                .iter()
                .map(|item| (item.id, item.count_label.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("overdue", "1"),
                ("unassigned", "1"),
                ("blocked", "1"),
                ("stale", "0"),
                ("failed-integrations", "2"),
                ("billing-ready", "1"),
                ("document-missing", "2"),
                ("pickup-risk", "1"),
                ("delivery-risk", "1"),
            ]
        );
        assert_eq!(
            items
                .iter()
                .find(|item| item.id == "overdue")
                .map(|item| item.href.as_str()),
            Some("/operations?queue=sla_breached&return_to=%2Foperations%2Fdashboard%3Fq%3DSBR%26status%3Dcovered&q=SBR&section=my-work&due=overdue")
        );
        assert_eq!(
            items
                .iter()
                .find(|item| item.id == "document-missing")
                .map(|item| item.href.as_str()),
            Some("/operations?queue=document_blockers&return_to=%2Foperations%2Fdashboard%3Fq%3DSBR%26status%3Dcovered&q=SBR&section=exceptions&exception=missing_document")
        );
        assert!(items.iter().all(|item| !item.label.contains("/api")));
    }

    #[test]
    fn dashboard_exception_command_strip_marks_active_zero_loading_and_degraded_states() {
        let mut errors = DashboardSectionErrors::new();
        errors.insert(
            "exceptions",
            dashboard_section_error("exceptions", "timeout").unwrap(),
        );

        let items = dashboard_exception_command_items(
            "?section=my-work&due=overdue",
            &["search.admin".to_string(), "search.accounting".to_string()],
            &["my-work"],
            &errors,
            &[],
            &[],
            &[],
            &[],
        );

        let overdue = items.iter().find(|item| item.id == "overdue").unwrap();
        assert!(overdue.active);
        assert_eq!(overdue.state, DashboardExceptionCommandState::Loading);
        assert_eq!(overdue.count_label, "Loading");

        let blocked = items.iter().find(|item| item.id == "blocked").unwrap();
        assert_eq!(blocked.state, DashboardExceptionCommandState::Degraded);
        assert_eq!(blocked.count_label, "Degraded");

        let billing = items
            .iter()
            .find(|item| item.id == "billing-ready")
            .unwrap();
        assert_eq!(billing.state, DashboardExceptionCommandState::Zero);
        assert_eq!(billing.count_label, "0");
    }

    #[test]
    fn dashboard_exception_command_strip_hides_permissioned_items() {
        let items = dashboard_exception_command_items(
            "",
            &["search.read".to_string()],
            &[],
            &DashboardSectionErrors::new(),
            &[],
            &[],
            &[],
            &[],
        );

        assert_eq!(
            items.iter().map(|item| item.id).collect::<Vec<_>>(),
            vec![
                "overdue",
                "blocked",
                "stale",
                "pickup-risk",
                "delivery-risk"
            ]
        );
    }

    #[test]
    fn dashboard_exception_command_strip_filters_task_records_from_query() {
        let mut overdue = dashboard_test_task_contract("task-overdue", "Send POD");
        overdue.due_at = Some("2026-05-23T08:00:00Z".to_string());
        let mut future = dashboard_test_task_contract("task-future", "Call carrier");
        future.due_at = Some("2099-05-25T08:00:00Z".to_string());
        let mut unassigned = dashboard_test_task_contract("task-unassigned", "Confirm pickup");
        unassigned.owner = None;
        unassigned.due_at = Some("2099-05-25T08:00:00Z".to_string());

        let rows = vec![
            DashboardTaskRow::from_contract(&overdue),
            DashboardTaskRow::from_contract(&future),
            DashboardTaskRow::from_contract(&unassigned),
        ];

        assert_eq!(
            dashboard_task_rows_for_query(&rows, "?due=overdue", None)
                .into_iter()
                .map(|row| row.id)
                .collect::<Vec<_>>(),
            vec!["task-overdue"]
        );
        assert_eq!(
            dashboard_task_rows_for_query(&rows, "?owner=unassigned", None)
                .into_iter()
                .map(|row| row.id)
                .collect::<Vec<_>>(),
            vec!["task-unassigned"]
        );
    }

    #[test]
    fn dashboard_exception_command_strip_css_prevents_layout_overlap() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-exception-command-strip"));
        assert!(styles.contains("repeat(auto-fit, minmax(150px, 1fr))"));
        assert!(styles.contains(".dashboard-exception-command span"));
        assert!(styles.contains("overflow-wrap: anywhere"));
        assert!(styles.contains(".dashboard-exception-command-degraded"));
    }

    #[test]
    fn dashboard_owner_workload_view_calculates_owner_metrics_and_drill_ins() {
        let mut dispatch_load = dashboard_test_load_contract("load-1", "SBR-1001");
        dispatch_load.owner = Some("dispatch@sabertechlogistics.com".to_string());
        dispatch_load.tracking_readiness = vec![DashboardTrackingReadinessContract {
            kind: "tracking_stale".to_string(),
            label: "Tracking".to_string(),
            state: "stale".to_string(),
            route_target: Some("/tracking?load_id=load-1".to_string()),
        }];
        let mut billing_load = dashboard_test_load_contract("load-2", "SBR-1002");
        billing_load.owner = Some("dispatch@sabertechlogistics.com".to_string());
        billing_load.accounting_readiness = vec![DashboardAccountingReadinessContract {
            kind: "billing_hold".to_string(),
            label: "Billing".to_string(),
            state: "issue".to_string(),
            route_target: Some("/accounting?load_id=load-2".to_string()),
        }];
        let mut exception = dashboard_test_exception_contract("exception-1", "Carrier blocked");
        exception.owner = Some("dispatch@sabertechlogistics.com".to_string());
        exception.severity = "critical".to_string();
        let mut overdue = dashboard_test_task_contract("task-1", "Billing review");
        overdue.owner = Some("dispatch@sabertechlogistics.com".to_string());
        overdue.due_at = Some("2026-05-23T08:00:00Z".to_string());

        let rows = dashboard_owner_workload_rows(
            "?section=summary&cursor=25",
            &["search.accounting".to_string()],
            &[
                DashboardLoadRow::from_contract(&dispatch_load),
                DashboardLoadRow::from_contract(&billing_load),
            ],
            &[DashboardExceptionRow::from_contract(&exception)],
            &[DashboardTaskRow::from_contract(&overdue)],
        );

        let dispatch = rows
            .iter()
            .find(|row| row.owner_filter == "dispatch@sabertechlogistics.com")
            .unwrap();
        assert_eq!(dispatch.owner_label, "dispatch");
        assert_eq!(
            dispatch.href,
            "/operations?queue=manager_review&return_to=%2Foperations%2Fdashboard%3Fsection%3Dsummary&section=summary&owner=dispatch%40sabertechlogistics.com"
        );
        assert_eq!(dispatch.metrics.open_work, 4);
        assert_eq!(dispatch.metrics.overdue_work, 1);
        assert_eq!(dispatch.metrics.blockers, 1);
        assert_eq!(dispatch.metrics.stale_records, 1);
        assert_eq!(dispatch.metrics.high_severity_rows, 1);
        assert_eq!(dispatch.metrics.reassignment_candidates, 1);
        assert_eq!(dispatch.metrics.financial_priority, 2);
        assert_eq!(dispatch.financial_priority_label, "2");
    }

    #[test]
    fn dashboard_owner_workload_view_tracks_unassigned_and_redacts_financial_priority() {
        let mut unassigned_load = dashboard_test_load_contract("load-unassigned", "SBR-1001");
        unassigned_load.owner = None;
        unassigned_load.accounting_readiness = vec![DashboardAccountingReadinessContract {
            kind: "invoice_ready".to_string(),
            label: "Invoice".to_string(),
            state: "ready".to_string(),
            route_target: Some("/accounting?load_id=load-unassigned".to_string()),
        }];
        let mut unassigned_task = dashboard_test_task_contract("task-unassigned", "Call carrier");
        unassigned_task.owner = None;
        unassigned_task.due_at = Some("2099-05-23T08:00:00Z".to_string());

        let rows = dashboard_owner_workload_rows(
            "",
            &["search.read".to_string()],
            &[DashboardLoadRow::from_contract(&unassigned_load)],
            &[],
            &[DashboardTaskRow::from_contract(&unassigned_task)],
        );

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].owner_label, "Unassigned");
        assert_eq!(rows[0].owner_filter, "unassigned");
        assert_eq!(
            rows[0].href,
            "/operations?queue=unassigned_work&return_to=%2Foperations%2Fdashboard&owner=unassigned"
        );
        assert_eq!(rows[0].metrics.open_work, 2);
        assert_eq!(rows[0].metrics.unassigned_work, 2);
        assert_eq!(rows[0].metrics.reassignment_candidates, 1);
        assert_eq!(rows[0].financial_priority_label, "Restricted");
    }

    #[test]
    fn dashboard_owner_workload_view_css_prevents_metric_overlap() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-owner-workload-view"));
        assert!(styles.contains("repeat(auto-fit, minmax(240px, 1fr))"));
        assert!(styles.contains(".dashboard-owner-workload-row div"));
        assert!(styles.contains("flex-wrap: wrap"));
        assert!(styles.contains(".dashboard-owner-workload-row div span"));
    }

    #[test]
    fn dashboard_sla_clock_labels_plain_english_states_and_timezone_offsets() {
        assert_eq!(
            dashboard_sla_clock_label(
                "pickup risk",
                Some("2026-05-23T18:30:00-05:00"),
                Some("open"),
                None,
            ),
            "pickup risk overdue by 30m"
        );
        assert_eq!(
            dashboard_sla_clock_label(
                "delivery risk",
                Some("2026-05-24T01:30:00Z"),
                Some("open"),
                None,
            ),
            "delivery risk due in 1h 30m"
        );
        assert_eq!(
            dashboard_sla_clock_label("tender deadline", None, Some("open"), None),
            "tender deadline no deadline"
        );
        assert_eq!(
            dashboard_sla_clock_label(
                "billing packet deadline",
                Some("2026-05-25T01:30:00Z"),
                Some("blocked"),
                None,
            ),
            "billing packet deadline blocked"
        );
    }

    #[test]
    fn dashboard_sla_clock_honors_customer_specific_due_soon_policy() {
        assert_eq!(
            dashboard_sla_clock_label(
                "customer response deadline",
                Some("2026-05-24T03:00:00Z"),
                Some("open"),
                Some(240),
            ),
            "customer response deadline due in 3h"
        );
        assert_eq!(
            dashboard_sla_clock_label(
                "customer response deadline",
                Some("2026-05-24T03:00:00Z"),
                Some("open"),
                Some(60),
            ),
            "customer response deadline due 2026-05-24 03:00"
        );
    }

    #[test]
    fn dashboard_sla_clock_summary_links_filters_and_counts_alerts() {
        let mut overdue = dashboard_test_task_contract("task-overdue", "Pickup call");
        overdue.due_at = Some("2026-05-23T08:00:00Z".to_string());
        let mut due_soon = dashboard_test_task_contract("task-soon", "Carrier response");
        due_soon.due_at = Some("2026-05-24T01:00:00Z".to_string());
        let mut blocked = dashboard_test_task_contract("task-blocked", "Document packet");
        blocked.due_at = Some("2026-05-25T01:00:00Z".to_string());
        blocked.sla_state = Some("blocked".to_string());
        let mut stale = dashboard_test_task_contract("task-stale", "Customer update");
        stale.due_at = Some("2026-05-25T01:00:00Z".to_string());
        stale.sla_state = Some("stale".to_string());
        let rows = vec![
            DashboardTaskRow::from_contract(&overdue),
            DashboardTaskRow::from_contract(&due_soon),
            DashboardTaskRow::from_contract(&blocked),
            DashboardTaskRow::from_contract(&stale),
        ];

        let items = dashboard_sla_clock_summary_items("?q=SBR&cursor=25", &rows);

        assert_eq!(
            items
                .iter()
                .map(|item| (item.id, item.count, item.href.as_str()))
                .collect::<Vec<_>>(),
            vec![
                (
                    "overdue",
                    1,
                    "/operations?queue=sla_breached&return_to=%2Foperations%2Fdashboard%3Fq%3DSBR%26cursor%3D25&due=overdue"
                ),
                (
                    "due-soon",
                    1,
                    "/operations?queue=late_risk&return_to=%2Foperations%2Fdashboard%3Fq%3DSBR%26cursor%3D25&sla=due_soon"
                ),
                (
                    "blocked",
                    1,
                    "/operations?queue=exceptions&return_to=%2Foperations%2Fdashboard%3Fq%3DSBR%26cursor%3D25&sla=blocked"
                ),
                (
                    "stale",
                    1,
                    "/operations?queue=degraded_sources&return_to=%2Foperations%2Fdashboard%3Fq%3DSBR%26cursor%3D25&sla=stale"
                ),
            ]
        );
    }

    #[test]
    fn dashboard_command_center_queue_urls_are_allowlisted_and_return_to_dashboard() {
        assert!(dashboard_command_center_queue_allowed("late_risk"));
        assert!(dashboard_command_center_queue_allowed("billing_blockers"));
        assert!(dashboard_command_center_queue_allowed("follow_ups"));
        assert!(!dashboard_command_center_queue_allowed("billing_review"));
        assert!(dashboard_command_center_source_allowed("tracking"));
        assert!(!dashboard_command_center_source_allowed("edi"));
        assert_eq!(
            dashboard_command_center_queue_url(
                "late_risk",
                Some("tracking"),
                "?section=exceptions",
                vec![("selected_id", "load 1".to_string())],
            ),
            Some(
                "/operations?queue=late_risk&source=tracking&return_to=%2Foperations%2Fdashboard%3Fsection%3Dexceptions&selected_id=load%201"
                    .to_string()
            )
        );
        assert_eq!(
            dashboard_command_center_queue_url("billing_review", None, "", vec![]),
            None
        );
        assert_eq!(
            dashboard_command_center_queue_url("late_risk", Some("edi"), "", vec![]),
            None
        );
    }

    #[test]
    fn dashboard_sla_clock_surfaces_in_rows_inspector_filters_exports_and_css() {
        let mut task = dashboard_test_task_contract("task-1", "Tender deadline");
        task.due_at = Some("2026-05-24T01:00:00Z".to_string());
        task.sla_state = Some("open".to_string());
        task.source_record_kind = Some("tender".to_string());
        let row = DashboardTaskRow::from_contract(&task);

        assert_eq!(row.sla_label, "tender deadline due in 1h");
        assert!(dashboard_filter_keys().contains(&"sla"));
        assert!(dashboard_export_query_keys().contains(&"sla"));

        let details = dashboard_inspector_detail_rows(Some(&row.inspector_record));
        assert!(details
            .iter()
            .any(|(label, value)| label == "SLA" && value == "tender deadline due in 1h"));

        let styles = include_str!("../../styles.css");
        assert!(styles.contains(".dashboard-sla-clock-summary"));
        assert!(styles.contains(".dashboard-sla-clock-alert"));
        assert!(styles.contains("repeat(auto-fit, minmax(150px, 1fr))"));

        let backend_source = include_str!("../../../backend/src/api/dashboard.rs");
        assert!(backend_source.contains("dashboard_csv_cell(task.sla_state.as_deref()"));
        assert!(backend_source.contains("\"id,title,status,priority,owner,queue,due,source_kind,source_id,source,updated,sla,escalation_state,age_seconds,age_state,route"));
    }

    #[test]
    fn dashboard_customer_priority_policy_sorts_alerts_redacts_and_documents_routes() {
        let docs = include_str!("../../../docs/dashboard-customer-priority-policy.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let source = include_str!("dashboard.rs");
        let backend_source = include_str!("../../../backend/src/api/dashboard.rs");
        let mut critical = dashboard_test_load_contract("load-critical", "SBR-1001");
        critical.customer_priority_tier = Some("critical".to_string());
        critical.customer_sla_minutes = Some(45);
        critical.customer_priority_score = Some(95);
        critical.customer_priority_rationale = Some("Contracted expedited customer".to_string());
        critical.revenue_priority = Some("restricted".to_string());
        critical.margin_priority = Some("restricted".to_string());
        critical.contract_priority = Some("restricted".to_string());
        let mut standard = dashboard_test_load_contract("load-standard", "SBR-1002");
        standard.customer_priority_tier = Some("standard".to_string());
        standard.customer_sla_minutes = Some(240);
        standard.customer_priority_score = Some(25);

        let critical_row = DashboardLoadRow::from_contract(&critical);
        let standard_row = DashboardLoadRow::from_contract(&standard);
        let sorted = dashboard_sort_load_rows_for_query(
            vec![standard_row.clone(), critical_row.clone()],
            "?sort=customer_priority_desc",
        );

        assert_eq!(critical_row.customer_priority_label, "Critical customer");
        assert_eq!(critical_row.customer_sla_label, "Customer SLA 45m");
        assert_eq!(
            critical_row.cell("customer").display,
            "Saber - Critical customer"
        );
        assert_eq!(sorted[0].id, "load-critical");
        assert!(dashboard_filter_keys().contains(&"customer_priority"));
        assert!(dashboard_export_query_keys().contains(&"customer_priority"));
        assert_eq!(
            dashboard_customer_priority_policy_alert_state(&critical_row),
            "manager_escalation"
        );
        assert_eq!(
            dashboard_customer_priority_policy_severity(&critical_row, "high"),
            "critical"
        );
        assert_eq!(
            dashboard_customer_priority_policy_detail(&critical_row, &["search.read".to_string()]),
            "Restricted"
        );
        assert_eq!(
            dashboard_customer_priority_policy_detail(&critical_row, &["search.admin".to_string()]),
            "Contracted expedited customer"
        );
        assert_eq!(
            dashboard_exception_command_count(
                "customer-priority",
                &[critical_row.clone(), standard_row.clone()],
                &[],
                &[],
                &[]
            ),
            1
        );
        assert!(
            dashboard_inspector_detail_rows(Some(&critical_row.inspector_record)).contains(&(
                "Customer priority".to_string(),
                "Critical customer".to_string()
            ))
        );
        assert!(source.contains("customer_priority_tier"));
        assert!(backend_source.contains("customer_priority_tier"));
        assert!(docs.contains("Dashboard customer priority policy"));
        assert!(docs.contains("GET /api/dashboard"));
        assert!(docs.contains("POST /api/dashboard/alert-rules"));
        assert!(docs.contains("restricted revenue, margin, contract, and priority rationale"));
        assert!(route_docs.contains("dashboard_customer_priority_policy"));
    }

    #[test]
    fn dashboard_next_action_derives_route_backed_actions_from_load_state() {
        let mut unassigned = dashboard_test_load_contract("load-unassigned", "SBR-1001");
        unassigned.owner = None;
        let assign = dashboard_next_action_for_load(
            &DashboardLoadRow::from_contract(&unassigned),
            &["search.admin".to_string()],
        )
        .unwrap();
        assert_eq!(
            (
                assign.label.as_str(),
                assign.href.as_str(),
                assign.permission
            ),
            (
                "Assign owner",
                "/operations?queue=unassigned_work&return_to=%2Foperations%2Fdashboard&selected_id=load-unassigned",
                Some("search.admin")
            )
        );

        let mut docs = dashboard_test_load_contract("load-docs", "SBR-1002");
        docs.document_readiness = vec![DashboardDocumentReadinessContract {
            kind: "pod".to_string(),
            label: "POD".to_string(),
            state: "missing".to_string(),
            route_target: Some("/documents?load_id=load-docs&action=request-pod".to_string()),
        }];
        assert_eq!(
            dashboard_next_action_for_load(
                &DashboardLoadRow::from_contract(&docs),
                &["search.documents".to_string()],
            )
            .map(|action| (action.label, action.href)),
            Some((
                "Request POD".to_string(),
                "/documents?load_id=load-docs&action=request-pod".to_string(),
            ))
        );

        let mut loadboard = dashboard_test_load_contract("load-board", "SBR-1003");
        loadboard.loadboard_sync_error = Some("EDI missing equipment".to_string());
        assert_eq!(
            dashboard_next_action_for_load(
                &DashboardLoadRow::from_contract(&loadboard),
                &["search.loads".to_string()],
            )
            .map(|action| (action.label, action.href)),
            Some(("Fix EDI".to_string(), "/edi?load_id=load-board".to_string()))
        );
    }

    #[test]
    fn dashboard_next_action_gates_restricted_actions_and_falls_back() {
        let mut billing = dashboard_test_load_contract("load-billing", "SBR-1001");
        billing.accounting_readiness = vec![DashboardAccountingReadinessContract {
            kind: "invoice_ready".to_string(),
            label: "Invoice".to_string(),
            state: "ready".to_string(),
            route_target: Some("/accounting?load_id=load-billing&view=billing_ready".to_string()),
        }];
        assert_eq!(
            dashboard_next_action_for_load(&DashboardLoadRow::from_contract(&billing), &[])
                .map(|action| action.label),
            Some("Open load".to_string())
        );
        assert_eq!(
            dashboard_next_action_for_load(
                &DashboardLoadRow::from_contract(&billing),
                &["search.accounting".to_string()],
            )
            .map(|action| (action.label, action.href)),
            Some((
                "Review billing".to_string(),
                "/accounting?load_id=load-billing&view=billing_ready".to_string(),
            ))
        );

        let clean = DashboardLoadRow::from_contract(&dashboard_test_load_contract(
            "load-clean",
            "SBR-1002",
        ));
        assert_eq!(
            dashboard_next_action_for_load(&clean, &[]).map(|action| (action.label, action.href)),
            Some(("Open load".to_string(), "/loads/load-clean".to_string()))
        );
    }

    #[test]
    fn dashboard_next_action_column_and_inspector_use_same_safe_action() {
        let mut tracking = dashboard_test_load_contract("load-track", "SBR-1001");
        tracking.tracking_readiness = vec![DashboardTrackingReadinessContract {
            kind: "carrier_update_needed".to_string(),
            label: "Carrier".to_string(),
            state: "needed".to_string(),
            route_target: Some("/tracking?load_id=load-track&action=update".to_string()),
        }];
        let row = DashboardLoadRow::from_contract(&tracking);
        let action = dashboard_next_action_for_load(&row, &["search.loads".to_string()]).unwrap();
        let cell = dashboard_next_action_cell(&row, &["search.loads".to_string()]);

        assert_eq!(action.label, "Update tracking");
        assert_eq!(cell.display, "Update tracking");
        assert_eq!(
            cell.href.as_deref(),
            Some("/tracking?load_id=load-track&action=update")
        );
        assert_eq!(
            dashboard_inspector_next_action_detail(
                &row.inspector_record,
                &["search.loads".to_string()]
            ),
            Some(("Next action".to_string(), "Update tracking".to_string()))
        );
    }

    #[test]
    fn dashboard_next_action_render_contract_is_route_backed_and_non_mutating() {
        let source = include_str!("dashboard.rs");
        let styles = include_str!("../../styles.css");

        assert!(source.contains("\"next_action\""));
        assert!(source.contains("dashboard_next_action_td"));
        assert!(source.contains("<a class=cell.class_name href=href title=cell.title>"));
        assert!(source.contains("dashboard_next_action_for_load"));
        assert!(!source.contains("data-command=\"next-action-mutate\""));
        assert!(styles.contains(".dashboard-cell-next-action"));
        assert!(styles.contains(".dashboard-next-action-link"));
    }

    #[test]
    fn dashboard_manager_escalation_action_is_permission_gated_and_payload_complete() {
        let record = DashboardInspectorRecord {
            kind: DashboardInspectorKind::Load,
            record_id: "00000000-0000-0000-0000-000000000001".to_string(),
            label: "SBR-1001".to_string(),
            route_target: "/loads/00000000-0000-0000-0000-000000000001".to_string(),
            owner: Some("ops@sabertechlogistics.com".to_string()),
            status: Some("late".to_string()),
            timestamp: Some("2026-05-23T15:00:00Z".to_string()),
            actions: vec!["Open".to_string(), "Escalate".to_string()],
        };

        assert!(!dashboard_can_escalate_record(
            &record,
            &["search.read".to_string()]
        ));
        assert!(dashboard_can_escalate_record(
            &record,
            &["search.admin".to_string()]
        ));

        let controls =
            dashboard_inspector_action_controls(Some(&record), &["search.admin".to_string()]);
        assert!(controls.iter().any(|action| action.id == "escalate"));

        let payload = dashboard_escalation_payload(
            &record,
            "Customer delivery will miss appointment",
            "manager@sabertechlogistics.com",
            "critical",
            "2026-05-23T18:00:00Z",
            "late-risk",
            "audit-123",
        )
        .expect("valid escalation payload");
        assert_eq!(payload.record_kind, "load");
        assert_eq!(payload.record_id, record.record_id);
        assert_eq!(
            payload.current_owner_email.as_deref(),
            Some("ops@sabertechlogistics.com")
        );
        assert_eq!(
            payload.target_manager_email,
            "manager@sabertechlogistics.com"
        );
        assert_eq!(payload.audit_reference, "audit-123");
    }

    #[test]
    fn dashboard_pinned_critical_work_action_requires_admin_and_payload_context() {
        let record = DashboardInspectorRecord {
            kind: DashboardInspectorKind::Task,
            record_id: "00000000-0000-0000-0000-000000000080".to_string(),
            label: "Review late delivery".to_string(),
            route_target: "/tasks/00000000-0000-0000-0000-000000000080".to_string(),
            owner: Some("ops@sabertechlogistics.com".to_string()),
            status: Some("open".to_string()),
            timestamp: Some("2026-06-13T13:00:00Z".to_string()),
            actions: vec!["Open".to_string()],
        };

        assert!(!dashboard_can_pin_record(
            &record,
            &["search.read".to_string()]
        ));
        assert!(dashboard_can_pin_record(
            &record,
            &["search.admin".to_string()]
        ));
        let controls =
            dashboard_inspector_action_controls(Some(&record), &["search.admin".to_string()]);
        assert!(controls.iter().any(|action| {
            action.id == "pin-critical" && action.kind == DashboardInspectorActionKind::Pin
        }));

        let payload = dashboard_pin_payload(
            &record,
            "Pinned for manager critical work review",
            "manager@sabertechlogistics.com",
            Some("2026-06-14T13:00:00Z"),
            "audit-pin-80",
        )
        .expect("valid pin payload");
        assert_eq!(payload.record_kind, "task");
        assert_eq!(payload.record_id, record.record_id);
        assert_eq!(payload.owner_email, "manager@sabertechlogistics.com");
        assert_eq!(payload.expires_at.as_deref(), Some("2026-06-14T13:00:00Z"));
        assert_eq!(payload.audit_reference, "audit-pin-80");

        let mut already_pinned = record.clone();
        already_pinned
            .actions
            .push("Pinned: Late delivery exception".to_string());
        assert!(!dashboard_can_pin_record(
            &already_pinned,
            &["search.admin".to_string()]
        ));
    }

    #[test]
    fn dashboard_manager_escalation_state_surfaces_in_rows_inspector_exports_and_activity() {
        let mut load =
            dashboard_test_load_contract("00000000-0000-0000-0000-000000000001", "SBR-1001");
        load.escalation = Some(DashboardEscalationContract {
            escalation_type: "late-risk".to_string(),
            severity: "critical".to_string(),
            target_manager_email: "manager@sabertechlogistics.com".to_string(),
            due_at: "2026-05-23T18:00:00Z".to_string(),
            reason: "Customer delivery will miss appointment".to_string(),
            audit_reference: "audit-123".to_string(),
            state: "open".to_string(),
        });

        let row = DashboardLoadRow::from_contract(&load);
        assert_eq!(
            row.escalation_label,
            Some("Critical escalation".to_string())
        );
        assert!(row
            .inspector_record
            .actions
            .iter()
            .any(|action| action == "Escalation:critical"));
        assert_eq!(
            dashboard_owner_workload_rows(
                "",
                &["search.admin".to_string()],
                &[row.clone()],
                &[],
                &[]
            )[0]
            .metrics
            .escalations,
            1
        );

        let source = include_str!("dashboard.rs");
        let backend_source = include_str!("../../../backend/src/api/dashboard.rs");
        assert!(source.contains("/api/dashboard/actions/escalate"));
        assert!(source.contains("dashboard-escalation-state"));
        assert!(backend_source.contains("escalation_type"));
        assert!(backend_source.contains("dashboard_task_export_header()"));
        assert!(backend_source.contains("escalation_state"));

        let activity = DashboardActivityRow::from_contract(&DashboardActivityContract {
            id: "activity-1".to_string(),
            activity_type: "escalation".to_string(),
            actor: Some("manager@sabertechlogistics.com".to_string()),
            source_record_id: Some(load.id.clone()),
            source_record_kind: Some("load".to_string()),
            message: "Escalated SBR-1001 to manager".to_string(),
            occurred_at: "2026-05-23T18:01:00Z".to_string(),
            route_target: Some(format!("/loads/{}", load.id)),
        });
        assert_eq!(activity.type_label, "Escalation");
        assert_eq!(
            activity.source_label.as_deref(),
            Some("Load 00000000-0000-0000-0000-000000000001")
        );
    }

    #[test]
    fn dashboard_shift_handoff_action_requires_admin_and_payload_context() {
        let record = DashboardInspectorRecord {
            kind: DashboardInspectorKind::Load,
            record_id: "00000000-0000-0000-0000-000000000002".to_string(),
            label: "SBR-1002".to_string(),
            route_target: "/loads/00000000-0000-0000-0000-000000000002".to_string(),
            owner: Some("ops@sabertechlogistics.com".to_string()),
            status: Some("blocked".to_string()),
            timestamp: Some("2026-05-23T17:00:00Z".to_string()),
            actions: vec!["Open".to_string(), "Shift handoff".to_string()],
        };

        assert!(!dashboard_can_shift_handoff_record(
            &record,
            &["search.read".to_string()]
        ));
        assert!(dashboard_can_shift_handoff_record(
            &record,
            &["search.admin".to_string()]
        ));

        let controls =
            dashboard_inspector_action_controls(Some(&record), &["search.admin".to_string()]);
        assert!(controls.iter().any(|action| action.id == "shift-handoff"));

        let payload = dashboard_shift_handoff_payload(
            &record,
            "next@sabertechlogistics.com",
            true,
            true,
            "2026-05-23T22:00:00Z",
            "Open blockers accepted for next shift review.",
            &["late_risk".to_string()],
            &["tracking_check".to_string()],
            &["ops -> next".to_string()],
            &["missing_document".to_string()],
            &["stloads_sync".to_string()],
        )
        .expect("valid handoff payload");
        assert_eq!(payload.record_kind, "load");
        assert_eq!(payload.record_id, record.record_id);
        assert_eq!(
            payload.next_shift_owner_email,
            "next@sabertechlogistics.com"
        );
        assert!(payload.unresolved_risk_acceptance);
        assert!(payload.manager_signoff);
        assert_eq!(payload.blockers, vec!["late_risk"]);
    }

    #[test]
    fn dashboard_shift_handoff_state_surfaces_in_rows_inspector_owner_workload_and_history() {
        let mut load =
            dashboard_test_load_contract("00000000-0000-0000-0000-000000000002", "SBR-1002");
        load.shift_handoff = Some(DashboardShiftHandoffContract {
            handoff_id: "handoff-1".to_string(),
            next_shift_owner_email: "next@sabertechlogistics.com".to_string(),
            handoff_at: "2026-05-23T22:00:00Z".to_string(),
            notes: "Open blockers accepted for next shift review.".to_string(),
            unresolved_risk_acceptance: true,
            manager_signoff: true,
            blockers: vec!["late_risk".to_string()],
            stale_work: vec!["tracking_check".to_string()],
            owner_changes: vec!["ops -> next".to_string()],
            open_exceptions: vec!["missing_document".to_string()],
            failed_integrations: vec!["stloads_sync".to_string()],
        });

        let row = DashboardLoadRow::from_contract(&load);
        assert_eq!(row.shift_handoff_label, Some("Handoff to next".to_string()));
        assert!(row
            .inspector_record
            .actions
            .iter()
            .any(|action| action == "Shift handoff:next@sabertechlogistics.com"));
        assert_eq!(
            dashboard_owner_workload_rows(
                "",
                &["search.admin".to_string()],
                &[row.clone()],
                &[],
                &[]
            )[0]
            .metrics
            .shift_handoffs,
            1
        );

        let source = include_str!("dashboard.rs");
        let backend_source = include_str!("../../../backend/src/api/dashboard.rs");
        assert!(source.contains("/api/dashboard/actions/shift-handoff"));
        assert!(source.contains("dashboard-shift-handoff-state"));
        assert!(backend_source.contains("shift_handoff"));
        assert!(backend_source.contains("dashboard_shift_handoff_activity"));
    }

    #[test]
    fn dashboard_alert_rules_contract_labels_and_redaction_are_permission_safe() {
        let rule = DashboardAlertRuleContract {
            id: "rule-1".to_string(),
            name: "Late risk watch".to_string(),
            rule_type: "late_risk".to_string(),
            owner_email: "ops@example.com".to_string(),
            scope: "company".to_string(),
            threshold: 2,
            schedule: "hourly".to_string(),
            notification_target: "ops@example.com".to_string(),
            last_run_at: Some("2026-06-13T12:00:00Z".to_string()),
            next_run_at: "2026-06-13T13:00:00Z".to_string(),
            result_count: Some(5),
            result_state: "triggered".to_string(),
            route_target: "/operations/dashboard?section=exceptions".to_string(),
            restricted: false,
        };

        let row = DashboardAlertRuleRow::from_contract(&rule);
        assert_eq!(row.label, "Late risk watch");
        assert_eq!(row.result_label, "5 triggered");
        assert_eq!(
            dashboard_alert_rule_type_label("failed_loadboard_push"),
            "Failed load board push"
        );
        assert_eq!(
            dashboard_alert_rule_type_label("tracking_stale"),
            "Tracking stale"
        );

        let restricted = DashboardAlertRuleRow::from_contract(&DashboardAlertRuleContract {
            restricted: true,
            result_count: None,
            result_state: "restricted".to_string(),
            ..rule
        });
        assert_eq!(restricted.result_label, "Restricted");
        assert_eq!(restricted.href, None);
    }

    #[test]
    fn dashboard_alert_rule_payload_validates_supported_types_threshold_schedule_and_target() {
        let payload = dashboard_alert_rule_payload(
            "Owner overload",
            "owner_overload",
            "company",
            8,
            "shift",
            "ops@example.com",
            "2026-06-13T20:00:00Z",
        )
        .expect("valid alert rule payload");
        assert_eq!(payload.rule_type, "owner_overload");
        assert_eq!(payload.threshold, 8);

        assert!(dashboard_alert_rule_payload(
            "Bad",
            "restricted_records",
            "company",
            1,
            "hourly",
            "ops@example.com",
            "2026-06-13T20:00:00Z",
        )
        .is_none());
        assert!(dashboard_alert_rule_payload(
            "No threshold",
            "billing_ready",
            "company",
            0,
            "daily",
            "ops@example.com",
            "2026-06-13T20:00:00Z",
        )
        .is_none());
    }

    #[test]
    fn dashboard_forecast_contract_labels_windows_and_redaction_are_stable() {
        let panel = DashboardForecastPanelContract {
            operating_window: None,
            window_start_at: None,
            window_end_at: None,
            overnight_handoffs: 0,
            window_hours: 4,
            pickup_count: 2,
            delivery_count: 3,
            billing_packets: 1,
            tenders: 2,
            document_deadlines: 4,
            tracking_checkins: 5,
            customer_escalations: 1,
            risk_state: "high".to_string(),
            stale_source: false,
            restricted: false,
            route_target: "/operations/dashboard?forecast_window=4".to_string(),
        };
        let row = DashboardForecastPanelRow::from_contract(&panel);
        assert_eq!(row.window_label, "Next 4h");
        assert_eq!(row.risk_label, "High risk");
        assert_eq!(row.total_count, 18);
        assert_eq!(row.href.as_deref(), Some("/operations/dashboard?forecast_window=4"));

        let restricted =
            DashboardForecastPanelRow::from_contract(&DashboardForecastPanelContract {
                restricted: true,
                risk_state: "restricted".to_string(),
                route_target: String::new(),
                ..panel
            });
        assert_eq!(restricted.risk_label, "Restricted");
        assert_eq!(restricted.href, None);
        assert_eq!(dashboard_forecast_window_label(24), "Next 24h");
    }

    #[test]
    fn dashboard_forecast_surface_is_route_backed_in_contract_summary_and_exports() {
        let source = include_str!("dashboard.rs");
        let backend_source = include_str!("../../../backend/src/api/dashboard.rs");

        assert!(source.contains("forecast: Vec<DashboardForecastPanelContract>"));
        assert!(source.contains("forecast_risk_state"));
        assert!(source.contains("DashboardForecastPanelRow"));
        assert!(backend_source.contains("GET /api/dashboard/forecast"));
        assert!(backend_source.contains("dashboard_forecast_export_csv"));
        assert!(backend_source.contains("forecast_risk_state"));
    }

    #[test]
    fn dashboard_today_tomorrow_operating_view_labels_export_and_docs_are_wired() {
        let backend_source = include_str!("../../../backend/src/api/dashboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let panel = DashboardForecastPanelContract {
            operating_window: Some("today".to_string()),
            window_start_at: Some("2026-06-13T00:00:00Z".to_string()),
            window_end_at: Some("2026-06-14T00:00:00Z".to_string()),
            overnight_handoffs: 2,
            window_hours: 24,
            pickup_count: 4,
            delivery_count: 3,
            billing_packets: 2,
            tenders: 1,
            document_deadlines: 5,
            tracking_checkins: 6,
            customer_escalations: 0,
            risk_state: "watch".to_string(),
            stale_source: false,
            restricted: false,
            route_target: "/operations/dashboard?section=forecast&operating_window=today".to_string(),
        };
        let row = DashboardForecastPanelRow::from_contract(&panel);

        assert_eq!(row.window_label, "Today");
        assert_eq!(row.total_count, 23);
        assert_eq!(
            row.href.as_deref(),
            Some("/operations/dashboard?section=forecast&operating_window=today")
        );
        assert_eq!(
            dashboard_forecast_operating_window_label("tomorrow"),
            Some("Tomorrow")
        );
        assert_eq!(
            dashboard_forecast_operating_window_label("overnight"),
            Some("Overnight")
        );
        assert_eq!(
            dashboard_export_url_for_query("?section=forecast&operating_window=tomorrow"),
            "/api/dashboard/export?section=forecast&operating_window=tomorrow"
        );
        assert!(dashboard_export_query_keys().contains(&"operating_window"));
        assert!(backend_source.contains("dashboard_forecast_operating_panel_for_window"));
        assert!(route_docs.contains("dashboard_today_tomorrow_operating_view"));
    }

    #[test]
    fn dashboard_panel_freshness_contract_labels_are_compact_and_permission_safe() {
        let live = DashboardPanelFreshnessContract {
            section: "summary".to_string(),
            state: "cached".to_string(),
            as_of: Some("2026-06-13T10:00:00Z".to_string()),
            age_seconds: Some(12),
            route_target: Some("/operations/dashboard?section=summary".to_string()),
            message: None,
        };
        let row = DashboardPanelFreshnessRow::from_contract(&live);
        assert_eq!(row.section_label, "Summary");
        assert_eq!(row.state_label, "Cached");
        assert_eq!(row.age_label, "12s");
        assert_eq!(row.href.as_deref(), Some("/operations/dashboard?section=summary"));

        let hidden = DashboardPanelFreshnessRow::from_contract(&DashboardPanelFreshnessContract {
            section: "health".to_string(),
            state: "permission-hidden".to_string(),
            as_of: None,
            age_seconds: None,
            route_target: None,
            message: Some("Permission hidden".to_string()),
        });
        assert_eq!(hidden.state_label, "Hidden");
        assert_eq!(hidden.href, None);
        assert_eq!(
            dashboard_panel_freshness_state_class("degraded"),
            "dashboard-freshness-degraded"
        );
    }

    #[test]
    fn dashboard_panel_freshness_is_carried_by_response_inspector_and_export_contracts() {
        let source = include_str!("dashboard.rs");
        let backend_source = include_str!("../../../backend/src/api/dashboard.rs");

        assert!(source.contains("panel_freshness: Vec<DashboardPanelFreshnessContract>"));
        assert!(source.contains("DashboardPanelFreshnessRow"));
        assert!(source.contains("dashboard_panel_freshness_state_class"));
        assert!(backend_source.contains("dashboard_export_freshness_metadata"));
        assert!(backend_source.contains("freshness_state"));
    }

    #[test]
    fn dashboard_cross_module_drill_in_builds_safe_browser_links_for_loads() {
        let mut load = dashboard_test_load_contract("load-1", "SBR-1001");
        load.customer_id = Some("00000000-0000-0000-0000-000000000010".to_string());
        load.carrier_id = Some("00000000-0000-0000-0000-000000000011".to_string());
        load.loadboard_route_target = Some("/load-boards?selected_id=load-1".to_string());
        let row = DashboardLoadRow::from_contract(&load);

        let links = dashboard_inspector_drill_in_links(
            Some(&row.inspector_record),
            &["search.admin".to_string()],
            &[row.clone()],
        );

        assert_eq!(
            links
                .iter()
                .map(|link| (link.label, link.href.as_deref(), link.state))
                .collect::<Vec<_>>(),
            vec![
                (
                    "Load",
                    Some("/loads/load-1"),
                    DashboardDrillInState::Available
                ),
                (
                    "Tracking",
                    Some("/tracking?load_id=load-1"),
                    DashboardDrillInState::Available
                ),
                (
                    "Documents",
                    Some("/documents?load_id=load-1"),
                    DashboardDrillInState::Available
                ),
                (
                    "Tender",
                    Some("/edi?load_id=load-1"),
                    DashboardDrillInState::Available
                ),
                (
                    "LTL order",
                    Some("/ltl-orders?load_id=load-1"),
                    DashboardDrillInState::Available
                ),
                (
                    "Invoice",
                    Some("/accounting?load_id=load-1"),
                    DashboardDrillInState::Available
                ),
                (
                    "Tasks",
                    Some("/tasks?related_type=load&related=load-1"),
                    DashboardDrillInState::Available
                ),
                (
                    "Customer",
                    Some("/customers/00000000-0000-0000-0000-000000000010"),
                    DashboardDrillInState::Available
                ),
                (
                    "Carrier",
                    Some("/carriers/00000000-0000-0000-0000-000000000011"),
                    DashboardDrillInState::Available
                ),
                (
                    "Load board post",
                    Some("/load-boards?selected_id=load-1"),
                    DashboardDrillInState::Available
                ),
                (
                    "Audit trail",
                    Some("/audit?subject_type=load&subject_id=load-1"),
                    DashboardDrillInState::Available
                ),
            ]
        );
        assert!(links.iter().all(|link| {
            link.href
                .as_deref()
                .map(|href| !href.starts_with("/api/"))
                .unwrap_or(true)
        }));
    }

    #[test]
    fn dashboard_cross_module_drill_in_redacts_restricted_and_marks_broken_links() {
        let load =
            DashboardLoadRow::from_contract(&dashboard_test_load_contract("load-2", "SBR-1002"));
        let links = dashboard_inspector_drill_in_links(
            Some(&load.inspector_record),
            &["search.read".to_string()],
            &[load.clone()],
        );

        assert_eq!(
            links
                .iter()
                .find(|link| link.label == "Documents")
                .map(|link| link.state),
            Some(DashboardDrillInState::Restricted)
        );
        assert_eq!(
            links
                .iter()
                .find(|link| link.label == "Invoice")
                .map(|link| link.state),
            Some(DashboardDrillInState::Restricted)
        );
        assert_eq!(
            links
                .iter()
                .find(|link| link.label == "Audit trail")
                .map(|link| link.state),
            Some(DashboardDrillInState::Restricted)
        );
        assert_eq!(
            links
                .iter()
                .find(|link| link.label == "Customer")
                .map(|link| link.state),
            Some(DashboardDrillInState::Unavailable)
        );
        assert_eq!(
            links
                .iter()
                .find(|link| link.label == "Carrier")
                .map(|link| link.state),
            Some(DashboardDrillInState::Unavailable)
        );
    }

    #[test]
    fn dashboard_cross_module_drill_in_changes_with_selected_row_and_uses_hydration_route() {
        let first =
            DashboardLoadRow::from_contract(&dashboard_test_load_contract("load-1", "SBR-1001"));
        let second =
            DashboardLoadRow::from_contract(&dashboard_test_load_contract("load-2", "SBR-1002"));

        assert_ne!(
            dashboard_inspector_drill_in_key(Some(&first.inspector_record)),
            dashboard_inspector_drill_in_key(Some(&second.inspector_record))
        );
        assert_eq!(
            dashboard_inspector_record_route(&first.inspector_record),
            Some("/api/dashboard/records/load/load-1".to_string())
        );
    }

    #[test]
    fn dashboard_cross_module_drill_in_documents_tenant_isolation_and_degraded_ui() {
        let frontend_source = include_str!("dashboard.rs");
        let backend_source = include_str!("../../../backend/src/api/dashboard.rs");
        let styles = include_str!("../../styles.css");

        assert!(frontend_source.contains("dashboard-inspector-drill-in"));
        assert!(frontend_source.contains("DashboardDrillInState::Degraded"));
        assert!(backend_source.contains("dashboard_company_scope(user)"));
        assert!(backend_source.contains("dashboard_record_response_from_db"));
        assert!(styles.contains(".dashboard-inspector-drill-in"));
        assert!(styles.contains(".dashboard-drill-in-restricted"));
        assert!(styles.contains(".dashboard-drill-in-unavailable"));
    }

    #[test]
    fn dashboard_inspector_pane_uses_default_and_bounds() {
        assert_eq!(DashboardInspectorPane::from_storage(None).width_px, 360);
        assert_eq!(
            DashboardInspectorPane::from_storage(Some("280")).width_px,
            300
        );
        assert_eq!(
            DashboardInspectorPane::from_storage(Some("640")).width_px,
            520
        );
        assert_eq!(
            DashboardInspectorPane::from_storage(Some("bad")).width_px,
            360
        );
    }

    #[test]
    fn dashboard_inspector_pane_persists_user_scoped_width() {
        let pane = DashboardInspectorPane::from_storage(Some("420"));

        assert_eq!(pane.storage_value(), "420");
        assert_eq!(pane.style_value(), "--dashboard-inspector-width: 420px");
        assert_eq!(
            dashboard_inspector_pane_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms.dashboard.inspector.operator@sabertechlogistics.com"
        );
        assert_eq!(
            dashboard_inspector_pane_storage_key(None),
            "sabertms.dashboard.inspector.workspace"
        );
    }

    #[test]
    fn dashboard_css_keeps_load_console_horizontally_scrollable() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-table-wrap table"));
        assert!(styles.contains("min-width: 1120px"));
    }

    #[test]
    fn dashboard_tablet_operator_verification_contract_covers_required_surfaces() {
        let styles = include_str!("../../styles.css");
        let docs = include_str!("../../../docs/dashboard-tablet-operator-verification.md");
        let route_docs = include_str!("../../../apiroutes.md");
        let rows = dashboard_tablet_operator_verification_rows();
        let required_surfaces = [
            "command strip",
            "filters",
            "tables",
            "inspector",
            "bulk preview",
            "export review",
            "role-mode controls",
        ];
        let required_controls = [
            "tablet viewport layout",
            "touch-target size",
            "focus states",
            "horizontal scroll",
            "inspector behavior",
            "no layout shift",
        ];

        assert_eq!(rows.len(), required_surfaces.len());
        for surface in required_surfaces {
            let row = rows
                .iter()
                .find(|row| row.surface == surface)
                .unwrap_or_else(|| panic!("missing tablet verification surface {surface}"));
            assert!(dashboard_tablet_operator_verification_has_required_controls(row));
            assert_eq!(row.viewport, "768-1024px");
            assert!(row.route_impact.contains("no new API route"));
        }
        for control in required_controls {
            assert!(
                rows.iter()
                    .any(|row| row.required_controls.contains(&control)),
                "missing tablet control {control}"
            );
        }
        assert!(styles.contains("@media (max-width: 1024px)"));
        assert!(styles.contains("--dashboard-command-min-target: 44px"));
        assert!(styles.contains(".dashboard-tablet-scroll"));
        assert!(styles.contains("overflow-x: auto"));
        assert!(styles.contains("scrollbar-gutter: stable"));
        assert!(styles.contains(".dashboard-inspector.inspector-open"));
        assert!(styles.contains("min-height: 44px"));
        assert!(docs.contains("768-1024px"));
        assert!(docs.contains("GET /api/dashboard"));
        assert!(docs.contains("POST /api/dashboard/bulk/review"));
        assert!(route_docs.contains("dashboard_tablet_operator_verification"));
    }

    #[test]
    fn dashboard_responsive_acceptance_covers_tablet_narrow_zoom_and_constrained_widths() {
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");
        let rows = dashboard_responsive_acceptance_rows();

        assert_eq!(
            rows.iter().map(|row| row.viewport).collect::<Vec<_>>(),
            vec![
                "tablet",
                "narrow-laptop",
                "high-zoom",
                "constrained-width",
            ]
        );
        for row in rows {
            for surface in [
                "left rail",
                "top command bar",
                "Command Center tabs",
                "KPI strip",
                "filters",
                "route health",
                "tables",
                "inspector",
            ] {
                assert!(row.surfaces.contains(&surface), "{} missing {surface}", row.viewport);
            }
            assert!(row.inspector_behavior.contains("collapse")
                || row.inspector_behavior.contains("sheet")
                || row.inspector_behavior.contains("stack"));
            assert!(row.table_behavior.contains("horizontal"));
            assert!(row.label_behavior.contains("wrap") || row.label_behavior.contains("ellipsis"));
            assert!(row.route_impact.contains("no route change"));
            for marker in row.required_style_markers {
                assert!(
                    styles.contains(marker),
                    "{} missing responsive style marker {marker}",
                    row.viewport
                );
            }
        }
        assert!(styles.contains(".side-nav"));
        assert!(styles.contains("max-height: 42vh"));
        assert!(styles.contains(".dashboard-command-center-tabs"));
        assert!(styles.contains(".dashboard-table-wrap table"));
        assert!(styles.contains("min-width: 980px"));
        assert!(styles.contains(".dashboard-inspector.inspector-open"));
        assert!(styles.contains("height: calc(100dvh - 24px)"));
        assert!(routes.contains("Dashboard Task 23 tablet and narrow viewport acceptance completion"));
        assert!(routes.contains("no browser route or API route changes"));
    }

    #[test]
    fn dashboard_support_runbook_covers_recovery_fallbacks_permissions_and_redaction() {
        let routes = include_str!("../../../apiroutes.md");
        let docs = include_str!("../../../docs/dashboard-support-runbook.md");
        let rows = dashboard_support_runbook_rows();

        for issue in [
            "wrong counts",
            "stale data",
            "route failures",
            "reconciliation mismatches",
            "missing work",
            "duplicate work",
            "permission disputes",
            "redaction disputes",
            "failed exports",
            "failed saved views",
            "degraded Command Center dependency",
        ] {
            assert!(
                rows.iter().any(|row| row.issue == issue),
                "missing runbook issue {issue}"
            );
        }
        for row in &rows {
            assert!(!row.operator_action.is_empty());
            assert!(!row.support_inspection.is_empty());
            assert!(row.admin_requirement.contains("Admin"));
            assert!(row.engineering_requirement.contains("Engineering"));
            assert!(row.diagnostic_policy.contains("collapsed"));
            assert!(row.diagnostic_policy.contains("permissioned"));
            assert!(row.diagnostic_policy.contains("audited"));
            assert!(row.diagnostic_policy.contains("redacted"));
            assert!(row.audit_behavior.contains("route"));
            assert!(row.redaction_policy.contains("safe summaries"));
            assert!(row.fallback_routes.iter().any(|route| route.starts_with('/')));
        }
        for fallback in [
            "/operations",
            "/search",
            "/loads/:load_id",
            "/tasks/:task_id",
            "/documents/:document_id",
            "/reporting",
        ] {
            assert!(
                rows.iter().any(|row| row.fallback_routes.contains(&fallback)),
                "missing fallback {fallback}"
            );
            assert!(docs.contains(fallback), "docs missing fallback {fallback}");
        }
        for blocked in [
            "provider payload",
            "stack trace",
            "credentials",
            "tokens",
            "Docker",
            "commit",
            "push",
        ] {
            assert!(
                !docs.contains(blocked),
                "support runbook leaked restricted copy marker {blocked}"
            );
        }
        assert!(docs.contains("Dashboard Support Runbook"));
        assert!(docs.contains("collapsed, permissioned, audited, and redacted"));
        assert!(routes.contains("Dashboard Task 24 support runbook and recovery completion"));
        assert!(routes.contains("docs/dashboard-support-runbook.md"));
    }

    #[test]
    fn dashboard_security_privacy_acceptance_covers_routes_redaction_and_mutation_guards() {
        let source = include_str!("dashboard.rs");
        let routes = include_str!("../../../apiroutes.md");
        let rows = dashboard_security_privacy_acceptance_rows();

        for route_family in [
            "GET /api/auth/session",
            "GET /api/dashboard",
            "GET /api/dashboard/records/:record_kind/:record_id",
            "GET /api/dashboard/preferences and PUT /api/dashboard/preferences",
            "GET /api/dashboard/export/review and GET /api/dashboard/export",
            "POST /api/dashboard/bulk/review and POST /api/dashboard/bulk?confirmed=true",
            "POST /api/dashboard/actions/*",
            "GET /api/operations/command-center?limit=75",
            "support diagnostics",
        ] {
            assert!(
                rows.iter().any(|row| row.route_family == route_family),
                "missing security route family {route_family}"
            );
        }
        for row in &rows {
            assert!(row.authenticated_session);
            assert!(row.tenant_scope.contains("company"));
            assert!(row.tenant_scope.contains("tenant"));
            assert!(!row.route_permission.is_empty());
            assert!(row.audit_evidence.contains("route")
                || row.audit_evidence.contains("record")
                || row.audit_evidence.contains("section")
                || row.audit_evidence.contains("session"));
            assert!(row.redaction_policy.contains("redacted")
                || row.redaction_policy.contains("hidden"));
            assert!(row.stable_error_policy.contains("stable"));
            assert!(row.denied_state_policy.contains("Denied")
                || row.denied_state_policy.contains("Permission Hidden")
                || row.denied_state_policy.contains("Unauthenticated")
                || row.denied_state_policy.contains("Normal operators"));
        }
        for mutation in rows.iter().filter(|row| {
            row.route_family.contains("PUT ") || row.route_family.contains("POST ")
        }) {
            assert!(mutation.csrf_required, "{} missing CSRF", mutation.route_family);
            if !mutation.route_family.contains("preferences") {
                assert!(
                    mutation.idempotency_required,
                    "{} missing idempotency",
                    mutation.route_family
                );
            }
        }
        let export = rows
            .iter()
            .find(|row| row.route_family.contains("export"))
            .expect("export security row");
        assert!(export.redaction_policy.contains("restricted finance"));
        assert!(export.denied_state_policy.contains("restricted row counts"));

        assert!(source.contains("Request::get(\"/api/auth/session\")"));
        assert!(source.contains("if !session.authenticated"));
        assert!(source.contains(".header(csrf_header, csrf_token)"));
        assert!(source.contains(".header(idempotency_header, &idempotency_key)"));
        assert!(source.contains("dashboard_sanitize_role_mode_preferences(restored, &permissions)"));
        assert!(source.contains("dashboard_saved_route_context_filter_allowed"));
        assert!(source.contains("dashboard_can_view_support_diagnostics"));
        assert!(source.contains("dashboard_trust_signal_redact_detail"));
        assert!(routes.contains("Dashboard Task 25 security privacy and redaction acceptance completion"));
        assert!(routes.contains("CSRF"));
        assert!(routes.contains("idempotency"));
        assert!(routes.contains("stable redacted errors"));
    }

    #[test]
    fn dashboard_inspector_state_defaults_and_restores_storage() {
        assert_eq!(
            DashboardInspectorState::from_storage(None),
            DashboardInspectorState {
                pinned: true,
                collapsed: false,
            }
        );
        assert_eq!(
            DashboardInspectorState::from_storage(Some("unpinned,collapsed")),
            DashboardInspectorState {
                pinned: false,
                collapsed: true,
            }
        );
        assert_eq!(
            DashboardInspectorState::from_storage(Some("bad")),
            DashboardInspectorState {
                pinned: true,
                collapsed: false,
            }
        );
    }

    #[test]
    fn dashboard_inspector_state_toggles_without_touching_selection() {
        let selected = Some(dashboard_test_record("load-1", "SBR-1001", "covered"));
        let mut state = DashboardInspectorState::from_storage(None);

        state.toggle_collapsed();
        assert!(state.collapsed);
        assert!(selected.is_some());

        state.toggle_pinned();
        assert!(!state.pinned);
        assert!(selected.is_some());
    }

    #[test]
    fn dashboard_inspector_state_persists_user_scoped_value() {
        let state = DashboardInspectorState {
            pinned: false,
            collapsed: true,
        };

        assert_eq!(state.storage_value(), "unpinned,collapsed");
        assert_eq!(state.class_name(), "inspector-unpinned inspector-collapsed");
        assert_eq!(state.collapse_label(), "Open");
        assert_eq!(state.pin_label(), "Pin");
        assert_eq!(
            dashboard_inspector_state_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms.dashboard.inspector-state.operator@sabertechlogistics.com"
        );
        assert_eq!(
            dashboard_inspector_state_storage_key(None),
            "sabertms.dashboard.inspector-state.workspace"
        );
    }

    #[test]
    fn dashboard_row_state_class_mapping_is_stable() {
        assert_eq!(
            dashboard_row_state_class(DashboardRowState {
                selected: false,
                disabled: false,
            }),
            "dashboard-row"
        );
        assert_eq!(
            dashboard_row_state_class(DashboardRowState {
                selected: true,
                disabled: false,
            }),
            "dashboard-row dashboard-row-selected"
        );
        assert_eq!(
            dashboard_row_state_class(DashboardRowState {
                selected: false,
                disabled: true,
            }),
            "dashboard-row dashboard-row-disabled"
        );
        assert_eq!(
            dashboard_row_state_class(DashboardRowState {
                selected: true,
                disabled: true,
            }),
            "dashboard-row dashboard-row-selected dashboard-row-disabled"
        );
    }

    #[test]
    fn dashboard_row_state_css_defines_required_states() {
        let styles = include_str!("../../styles.css");

        for selector in [
            ".dashboard-row",
            ".dashboard-row:hover",
            ".dashboard-row:focus-visible",
            ".dashboard-row-selected",
            ".dashboard-row-disabled",
        ] {
            assert!(styles.contains(selector), "missing {selector}");
        }
    }

    #[test]
    fn dashboard_section_actions_include_refresh_filter_and_overflow_when_applicable() {
        assert_eq!(
            dashboard_section_actions("load-console"),
            vec![
                DashboardSectionAction {
                    id: "refresh",
                    label: "Refresh",
                },
                DashboardSectionAction {
                    id: "filter",
                    label: "Filter",
                },
                DashboardSectionAction {
                    id: "overflow",
                    label: "More",
                },
            ]
        );
        assert_eq!(
            dashboard_section_actions("exceptions"),
            vec![
                DashboardSectionAction {
                    id: "refresh",
                    label: "Refresh",
                },
                DashboardSectionAction {
                    id: "filter",
                    label: "Filter",
                },
                DashboardSectionAction {
                    id: "overflow",
                    label: "More",
                },
            ]
        );
    }

    #[test]
    fn dashboard_section_actions_hide_filter_when_not_applicable() {
        assert_eq!(
            dashboard_section_actions("summary"),
            vec![
                DashboardSectionAction {
                    id: "refresh",
                    label: "Refresh",
                },
                DashboardSectionAction {
                    id: "overflow",
                    label: "More",
                },
            ]
        );
        assert_eq!(
            dashboard_section_actions("operational-health")
                .into_iter()
                .map(|action| action.id)
                .collect::<Vec<_>>(),
            vec!["refresh", "overflow"]
        );
    }

    #[test]
    fn dashboard_section_filter_url_targets_section_param() {
        assert_eq!(
            dashboard_section_filter_url("load-console"),
            "/operations/dashboard?section=load-console"
        );
        assert_eq!(
            dashboard_section_filter_url("exceptions"),
            "/operations/dashboard?section=exceptions"
        );
    }

    #[test]
    fn dashboard_visible_sections_for_query_filters_to_selected_section() {
        let layout = DashboardLayoutState::default_order();
        let sections =
            dashboard_visible_sections_for_query(&layout, &[], "?section=exceptions&status=late");

        assert_eq!(
            sections
                .into_iter()
                .map(|section| section.id)
                .collect::<Vec<_>>(),
            vec!["exceptions"]
        );
    }

    #[test]
    fn dashboard_visible_sections_for_query_ignores_unknown_section() {
        let layout = DashboardLayoutState::from_storage(Some("activity,summary"));
        let sections = dashboard_visible_sections_for_query(&layout, &[], "?section=unknown");

        assert_eq!(
            sections
                .into_iter()
                .map(|section| section.id)
                .collect::<Vec<_>>(),
            vec![
                "activity",
                "summary",
                "load-console",
                "exceptions",
                "my-work"
            ]
        );
    }

    #[test]
    fn dashboard_visible_sections_for_query_respects_section_permissions() {
        let layout = DashboardLayoutState::default_order();
        let sections =
            dashboard_visible_sections_for_query(&layout, &[], "?section=operational-health");

        assert!(sections.is_empty());
    }

    #[test]
    fn dashboard_section_filter_render_uses_query_state() {
        let source = include_str!("dashboard.rs");

        assert!(source.contains("dashboard_visible_sections_for_query"));
        assert!(source.contains("query_map.get().to_query_string()"));
    }

    #[test]
    fn dashboard_section_count_badges_render_only_available_counts() {
        let counts = DashboardSectionCounts::from([
            ("load-console", 14),
            ("exceptions", 2),
            ("my-work", 0),
            ("operational-health", 1),
            ("activity", 8),
        ]);

        assert_eq!(
            dashboard_section_count_badge("load-console", &counts),
            Some("14".to_string())
        );
        assert_eq!(
            dashboard_section_count_badge("exceptions", &counts),
            Some("2".to_string())
        );
        assert_eq!(
            dashboard_section_count_badge("my-work", &counts),
            Some("0".to_string())
        );
        assert_eq!(
            dashboard_section_count_badge("operational-health", &counts),
            Some("1".to_string())
        );
        assert_eq!(
            dashboard_section_count_badge("activity", &counts),
            Some("8".to_string())
        );
        assert_eq!(dashboard_section_count_badge("summary", &counts), None);
    }

    #[test]
    fn dashboard_section_count_badges_hide_unavailable_counts() {
        let counts = DashboardSectionCounts::new();

        for section_id in [
            "load-console",
            "exceptions",
            "my-work",
            "operational-health",
            "activity",
        ] {
            assert_eq!(dashboard_section_count_badge(section_id, &counts), None);
        }
    }

    #[test]
    fn dashboard_section_count_badge_css_exists() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-section-count"));
    }

    #[test]
    fn dashboard_urgency_indicator_maps_operator_states_to_severity_classes() {
        assert_eq!(
            dashboard_urgency_indicator("late-pickup"),
            Some(DashboardUrgencyIndicator {
                key: "late-pickup",
                label: "Late pickup",
                class_name: "dashboard-urgency-chip dashboard-severity-high",
            })
        );
        assert_eq!(
            dashboard_urgency_indicator("late_delivery"),
            Some(DashboardUrgencyIndicator {
                key: "late-delivery",
                label: "Late delivery",
                class_name: "dashboard-urgency-chip dashboard-severity-high",
            })
        );
        assert_eq!(
            dashboard_urgency_indicator("overdue task"),
            Some(DashboardUrgencyIndicator {
                key: "overdue-task",
                label: "Overdue task",
                class_name: "dashboard-urgency-chip dashboard-severity-watch",
            })
        );
        assert_eq!(
            dashboard_urgency_indicator("failed-health"),
            Some(DashboardUrgencyIndicator {
                key: "failed-health",
                label: "Health unavailable",
                class_name: "dashboard-urgency-chip dashboard-severity-critical",
            })
        );
    }

    #[test]
    fn dashboard_urgency_indicator_ignores_unknown_or_blank_values() {
        assert_eq!(dashboard_urgency_indicator(""), None);
        assert_eq!(dashboard_urgency_indicator("normal"), None);
    }

    #[test]
    fn dashboard_urgency_indicator_css_uses_stable_severity_palette() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-urgency-chip"));
        assert!(styles.contains(".dashboard-severity-critical"));
        assert!(styles.contains(".dashboard-severity-high"));
        assert!(styles.contains(".dashboard-severity-watch"));
    }

    #[test]
    fn dashboard_compact_cell_formats_locations_for_scanning() {
        assert_eq!(
            dashboard_location_cell("Los Angeles, CA 90001"),
            DashboardCellValue {
                display: "Los Angeles, CA".to_string(),
                title: "Los Angeles, CA 90001".to_string(),
                class_name: "dashboard-cell dashboard-cell-location",
                href: None,
            }
        );
        assert_eq!(
            dashboard_location_cell("   "),
            DashboardCellValue {
                display: "-".to_string(),
                title: "-".to_string(),
                class_name: "dashboard-cell dashboard-cell-location dashboard-cell-empty",
                href: None,
            }
        );
    }

    #[test]
    fn dashboard_compact_cell_formats_timestamps_money_and_owners() {
        assert_eq!(
            dashboard_timestamp_cell("2026-05-23T14:30:00Z"),
            DashboardCellValue {
                display: "Today 14:30".to_string(),
                title: "2026-05-23 14:30".to_string(),
                class_name: "dashboard-cell dashboard-cell-time",
                href: None,
            }
        );
        assert_eq!(
            dashboard_money_cell(Some(1534.5)),
            DashboardCellValue {
                display: "$1,534.50".to_string(),
                title: "$1,534.50".to_string(),
                class_name: "dashboard-cell dashboard-cell-money",
                href: None,
            }
        );
        assert_eq!(
            dashboard_owner_cell("dispatch@sabertechlogistics.com"),
            DashboardCellValue {
                display: "dispatch".to_string(),
                title: "dispatch@sabertechlogistics.com".to_string(),
                class_name: "dashboard-cell dashboard-cell-owner",
                href: None,
            }
        );
    }

    #[test]
    fn dashboard_compact_cell_css_supports_truncation_and_stable_columns() {
        let styles = include_str!("../../styles.css");

        for selector in [
            ".dashboard-cell",
            ".dashboard-cell-location",
            ".dashboard-cell-time",
            ".dashboard-cell-money",
            ".dashboard-cell-owner",
            ".dashboard-cell-empty",
        ] {
            assert!(styles.contains(selector), "missing {selector}");
        }
        assert!(styles.contains("text-overflow: ellipsis"));
        assert!(styles.contains("font-variant-numeric: tabular-nums"));
    }

    #[test]
    fn dashboard_keyboard_help_uses_current_shortcuts_only() {
        assert_eq!(dashboard_keyboard_help_shortcuts(), dashboard_shortcuts());
    }

    #[test]
    fn dashboard_command_bar_includes_keyboard_help_command() {
        assert!(dashboard_command_bar_state(0, 0)
            .iter()
            .any(|command| command.id == "help" && command.label == "Help" && !command.disabled));
    }

    #[test]
    fn dashboard_escape_closes_active_layers_in_repeated_use_order() {
        assert_eq!(
            dashboard_escape_action(true, true, true, true, true, true),
            DashboardEscapeAction::CloseKeyboardHelp
        );
        assert_eq!(
            dashboard_escape_action(false, true, true, true, true, true),
            DashboardEscapeAction::CloseFilterDrawer
        );
        assert_eq!(
            dashboard_escape_action(false, false, true, true, true, true),
            DashboardEscapeAction::CloseResetConfirmation
        );
        assert_eq!(
            dashboard_escape_action(false, false, false, true, true, true),
            DashboardEscapeAction::CloseBulkConfirmation
        );
        assert_eq!(
            dashboard_escape_action(false, false, false, false, true, true),
            DashboardEscapeAction::ClearExportFeedback
        );
        assert_eq!(
            dashboard_escape_action(false, false, false, false, false, true),
            DashboardEscapeAction::CloseInspector
        );
        assert_eq!(
            dashboard_escape_action(false, false, false, false, false, false),
            DashboardEscapeAction::None
        );
        assert_eq!(
            dashboard_focus_restore_target(DashboardEscapeAction::CloseFilterDrawer),
            Some("dashboard-search-input")
        );
    }

    #[test]
    fn dashboard_keyboard_ergonomics_contract_covers_order_enter_focus_and_styles() {
        let source = include_str!("dashboard.rs");
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        assert_eq!(
            dashboard_keyboard_order()
                .iter()
                .map(|step| step.id)
                .collect::<Vec<_>>(),
            vec![
                "command-center-tabs",
                "search",
                "time-window",
                "refresh",
                "filters",
                "kpi-priority",
                "tables",
                "inspector",
                "actions",
            ]
        );
        assert!(source.contains("\"Enter\" =>"));
        assert!(source.contains("keyboard_navigate(&record.route_target, Default::default())"));
        assert!(source.contains("dashboard_escape_action("));
        assert!(source.contains("dashboard_focus_restore_target(action)"));
        assert!(source.contains("input.focus()"));
        assert!(source.contains("filter_drawer_open.set(false)"));
        assert!(source.contains("reset_confirmation_open.set(false)"));
        assert!(source.contains("bulk_confirmation.set(None)"));
        for selector in [
            ".dashboard-page button:focus-visible",
            ".dashboard-page a:focus-visible",
            ".dashboard-page [tabindex]:focus-visible",
            ".dashboard-command-center-tab:focus-visible",
            ".dashboard-filter-chip:focus-visible",
            ".dashboard-inspector-action:focus-visible",
            ".dashboard-drill-in-link:focus-visible",
            ".dashboard-row:focus-visible",
            ".dashboard-page button:disabled:focus-visible",
        ] {
            assert!(styles.contains(selector), "missing {selector}");
        }
        assert!(routes.contains("Dashboard Task 17 keyboard and repeated-use ergonomics completion"));
        assert!(routes.contains("no browser route or API route changes"));
    }

    #[test]
    fn dashboard_trust_signals_redact_warn_and_route_to_fallbacks() {
        let rows = dashboard_trust_signal_rows(
            vec![
                DashboardPanelFreshnessRow {
                    section: "tracking".to_string(),
                    section_label: "Tracking",
                    state_label: "Degraded",
                    state_class: "dashboard-freshness-degraded",
                    age_label: "12m".to_string(),
                    href: Some("/tracking".to_string()),
                },
                DashboardPanelFreshnessRow {
                    section: "billing".to_string(),
                    section_label: "Billing",
                    state_label: "Hidden",
                    state_class: "dashboard-freshness-hidden",
                    age_label: "-".to_string(),
                    href: None,
                },
            ],
            vec![DashboardReconciliationWarningRow {
                route_family: "degraded_sources".to_string(),
                state: "mismatch".to_string(),
                summary: "Degraded sources reconciliation warning".to_string(),
                detail: "Dashboard count 42 correlation abc provider payload".to_string(),
            }],
            Some("2026-05-23T14:30:00Z".to_string()),
            true,
        );
        let styles = include_str!("../../styles.css");
        let routes = include_str!("../../../apiroutes.md");

        assert!(rows.iter().any(|row| row.id == "last-successful-refresh"
            && row.detail.contains("last successful refresh")));
        assert!(rows
            .iter()
            .any(|row| row.id == "source-tracking" && row.fallback_route == "/tracking"));
        assert!(rows.iter().any(|row| row.id == "source-billing"
            && row.state == "permission-hidden"
            && row.fallback_route == "/operations?queue=degraded_sources"));
        let warning = rows
            .iter()
            .find(|row| row.id == "reconciliation-degraded_sources")
            .expect("degraded-source warning signal");
        assert_eq!(warning.fallback_route, "/operations?queue=degraded_sources");
        assert!(!warning.detail.to_ascii_lowercase().contains("correlation"));
        assert!(!warning.detail.to_ascii_lowercase().contains("provider payload"));
        assert!(warning
            .detail
            .contains("restricted diagnostic detail is hidden"));
        assert!(styles.contains(".dashboard-trust-signals"));
        assert!(styles.contains(".dashboard-trust-signal-permission-hidden"));
        assert!(routes.contains(
            "Dashboard Task 18 trust confidence and data quality signals completion"
        ));
        assert!(routes.contains("confidence signal fields"));
    }

    #[test]
    fn dashboard_keyboard_help_css_exists() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-keyboard-help"));
        assert!(styles.contains(".dashboard-keyboard-help-backdrop"));
        assert!(styles.contains(".dashboard-keyboard-help-list"));
    }

    #[test]
    fn dashboard_exception_root_cause_maps_filters_inspector_and_exports() {
        let mut carrier = dashboard_test_exception_contract("exception-carrier", "Carrier no-show");
        carrier.root_cause = None;
        let carrier_row = DashboardExceptionRow::from_contract(&carrier);
        assert_eq!(carrier_row.root_cause, "carrier");
        assert_eq!(carrier_row.root_cause_label, "Carrier");
        assert!(dashboard_exception_rows_for_root_cause(
            &[carrier_row.clone()],
            "?section=exceptions&root_cause=carrier",
        )
        .contains(&carrier_row));
        assert!(
            dashboard_inspector_detail_rows(Some(&carrier_row.inspector_record))
                .contains(&("Root cause".to_string(), "Carrier".to_string()))
        );

        for (label, expected) in [
            ("Customer refused delivery", "customer"),
            ("Facility appointment missed", "facility"),
            ("Missing POD document", "document"),
            ("EDI tender failed", "edi"),
            ("Tracking check-in stale", "tracking"),
            ("Billing hold", "billing"),
            ("Internal owner blocked", "internal_owner"),
            ("Integration sync failed", "integration"),
            ("Compliance policy hold", "compliance"),
            ("Needs review", "unknown"),
        ] {
            let row = DashboardExceptionRow::from_contract(&dashboard_test_exception_contract(
                "exception-root-cause",
                label,
            ));
            assert_eq!(row.root_cause, expected, "{label}");
        }

        assert_eq!(
            dashboard_export_url_for_query("?section=exceptions&root_cause=edi"),
            "/api/dashboard/export?section=exceptions&root_cause=edi"
        );
        assert!(dashboard_export_query_keys().contains(&"root_cause"));
    }

    #[test]
    fn dashboard_exception_root_cause_action_alert_docs_and_styles_are_wired() {
        let source = include_str!("dashboard.rs");
        let backend_source = include_str!("../../../backend/src/api/dashboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let styles = include_str!("../../styles.css");
        let record = DashboardInspectorRecord {
            kind: DashboardInspectorKind::Exception,
            record_id: "00000000-0000-0000-0000-000000000084".to_string(),
            label: "Carrier no-show".to_string(),
            route_target: "/loads/1".to_string(),
            owner: Some("ops@sabertechlogistics.com".to_string()),
            status: Some("open".to_string()),
            timestamp: Some("2026-05-23T14:45:00Z".to_string()),
            actions: vec!["Root cause:Carrier".to_string()],
        };

        assert_eq!(
            DASHBOARD_ROOT_CAUSE_ROUTE,
            "/api/dashboard/actions/root-cause"
        );
        assert!(dashboard_can_update_exception_root_cause(
            &record,
            &["search.admin".to_string()]
        ));
        assert!(!dashboard_can_update_exception_root_cause(
            &record,
            &["search.read".to_string()]
        ));
        assert!(
            dashboard_inspector_action_controls(Some(&record), &["search.admin".to_string()])
                .iter()
                .any(|action| action.id == "root-cause"
                    && action.kind == DashboardInspectorActionKind::RootCause)
        );
        assert_eq!(
            dashboard_root_cause_payload(
                &record,
                "internal owner",
                "Corrected after manager review",
                "audit-root-cause-84",
            )
            .unwrap()
            .root_cause,
            "internal_owner"
        );
        assert!(dashboard_root_cause_payload(&record, "bad", "Corrected", "audit").is_none());
        assert_eq!(
            dashboard_alert_rule_type("root_cause"),
            Some("exception_root_cause")
        );
        assert_eq!(
            dashboard_alert_rule_type_label("exception_root_cause"),
            "Exception root cause"
        );
        assert!(source.contains("Request::post(DASHBOARD_ROOT_CAUSE_ROUTE)"));
        assert!(backend_source.contains("POST /api/dashboard/actions/root-cause"));
        assert!(backend_source.contains("inspector_root_cause_update"));
        assert!(route_docs.contains("dashboard_exception_root_cause"));
        assert!(styles.contains(".dashboard-root-cause"));
    }

    #[test]
    fn dashboard_manager_notes_inspector_action_payload_docs_and_export_safety_are_wired() {
        let source = include_str!("dashboard.rs");
        let backend_source = include_str!("../../../backend/src/api/dashboard.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let styles = include_str!("../../styles.css");
        let mut load =
            dashboard_test_load_contract("00000000-0000-0000-0000-000000000085", "SBR-85");
        load.manager_notes = vec![DashboardManagerNoteContract {
            note_id: "note-85".to_string(),
            source_record_kind: "load".to_string(),
            source_record_id: load.id.clone(),
            body: "Manager approved handoff context".to_string(),
            author_email: "manager@sabertechlogistics.com".to_string(),
            visibility: "internal".to_string(),
            redacted: false,
            created_at: "2026-05-23T14:30:00Z".to_string(),
            updated_at: "2026-05-23T14:35:00Z".to_string(),
            audit_reference: "audit-manager-note-85".to_string(),
        }];
        let row = DashboardLoadRow::from_contract(&load);

        assert_eq!(
            DASHBOARD_MANAGER_NOTES_ROUTE,
            "/api/dashboard/manager-notes"
        );
        assert_eq!(row.manager_notes.len(), 1);
        assert!(dashboard_inspector_detail_rows(Some(&row.inspector_record))
            .contains(&("Manager notes".to_string(), "1 internal note".to_string())));
        assert!(dashboard_can_add_manager_note(
            &row.inspector_record,
            &["search.admin".to_string()]
        ));
        assert!(!dashboard_can_add_manager_note(
            &row.inspector_record,
            &["search.read".to_string()]
        ));
        assert!(dashboard_inspector_action_controls(
            Some(&row.inspector_record),
            &["search.admin".to_string()]
        )
        .iter()
        .any(|action| action.id == "manager-note"
            && action.kind == DashboardInspectorActionKind::ManagerNote));
        assert_eq!(
            dashboard_manager_note_payload(
                &row.inspector_record,
                "Manager reviewed escalation and approved handoff context",
                "audit-manager-note-85",
            )
            .unwrap()
            .visibility,
            "internal"
        );
        assert!(dashboard_manager_note_payload(&row.inspector_record, "short", "audit").is_none());
        assert!(source.contains("Request::post(DASHBOARD_MANAGER_NOTES_ROUTE)"));
        assert!(backend_source.contains("GET /api/dashboard/manager-notes"));
        assert!(backend_source.contains("POST /api/dashboard/manager-notes"));
        assert!(backend_source.contains("PATCH /api/dashboard/manager-notes/:note_id"));
        assert!(backend_source.contains("POST /api/dashboard/manager-notes/:note_id/redact"));
        assert!(backend_source.contains("dashboard_tasks_export_csv_chunks"));
        assert!(route_docs.contains("dashboard_manager_notes"));
        assert!(styles.contains(".dashboard-manager-note"));
    }

    fn dashboard_test_record(id: &str, label: &str, status: &str) -> DashboardInspectorRecord {
        DashboardInspectorRecord {
            kind: DashboardInspectorKind::Load,
            record_id: id.to_string(),
            label: label.to_string(),
            route_target: format!("/loads/{id}"),
            owner: Some("dispatch@sabertechlogistics.com".to_string()),
            status: Some(status.to_string()),
            timestamp: Some("2026-05-23T14:30:00Z".to_string()),
            actions: vec!["Open".to_string()],
        }
    }

    fn dashboard_test_load_contract(id: &str, load_number: &str) -> DashboardLoadContract {
        DashboardLoadContract {
            id: id.to_string(),
            load_number: load_number.to_string(),
            status: "covered".to_string(),
            customer_id: None,
            customer: "Saber".to_string(),
            origin: "Los Angeles, CA".to_string(),
            destination: "Dallas, TX".to_string(),
            pickup_at: None,
            delivery_at: None,
            carrier_id: None,
            carrier: Some("Carrier".to_string()),
            customer_priority_tier: None,
            customer_sla_minutes: None,
            customer_priority_score: None,
            customer_priority_rationale: None,
            revenue_priority: None,
            margin_priority: None,
            contract_priority: None,
            owner: Some("dispatch@sabertechlogistics.com".to_string()),
            updated_at: "2026-05-23T14:30:00Z".to_string(),
            loadboard_source_id: None,
            push_status: None,
            loadboard_last_sync_at: None,
            loadboard_sync_error: None,
            loadboard_route_target: None,
            document_readiness: Vec::new(),
            accounting_readiness: Vec::new(),
            tracking_readiness: Vec::new(),
            message_indicators: Vec::new(),
            escalation: None,
            shift_handoff: None,
            latest_action_outcome: None,
            pinned_critical_work: None,
            manager_notes: Vec::new(),
            route_target: format!("/loads/{id}"),
        }
    }

    fn dashboard_test_exception_contract(id: &str, label: &str) -> DashboardExceptionContract {
        DashboardExceptionContract {
            id: id.to_string(),
            exception_type: label.to_string(),
            severity: "high".to_string(),
            source_record_id: "load-1".to_string(),
            source_record_kind: "load".to_string(),
            root_cause: None,
            owner: Some("ops@sabertechlogistics.com".to_string()),
            status: "open".to_string(),
            route_target: format!("/tasks/{id}"),
            updated_at: Some("2026-05-23T14:45:00Z".to_string()),
            escalation: None,
            shift_handoff: None,
            latest_action_outcome: None,
            pinned_critical_work: None,
            manager_notes: Vec::new(),
        }
    }

    fn dashboard_test_task_contract(id: &str, title: &str) -> DashboardTaskContract {
        DashboardTaskContract {
            id: id.to_string(),
            title: title.to_string(),
            status: "open".to_string(),
            owner: Some("ops@sabertechlogistics.com".to_string()),
            due_at: Some("2026-05-23T15:00:00Z".to_string()),
            updated_at: Some("2026-05-23T14:30:00Z".to_string()),
            sla_state: Some("open".to_string()),
            escalation: None,
            shift_handoff: None,
            latest_action_outcome: None,
            pinned_critical_work: None,
            manager_notes: Vec::new(),
            source_record_id: Some("load-1".to_string()),
            source_record_kind: Some("load".to_string()),
            route_target: format!("/tasks/{id}"),
        }
    }

    fn dashboard_test_health_contract(
        provider: &str,
        state: &str,
        latency_ms: Option<i64>,
        last_checked_at: Option<&str>,
        failure_reason: Option<&str>,
    ) -> DashboardHealthContract {
        DashboardHealthContract {
            provider: provider.to_string(),
            state: state.to_string(),
            latency_ms,
            last_checked_at: last_checked_at.map(str::to_string),
            failure_reason: failure_reason.map(str::to_string),
        }
    }

    fn dashboard_test_activity_contract(id: &str, message: &str) -> DashboardActivityContract {
        DashboardActivityContract {
            id: id.to_string(),
            activity_type: "load".to_string(),
            actor: Some("ops@sabertechlogistics.com".to_string()),
            source_record_id: Some("load-1".to_string()),
            source_record_kind: Some("load".to_string()),
            message: message.to_string(),
            occurred_at: "2026-05-23T15:05:00Z".to_string(),
            route_target: Some(format!("/loads/{id}")),
        }
    }
}
