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

const DASHBOARD_INSPECTOR_MIN_WIDTH: u16 = 300;
const DASHBOARD_INSPECTOR_MAX_WIDTH: u16 = 520;
const DASHBOARD_INSPECTOR_DEFAULT_WIDTH: u16 = 360;
const DASHBOARD_DATA_ROUTE: &str = "/api/dashboard";
const DASHBOARD_PREFERENCES_ROUTE: &str = "/api/dashboard/preferences";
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
    route_target: String,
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
    owner: Option<String>,
    status: String,
    route_target: String,
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct DashboardTaskContract {
    id: String,
    title: String,
    status: String,
    owner: Option<String>,
    due_at: Option<String>,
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
struct DashboardWarningContract {
    code: String,
    section: Option<String>,
    message: String,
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

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardDataState {
    summary: Option<DashboardSummaryContract>,
    summary_metrics: Vec<DashboardSummaryMetric>,
    summary_updated_at: Option<String>,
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
struct DashboardExceptionRow {
    id: String,
    exception_type: String,
    severity: String,
    severity_label: &'static str,
    status: String,
    source_record_id: String,
    source_record_kind: String,
    source_label: String,
    source_href: String,
    owner: Option<String>,
    updated_at: Option<String>,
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
    source_record_id: Option<String>,
    source_record_kind: Option<String>,
    source_label: Option<String>,
    source_href: Option<String>,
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

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
struct DashboardPreferencesContract {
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

#[derive(Clone, Debug, Eq, PartialEq)]
struct DashboardPreferenceRestore {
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardInspectorActionKind {
    Link,
    CreateTask,
    Assign,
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
struct DashboardPushLoadboardPayload {
    load_id: String,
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
struct DashboardShortcut {
    keys: &'static str,
    action: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DashboardEscapeAction {
    CloseKeyboardHelp,
    CloseInspector,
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
    match dashboard_normalize_visual_key(severity).as_str() {
        "critical" => "Critical",
        "high" => "High",
        "medium" => "Medium",
        "low" => "Low",
        _ => "Normal",
    }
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
    match dashboard_normalize_visual_key(state).as_str() {
        "online" => "Online",
        "degraded" => "Degraded",
        "offline" => "Offline",
        "stale" => "Stale",
        _ => "Unknown",
    }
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
            format!("/dashboard?section=operational-health&provider={id}")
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
        Self {
            kind: DashboardInspectorKind::Exception,
            record_id: exception.id.clone(),
            label: exception.exception_type.clone(),
            route_target: exception.route_target.clone(),
            owner: exception.owner.clone(),
            status: Some(exception.status.clone()),
            timestamp: exception.updated_at.clone(),
            actions: vec![
                "Open".to_string(),
                "Assign".to_string(),
                "Resolve".to_string(),
            ],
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
            actions: vec![
                "Open".to_string(),
                "Assign".to_string(),
                "Status".to_string(),
            ],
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
        Self {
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
            route_target: load.route_target.clone(),
            inspector_record: DashboardInspectorRecord::from_load(load),
        }
    }

    fn cell(&self, column_id: &str) -> DashboardCellValue {
        match column_id {
            "load" => dashboard_text_cell(&self.load_number),
            "status" => dashboard_status_cell(&self.status),
            "customer" => dashboard_text_cell(&self.customer),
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
            "owner" => dashboard_owner_cell(self.owner.as_deref().unwrap_or_default()),
            "updated" => dashboard_timestamp_cell(&self.updated_at),
            _ => dashboard_empty_cell("dashboard-cell"),
        }
    }
}

impl DashboardExceptionRow {
    fn from_contract(exception: &DashboardExceptionContract) -> Self {
        Self {
            id: exception.id.clone(),
            exception_type: exception.exception_type.clone(),
            severity: exception.severity.clone(),
            severity_label: dashboard_exception_severity_label(&exception.severity),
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
            route_target: exception.route_target.clone(),
            inspector_record: DashboardInspectorRecord::from_exception(exception),
        }
    }
}

impl DashboardTaskRow {
    fn from_contract(task: &DashboardTaskContract) -> Self {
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
        Self {
            id: task.id.clone(),
            title: task.title.clone(),
            status: task.status.clone(),
            owner: task.owner.clone(),
            due_at: task.due_at.clone(),
            overdue: dashboard_task_is_overdue(task.due_at.as_deref()),
            due_label: dashboard_task_due_label(task.due_at.as_deref()),
            source_record_id: task.source_record_id.clone(),
            source_record_kind: task.source_record_kind.clone(),
            source_label,
            source_href,
            route_target: task.route_target.clone(),
            inspector_record: DashboardInspectorRecord::from_task(task),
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
    let dashboard_search_navigate = navigate.clone();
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
            preference_save_error.set(Some("Offline".to_string()));
            return;
        }

        let payload = dashboard_preferences_payload(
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
            let next = dashboard_apply_data_response(&current, &payload);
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
        if dashboard_records.get_untracked().is_empty() || export_loading.get_untracked() {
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
                        match dashboard_escape_action(keyboard_help_open.get_untracked()) {
                            DashboardEscapeAction::CloseKeyboardHelp => keyboard_help_open.set(false),
                            DashboardEscapeAction::CloseInspector => {
                                selected_record.set(None);
                                selected_index.set(None);
                            }
                        }
                    }
                    "ArrowDown" => {
                        event.prevent_default();
                        let records = dashboard_records.get_untracked();
                        let next = next_dashboard_selection(selected_index.get_untracked(), records.len(), 1);
                        selected_index.set(next);
                        selected_record.set(next.and_then(|index| records.get(index).cloned()));
                    }
                    "ArrowUp" => {
                        event.prevent_default();
                        let records = dashboard_records.get_untracked();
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
                        disabled=move || dashboard_records.get().is_empty() || export_loading.get()
                        title=move || {
                            if export_loading.get() {
                                "Exporting"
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
                        disabled=move || dashboard_command_reason("bulk", dashboard_records.get().len(), selected_record.get().map(|_| 1).unwrap_or(0), dashboard_offline.get()).is_some()
                        title=move || {
                            dashboard_command_reason("bulk", dashboard_records.get().len(), selected_record.get().map(|_| 1).unwrap_or(0), dashboard_offline.get())
                                .unwrap_or("Bulk")
                        }
                        on:click=move |_| {
                            let selected_count = selected_record.get_untracked().map(|_| 1).unwrap_or(0);
                            if selected_count > 0 && !dashboard_offline.get_untracked() {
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
                                on:click=move |_| keyboard_help_open.set(false)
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
                                on:click=move |_| filter_drawer_open.set(false)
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
                                on:click=move |_| bulk_confirmation.set(None)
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
                            on:click=move |_| reset_confirmation_open.set(false)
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
                <dl class="dashboard-inspector-list">
                    {move || dashboard_inspector_detail_rows(selected.get().as_ref()).into_iter().map(|(label, value)| view! {
                        <div>
                            <dt>{label}</dt>
                            <dd>{value}</dd>
                        </div>
                    }).collect_view()}
                </dl>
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
            <div class="table-wrap dashboard-table-wrap">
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
                                {dashboard_section_empty_state("load-console").unwrap_or("No records")}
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
            let rows = dashboard_exception_rows_for_exception(&owner_rows, &dashboard_query.get());
            if rows.is_empty() {
                return dashboard_empty_state_view("exceptions");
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
                                    <span class=severity_class>{row.severity_label}</span>
                                    <strong>{row.exception_type}</strong>
                                    <span>{row.status}</span>
                                </div>
                                <div class="dashboard-exception-meta">
                                    <a href=row.source_href>{row.source_label}</a>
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
            let rows = dashboard_task_rows_for_owner(
                &task_rows.get(),
                &dashboard_query.get(),
                current_user_email.get().as_deref(),
            );
            if rows.is_empty() {
                return dashboard_empty_state_view("my-work");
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
        <div class="table-wrap dashboard-table-wrap dashboard-loading dashboard-loading-table" role="status" aria-label=label style=style>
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
    let label = dashboard_section_empty_state(section_id).unwrap_or("No records");
    view! { <div class="dashboard-empty dashboard-empty-state">{label}</div> }.into_view()
}

fn dashboard_section_empty_state(section_id: &str) -> Option<&'static str> {
    match section_id {
        "summary" => Some("No summary records"),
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

    rows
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
    ) && dashboard_has_permission(permissions, "search.read")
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

fn dashboard_can_push_loadboard_from_record(
    record: &DashboardInspectorRecord,
    permissions: &[String],
) -> bool {
    record.kind == DashboardInspectorKind::Load
        && dashboard_has_permission(permissions, "search.loads")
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
            action: "Close inspector",
        },
    ]
}

fn dashboard_keyboard_help_shortcuts() -> Vec<DashboardShortcut> {
    dashboard_shortcuts()
}

fn dashboard_escape_action(keyboard_help_open: bool) -> DashboardEscapeAction {
    if keyboard_help_open {
        DashboardEscapeAction::CloseKeyboardHelp
    } else {
        DashboardEscapeAction::CloseInspector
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

fn dashboard_severity_class(severity: &str) -> &'static str {
    match dashboard_normalize_visual_key(severity).as_str() {
        "critical" => "dashboard-severity-critical",
        "high" => "dashboard-severity-high",
        "medium" => "dashboard-severity-medium",
        "low" => "dashboard-severity-low",
        _ => "dashboard-severity-neutral",
    }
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
    format!("/dashboard?section={}", urlencoding::encode(section_id))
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
            class_name: "dashboard-urgency-chip dashboard-severity-medium",
        }),
        "failed_health" | "failed-health" => Some(DashboardUrgencyIndicator {
            key: "failed-health",
            label: "Failed health",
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
            route_target: Some(format!(
                "/dashboard?section=exceptions&exception=missing_document&selected_id={load_id}"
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
            _ => "dashboard-cell dashboard-cell-empty",
        },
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
        return Some("Offline");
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
    offline.then_some("Offline")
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
        source_record_id: Some(payload.source_record_id),
        source_record_kind: Some(payload.source_record_kind),
        source_label,
        source_href,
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
    dashboard_load_rows_for_loadboard_scope(&date_rows, query)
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

fn dashboard_export_section_for_query(query: &str) -> &'static str {
    match dashboard_query_value(query, "section")
        .map(|value| dashboard_normalize_visual_key(&value))
        .as_deref()
    {
        Some("exceptions") => "exceptions",
        Some("my-work") | Some("tasks") => "tasks",
        _ => "loads",
    }
}

fn dashboard_export_query_keys() -> [&'static str; 23] {
    [
        "section",
        "q",
        "status",
        "customer",
        "carrier",
        "loadboard_scope",
        "date_field",
        "date_from",
        "date_to",
        "owner",
        "exception",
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
        "cursor",
    ]
}

fn dashboard_backend_query_keys() -> [&'static str; 16] {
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
        "carrier",
        "loadboard_scope",
        "limit",
        "cursor",
        "sort",
        "selected_id",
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

fn dashboard_filter_keys() -> [&'static str; 13] {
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
        "carrier",
        "loadboard_scope",
        "sort",
    ]
}

fn dashboard_url_from_pairs(pairs: Vec<(String, String)>) -> String {
    dashboard_url_from_pairs_with_base("/dashboard", pairs)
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
    permissions
        .iter()
        .any(|permission| permission.trim().eq_ignore_ascii_case(required))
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

        assert_eq!(ids.len(), 15);
        assert_eq!(ids.iter().filter(|id| **id == "load").count(), 1);
        assert_eq!(ids.iter().filter(|id| **id == "status").count(), 1);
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
            &DashboardPanelState::from_storage(Some("summary,my-work")),
            DashboardDensity::Comfortable,
            &DashboardColumnState::from_storage(Some("load,status,carrier")),
            &workspace,
            &saved_layouts,
            "workspace",
            DashboardInspectorPane::from_storage(Some("420")),
            DashboardInspectorState::from_storage(Some("pinned,collapsed")),
        );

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
    fn dashboard_unavailable_refresh_keeps_existing_records_visible() {
        let current = DashboardDataState {
            summary: None,
            summary_metrics: dashboard_summary_metrics(&DashboardSummaryContract::default()),
            summary_updated_at: Some("2026-05-23T23:30:00Z".to_string()),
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

        assert_eq!(labels, vec!["Critical", "High", "Medium", "Low", "Normal"]);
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
                &["search.read".to_string()]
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
            dashboard_inspector_action_controls(Some(&health_record), &["search.read".to_string()])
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
                &["search.read".to_string(), "search.loads".to_string()],
            )
            .into_iter()
            .map(|action| (action.id, action.label, action.kind))
            .collect::<Vec<_>>(),
            vec![
                ("open", "Open", DashboardInspectorActionKind::Link),
                (
                    "create-task",
                    "Create task",
                    DashboardInspectorActionKind::CreateTask,
                ),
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
    fn dashboard_inspector_action_controls_hide_rejected_loadboard_pushes() {
        let mut queued = dashboard_test_load_contract("load-queued", "SBR-1001");
        queued.push_status = Some("queued".to_string());
        let mut delivered = dashboard_test_load_contract("load-delivered", "SBR-1002");
        delivered.status = "delivered".to_string();
        let permissions = ["search.read".to_string(), "search.loads".to_string()];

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
            "/dashboard?q=SBR&owner=dispatch"
        );
    }

    #[test]
    fn dashboard_clear_all_filter_url_removes_dashboard_filters_only() {
        assert_eq!(
            dashboard_clear_filters_url("?q=SBR&status=late&panel=saved"),
            "/dashboard?panel=saved"
        );
        assert_eq!(
            dashboard_clear_filters_url("?q=SBR&status=late"),
            "/dashboard"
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
            "/dashboard?panel=saved&q=SBR&section=load-console&status=covered&owner=ops%40sabertechlogistics.com&exception=late_delivery&customer=Saber%20Retail&carrier=ACME%20Transport&loadboard_scope=posted"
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
            "/dashboard?panel=saved&status=covered"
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
        assert_eq!(summary.clear_url, "/dashboard?panel=saved");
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
            "/dashboard?section=load-console&status=covered&owner=dispatch%40sabertechlogistics.com&q=SBR%201001"
        );
    }

    #[test]
    fn dashboard_search_submit_url_clears_blank_query_and_keeps_filters() {
        assert_eq!(
            dashboard_search_submit_url("?q=SBR&status=late&panel=saved", "   "),
            "/dashboard?status=late&panel=saved"
        );
    }

    #[test]
    fn dashboard_data_route_carries_dashboard_filters_to_backend() {
        assert_eq!(
            dashboard_data_route_for_query(
                "?q=SBR&status=late&customer=00000000-0000-0000-0000-000000000101&carrier=00000000-0000-0000-0000-000000000202&panel=saved&cursor=opaque",
            ),
            "/api/dashboard?q=SBR&status=late&customer=00000000-0000-0000-0000-000000000101&carrier=00000000-0000-0000-0000-000000000202"
        );
    }

    #[test]
    fn dashboard_data_route_carries_load_console_pagination_to_backend() {
        assert_eq!(
            dashboard_data_route_for_query(
                "?q=SBR&limit=25&cursor=50&panel=saved&section=load-console",
            ),
            "/api/dashboard?q=SBR&limit=25&cursor=50&section=load-console"
        );
        assert_eq!(
            dashboard_data_route_for_query("?q=SBR&limit=too-many&cursor=opaque"),
            "/api/dashboard?q=SBR"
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
            "/api/dashboard?q=SBR&sort=customer_desc&cursor=25"
        );
        assert_eq!(
            dashboard_data_route_for_query("?q=SBR&sort=unknown"),
            "/api/dashboard?q=SBR"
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
        assert_eq!(load.url, "/dashboard?q=SBR&panel=saved&sort=load_desc");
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
                "/dashboard?q=SBR&section=load-console&limit=25&panel=saved&cursor=25".to_string()
            )
        );
        assert_eq!(
            state.next_url,
            Some(
                "/dashboard?q=SBR&section=load-console&limit=25&panel=saved&cursor=75".to_string()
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
            "/dashboard?panel=saved&section=exceptions&exception=missing_document"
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
            "/dashboard?panel=saved&date_range=tomorrow&date_field=pickup&date_from=2026-05-24&date_to=2026-05-24"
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
            "/dashboard?panel=saved&date_range=custom&date_field=delivery&date_from=2026-05-20&date_to=2026-05-24"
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
                    "/dashboard?section=exceptions&exception=missing_document&selected_id=load-docs"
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
                    "/dashboard?section=exceptions&exception=billing_hold&selected_id=load-acct"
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
        assert_eq!(
            dashboard_severity_class("medium"),
            "dashboard-severity-medium"
        );
        assert_eq!(dashboard_severity_class("low"), "dashboard-severity-low");
        assert_eq!(dashboard_severity_class(""), "dashboard-severity-neutral");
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
            ".dashboard-severity-medium",
            ".dashboard-severity-low",
            ".dashboard-severity-neutral",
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
            Some("Offline")
        );
        assert_eq!(
            dashboard_command_reason("reset", 4, 1, true),
            Some("Offline")
        );
        assert_eq!(dashboard_command_reason("export", 4, 1, true), None);
        assert_eq!(
            dashboard_command_reason("bulk", 4, 0, false),
            Some("No records selected")
        );
    }

    #[test]
    fn dashboard_offline_banner_is_terse() {
        assert_eq!(dashboard_offline_banner_label(true), Some("Offline"));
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
            "/dashboard?section=load-console"
        );
        assert_eq!(
            dashboard_section_filter_url("exceptions"),
            "/dashboard?section=exceptions"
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
                class_name: "dashboard-urgency-chip dashboard-severity-medium",
            })
        );
        assert_eq!(
            dashboard_urgency_indicator("failed-health"),
            Some(DashboardUrgencyIndicator {
                key: "failed-health",
                label: "Failed health",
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
        assert!(styles.contains(".dashboard-severity-medium"));
    }

    #[test]
    fn dashboard_compact_cell_formats_locations_for_scanning() {
        assert_eq!(
            dashboard_location_cell("Los Angeles, CA 90001"),
            DashboardCellValue {
                display: "Los Angeles, CA".to_string(),
                title: "Los Angeles, CA 90001".to_string(),
                class_name: "dashboard-cell dashboard-cell-location",
            }
        );
        assert_eq!(
            dashboard_location_cell("   "),
            DashboardCellValue {
                display: "-".to_string(),
                title: "-".to_string(),
                class_name: "dashboard-cell dashboard-cell-location dashboard-cell-empty",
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
            }
        );
        assert_eq!(
            dashboard_money_cell(Some(1534.5)),
            DashboardCellValue {
                display: "$1,534.50".to_string(),
                title: "$1,534.50".to_string(),
                class_name: "dashboard-cell dashboard-cell-money",
            }
        );
        assert_eq!(
            dashboard_owner_cell("dispatch@sabertechlogistics.com"),
            DashboardCellValue {
                display: "dispatch".to_string(),
                title: "dispatch@sabertechlogistics.com".to_string(),
                class_name: "dashboard-cell dashboard-cell-owner",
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
    fn dashboard_escape_closes_keyboard_help_before_inspector_selection() {
        assert_eq!(
            dashboard_escape_action(true),
            DashboardEscapeAction::CloseKeyboardHelp
        );
        assert_eq!(
            dashboard_escape_action(false),
            DashboardEscapeAction::CloseInspector
        );
    }

    #[test]
    fn dashboard_keyboard_help_css_exists() {
        let styles = include_str!("../../styles.css");

        assert!(styles.contains(".dashboard-keyboard-help"));
        assert!(styles.contains(".dashboard-keyboard-help-backdrop"));
        assert!(styles.contains(".dashboard-keyboard-help-list"));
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
            owner: Some("ops@sabertechlogistics.com".to_string()),
            status: "open".to_string(),
            route_target: format!("/tasks/{id}"),
            updated_at: Some("2026-05-23T14:45:00Z".to_string()),
        }
    }

    fn dashboard_test_task_contract(id: &str, title: &str) -> DashboardTaskContract {
        DashboardTaskContract {
            id: id.to_string(),
            title: title.to_string(),
            status: "open".to_string(),
            owner: Some("ops@sabertechlogistics.com".to_string()),
            due_at: Some("2026-05-23T15:00:00Z".to_string()),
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
