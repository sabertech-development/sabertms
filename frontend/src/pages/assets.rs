use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_params_map, use_query_map};
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;

const ASSET_LIST_ROUTE: &str = "/api/assets?limit=25";
const TABS: &[&str] = &["Directory", "Assignments", "Maintenance", "Compliance"];
const COLUMNS: &[&str] = &[
    "Unit",
    "Type",
    "Status",
    "Location",
    "Driver",
    "Carrier",
    "Terminal",
    "Home base",
    "Yard",
    "Region",
    "Available",
    "Available after",
    "Load",
    "Next load",
    "Holds",
    "Confidence",
    "Equipment",
    "VIN / Serial",
    "Plate",
    "Compliance",
    "Maintenance",
    "Inspection",
    "Movement",
    "Owner",
    "Risk",
    "Setup",
];
const ASSET_TYPE_FILTERS: &[(&str, &str)] = &[
    ("", "All types"),
    ("tractor", "Tractor"),
    ("trailer", "Trailer"),
    ("box_truck", "Box truck"),
    ("reefer", "Reefer"),
    ("chassis", "Chassis"),
    ("container", "Container"),
    ("other", "Other"),
];
const STATUS_FILTERS: &[(&str, &str)] = &[
    ("", "All statuses"),
    ("available", "Available"),
    ("assigned", "Assigned"),
    ("in_service", "In service"),
    ("out_of_service", "Out of service"),
    ("maintenance", "Maintenance"),
    ("compliance_hold", "Compliance hold"),
    ("retired", "Retired"),
];
const ASSIGNED_STATE_FILTERS: &[(&str, &str)] = &[
    ("", "Any assignment"),
    ("assigned", "Assigned"),
    ("unassigned", "Unassigned"),
];
const MAINTENANCE_DUE_FILTERS: &[(&str, &str)] = &[
    ("", "Any maintenance"),
    ("due", "Due"),
    ("overdue", "Overdue"),
    ("clear", "Clear"),
];
const SORT_OPTIONS: &[(&str, &str)] = &[
    ("unit_number_asc", "Unit A-Z"),
    ("unit_number_desc", "Unit Z-A"),
    ("status_asc", "Status A-Z"),
    ("status_desc", "Status Z-A"),
    ("asset_type_asc", "Type A-Z"),
    ("asset_type_desc", "Type Z-A"),
    ("terminal_asc", "Terminal A-Z"),
    ("terminal_desc", "Terminal Z-A"),
    ("maintenance_due_asc", "Maintenance oldest"),
    ("maintenance_due_desc", "Maintenance newest"),
    ("inspection_date_asc", "Inspection oldest"),
    ("inspection_date_desc", "Inspection newest"),
    ("last_movement_asc", "Movement oldest"),
    ("last_movement_desc", "Movement newest"),
    ("owner_asc", "Owner A-Z"),
    ("owner_desc", "Owner Z-A"),
    ("updated_asc", "Updated oldest"),
    ("updated_desc", "Updated newest"),
];
const PAGE_LIMITS: &[usize] = &[25, 50, 75, 100];
const ASSIGNMENT_HISTORY_COLUMNS: &[&str] = &[
    "Type", "Target", "Status", "Start", "End", "Actor", "Reason", "Loads", "Tracking",
];

#[derive(Clone, Debug, Deserialize)]
struct AssetListResponse {
    #[serde(default)]
    assets: Vec<AssetRow>,
}

#[derive(Clone, Debug, Deserialize)]
struct AssetCreateResponse {
    asset: AssetRow,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct AssetAssignmentListResponse {
    #[serde(default)]
    assignments: Vec<AssetAssignmentRow>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct AssetAssignmentRow {
    id: String,
    asset_id: String,
    assignment_type: String,
    #[serde(default)]
    load_id: Option<String>,
    #[serde(default)]
    driver: Option<String>,
    #[serde(default)]
    carrier: Option<String>,
    #[serde(default)]
    terminal: Option<String>,
    #[serde(default)]
    yard: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    assigned_at: Option<String>,
    #[serde(default)]
    ended_at: Option<String>,
    #[serde(default)]
    created_by: Option<String>,
    #[serde(default)]
    load_href: Option<String>,
    #[serde(default)]
    tracking_href: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct AssetMaintenanceSummaryResponse {
    maintenance: AssetMaintenanceSummaryRow,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct AssetMaintenanceSummaryRow {
    #[allow(dead_code)]
    asset_id: String,
    unit_number: String,
    #[serde(default)]
    maintenance_status: Option<String>,
    #[serde(default)]
    pm_schedule: Option<String>,
    #[serde(default)]
    next_service_due: Option<String>,
    #[serde(default)]
    last_service_date: Option<String>,
    #[serde(default)]
    mileage: Option<i32>,
    #[serde(default)]
    engine_hours: Option<i32>,
    #[serde(default)]
    open_issues: Option<i32>,
    #[serde(default)]
    repair_orders: Option<String>,
    #[serde(default)]
    shop_vendor: Option<String>,
    #[serde(default)]
    estimated_return_to_service: Option<String>,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    documents: Option<String>,
    #[serde(default)]
    maintenance_due: Option<bool>,
    #[serde(default)]
    maintenance_overdue: Option<bool>,
    #[serde(default)]
    availability_status: Option<String>,
    #[serde(default)]
    available_now: Option<bool>,
    #[serde(default)]
    maintenance_hold: Option<bool>,
    #[serde(default)]
    compliance_hold: Option<bool>,
    #[serde(default)]
    dispatch_hold: Option<bool>,
    #[serde(default)]
    current_load: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
struct AssetCreateDraft {
    unit_number: String,
    asset_type: String,
    status: String,
    ownership_type: String,
    lessor: String,
    lease_start: String,
    lease_end: String,
    ownership_notes: String,
    ownership_cost: String,
    equipment_class: String,
    terminal: String,
    home_base: String,
    yard: String,
    operating_region: String,
    current_load: String,
    next_planned_load: String,
    available_now: bool,
    available_after: String,
    out_of_service_reason: String,
    maintenance_hold: bool,
    compliance_hold: bool,
    dispatch_hold: bool,
    location_confidence: String,
    last_known_location: String,
    owner: String,
}

impl Default for AssetCreateDraft {
    fn default() -> Self {
        Self {
            unit_number: String::new(),
            asset_type: String::new(),
            status: String::new(),
            ownership_type: String::new(),
            lessor: String::new(),
            lease_start: String::new(),
            lease_end: String::new(),
            ownership_notes: String::new(),
            ownership_cost: String::new(),
            equipment_class: String::new(),
            terminal: String::new(),
            home_base: String::new(),
            yard: String::new(),
            operating_region: String::new(),
            current_load: String::new(),
            next_planned_load: String::new(),
            available_now: true,
            available_after: String::new(),
            out_of_service_reason: String::new(),
            maintenance_hold: false,
            compliance_hold: false,
            dispatch_hold: false,
            location_confidence: String::new(),
            last_known_location: String::new(),
            owner: String::new(),
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
struct AssetSessionResponse {
    user: Option<AssetSessionUser>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct AssetSessionUser {
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct AssetRow {
    id: String,
    unit_number: String,
    #[serde(default)]
    asset_type: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    current_location: Option<String>,
    #[serde(default)]
    assigned_driver: Option<String>,
    #[serde(default)]
    assigned_carrier: Option<String>,
    #[serde(default)]
    terminal: Option<String>,
    #[serde(default)]
    home_base: Option<String>,
    #[serde(default)]
    yard: Option<String>,
    #[serde(default)]
    operating_region: Option<String>,
    #[serde(default)]
    current_load: Option<String>,
    #[serde(default)]
    next_planned_load: Option<String>,
    #[serde(default)]
    available_now: Option<bool>,
    #[serde(default)]
    available_after: Option<String>,
    #[serde(default)]
    out_of_service_reason: Option<String>,
    #[serde(default)]
    maintenance_hold: Option<bool>,
    #[serde(default)]
    compliance_hold: Option<bool>,
    #[serde(default)]
    dispatch_hold: Option<bool>,
    #[serde(default)]
    location_confidence: Option<String>,
    #[serde(default)]
    last_known_location: Option<String>,
    #[serde(default)]
    equipment_type: Option<String>,
    #[serde(default)]
    vin_or_serial: Option<String>,
    #[serde(default)]
    plate: Option<String>,
    #[serde(default)]
    compliance_flags: Option<String>,
    #[serde(default)]
    maintenance_due: Option<String>,
    #[serde(default)]
    last_inspection: Option<String>,
    #[serde(default)]
    last_movement: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    risk_flags: Option<String>,
    #[serde(default)]
    setup_blockers: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
    #[serde(default)]
    plate_state: Option<String>,
    #[serde(default)]
    make: Option<String>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    year: Option<String>,
    #[serde(default)]
    equipment_class: Option<String>,
    #[serde(default)]
    dimensions: Option<String>,
    #[serde(default)]
    weight_capacity: Option<String>,
    #[serde(default)]
    capabilities: Option<String>,
    #[serde(default)]
    ownership_type: Option<String>,
    #[serde(default)]
    lease_start: Option<String>,
    #[serde(default)]
    lease_end: Option<String>,
    #[serde(default)]
    lessor: Option<String>,
    #[serde(default)]
    ownership_notes: Option<String>,
    #[serde(default)]
    ownership_cost: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum AssetShellState {
    Loading,
    Empty,
    Ready,
    Error(String),
    PermissionDenied,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct AssetFilters {
    asset_type: String,
    status: String,
    equipment_type: String,
    terminal: String,
    operating_region: String,
    assigned_state: String,
    maintenance_due: String,
    expired_compliance: bool,
    reefer_capable: bool,
    hazmat_capable: bool,
    available_now: bool,
    maintenance_hold: bool,
    compliance_hold: bool,
    dispatch_hold: bool,
    location_confidence: String,
    out_of_service: bool,
    retired: bool,
    selected_id: String,
    sort: String,
    limit: usize,
    cursor: usize,
}

#[component]
pub fn AssetsPage() -> impl IntoView {
    let assets = create_rw_signal(Vec::<AssetRow>::new());
    let state = create_rw_signal(AssetShellState::Loading);
    let permissions = create_rw_signal(Vec::<String>::new());
    let create_draft = create_rw_signal(AssetCreateDraft::default());
    let create_feedback = create_rw_signal(Option::<String>::None);
    let query = use_query_map();
    let navigate = use_navigate();
    let filters = create_memo(move |_| asset_filters_from_query(&query.get().to_query_string()));
    let create_mode = create_memo(move |_| {
        query.with(|query| query.get("mode").map(String::as_str) == Some("create"))
    });

    create_effect(move |_| {
        let route = asset_filtered_list_route(&filters.get());
        state.set(AssetShellState::Loading);
        assets.set(Vec::new());

        spawn_local(async move {
            match Request::get(&route).send().await {
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    state.try_set(AssetShellState::PermissionDenied);
                }
                Ok(response) if response.ok() => match response.json::<AssetListResponse>().await {
                    Ok(payload) if payload.assets.is_empty() => {
                        assets.try_set(payload.assets);
                        state.try_set(AssetShellState::Empty);
                    }
                    Ok(payload) => {
                        assets.try_set(payload.assets);
                        state.try_set(AssetShellState::Ready);
                    }
                    Err(_) => {
                        state.try_set(AssetShellState::Error("Assets unavailable.".to_string()));
                    }
                },
                Ok(_) | Err(_) => {
                    state.try_set(AssetShellState::Error("Assets unavailable.".to_string()));
                }
            }
        });
    });

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get("/api/auth/session").send().await {
                if response.ok() {
                    if let Ok(session) = response.json::<AssetSessionResponse>().await {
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
            <div class="feature-heading">
                <div>
                    <p class="eyebrow">"Network"</p>
                    <h1>"Assets"</h1>
                </div>
                <div class="header-actions">
                    <button class="secondary-action" type="button">"Refresh"</button>
                    {move || {
                        if asset_can_export(&permissions.get()) {
                            view! {
                                <a
                                    class="secondary-action"
                                    href=asset_export_route(&filters.get())
                                >
                                    "Export"
                                </a>
                            }.into_view()
                        } else {
                            view! {
                                <button class="secondary-action" type="button" disabled=true>
                                    "Export"
                                </button>
                            }.into_view()
                        }
                    }}
                    <button
                        class="primary-action"
                        type="button"
                        disabled=move || !asset_can_create(&permissions.get())
                        on:click={
                            let navigate = navigate.clone();
                            let permissions = permissions;
                            move |_| {
                                if asset_can_create(&permissions.get_untracked()) {
                                    navigate(asset_create_mode_url(), Default::default());
                                }
                            }
                        }
                    >
                        "New Asset"
                    </button>
                </div>
            </div>

            <div class="feature-layout">
                <main class="work-area">
                    <div class="tab-strip" role="tablist" aria-label="Asset views">
                        {TABS.iter().map(|tab| {
                            view! {
                                <button
                                    class="tab-button"
                                    class:active=*tab == "Directory"
                                    type="button"
                                    role="tab"
                                    aria-selected=(*tab == "Directory").to_string()
                                >
                                    {*tab}
                                </button>
                            }
                        }).collect_view()}
                    </div>

                    <div class="data-panel">
                        <div class="panel-toolbar">
                            <h2>"Directory"</h2>
                        </div>
                        <div class="filter-bar" aria-label="Asset filters">
                            <label>
                                <span>"Type"</span>
                                <select
                                    prop:value=move || filters.get().asset_type
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "asset_type", &value), Default::default());
                                        }
                                    }
                                >
                                    {ASSET_TYPE_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                </select>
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
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "status", &value), Default::default());
                                        }
                                    }
                                >
                                    {STATUS_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                </select>
                            </label>
                            <label>
                                <span>"Equipment"</span>
                                <input
                                    type="search"
                                    placeholder="Equipment"
                                    prop:value=move || filters.get().equipment_type
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "equipment_type", &value), Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Terminal"</span>
                                <input
                                    type="search"
                                    placeholder="Terminal"
                                    prop:value=move || filters.get().terminal
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "terminal", &value), Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Region"</span>
                                <input
                                    type="search"
                                    placeholder="Region"
                                    prop:value=move || filters.get().operating_region
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "operating_region", &value), Default::default());
                                        }
                                    }
                                />
                            </label>
                            <label>
                                <span>"Assigned"</span>
                                <select
                                    prop:value=move || filters.get().assigned_state
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "assigned_state", &value), Default::default());
                                        }
                                    }
                                >
                                    {ASSIGNED_STATE_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                </select>
                            </label>
                            <label>
                                <span>"Maintenance"</span>
                                <select
                                    prop:value=move || filters.get().maintenance_due
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "maintenance_due", &value), Default::default());
                                        }
                                    }
                                >
                                    {MAINTENANCE_DUE_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                </select>
                            </label>
                            {[
                                ("expired_compliance", "Expired compliance"),
                                ("reefer_capable", "Reefer"),
                                ("hazmat_capable", "Hazmat"),
                                ("available_now", "Available now"),
                                ("maintenance_hold", "Maintenance hold"),
                                ("compliance_hold", "Compliance hold"),
                                ("dispatch_hold", "Dispatch hold"),
                                ("out_of_service", "Out of service"),
                                ("retired", "Retired"),
                            ].into_iter().map(|(key, label)| {
                                view! {
                                    <label class="checkbox-filter">
                                        <input
                                            type="checkbox"
                                            prop:checked=move || asset_filter_flag(&filters.get(), key)
                                            on:change={
                                                let navigate = navigate.clone();
                                                let query = query.clone();
                                                move |event| {
                                                    let value = if event_target_checked(&event) { "true" } else { "" };
                                                    navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), key, value), Default::default());
                                                }
                                            }
                                        />
                                        <span>{label}</span>
                                    </label>
                                }
                            }).collect_view()}
                            <label>
                                <span>"Confidence"</span>
                                <input
                                    type="search"
                                    placeholder="Confidence"
                                    prop:value=move || filters.get().location_confidence
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "location_confidence", &value), Default::default());
                                        }
                                    }
                                />
                            </label>
                            <button
                                type="button"
                                on:click={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |_| navigate(&asset_filters_clear_url(&query.get_untracked().to_query_string()), Default::default())
                                }
                            >
                                "Clear"
                            </button>
                        </div>
                        <div class="filter-bar" aria-label="Asset sorting and pagination">
                            <label>
                                <span>"Sort"</span>
                                <select
                                    prop:value=move || filters.get().sort
                                    on:change={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |event| {
                                            let value = event_target_value(&event);
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "sort", &value), Default::default());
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
                                            navigate(&asset_filter_url_with(&query.get_untracked().to_query_string(), "limit", &value), Default::default());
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
                                            let cursor = current.cursor.saturating_sub(current.limit);
                                            navigate(&asset_pagination_url(&query.get_untracked().to_query_string(), cursor), Default::default());
                                        }
                                    }
                                >
                                    "Previous"
                                </button>
                                <span>{move || format!("{}-{}", filters.get().cursor + 1, filters.get().cursor + filters.get().limit)}</span>
                                <button
                                    type="button"
                                    disabled=move || assets.get().len() < filters.get().limit
                                    on:click={
                                        let navigate = navigate.clone();
                                        let query = query.clone();
                                        move |_| {
                                            let current = filters.get_untracked();
                                            let cursor = (current.cursor + current.limit).min(10_000);
                                            navigate(&asset_pagination_url(&query.get_untracked().to_query_string(), cursor), Default::default());
                                        }
                                    }
                                >
                                    "Next"
                                </button>
                            </div>
                        </div>
                        <div class="table-scroll">
                            <table class="data-table">
                                <thead>
                                    <tr>
                                        {COLUMNS.iter().map(|column| view! { <th>{*column}</th> }).collect_view()}
                                    </tr>
                                </thead>
                                <tbody>
                                    {move || {
                                        let selected_id = query.with(|query| query.get("selected_id").cloned());
                                        let visible = asset_visible_rows(&assets.get(), &filters.get());
                                        asset_table_body(state.get(), visible, selected_id)
                                    }}
                                </tbody>
                            </table>
                        </div>
                    </div>
                </main>

                <aside class="inspector-panel">
                    <p class="eyebrow">"Inspector"</p>
                    {move || {
                        if create_mode.get() {
                            if !asset_can_create(&permissions.get()) {
                                return view! {
                                    <div class="asset-profile-inspector">
                                        <h2>"Permission denied"</h2>
                                    </div>
                                }.into_view();
                            }
                            return view! {
                                <div class="asset-profile-inspector">
                                    <h2>"New asset"</h2>
                                    <form
                                        class="asset-create-form"
                                        data-route=asset_create_route()
                                        on:submit={
                                            let create_draft = create_draft;
                                            let create_feedback = create_feedback;
                                            let assets = assets;
                                            let state = state;
                                            let navigate = navigate.clone();
                                            move |event| {
                                                event.prevent_default();
                                                let draft = create_draft.get_untracked();
                                                if let Some(error) = asset_create_validation_error(&draft) {
                                                    create_feedback.set(Some(error));
                                                    return;
                                                }

                                                create_feedback.set(Some("Creating asset...".to_string()));
                                                spawn_local({
                                                    let create_feedback = create_feedback;
                                                    let navigate = navigate.clone();
                                                    async move {
                                                        let request = match Request::post(asset_create_route()).json(&draft) {
                                                            Ok(request) => request,
                                                            Err(_) => {
                                                                create_feedback.try_set(Some("Asset create request could not be prepared.".to_string()));
                                                                return;
                                                            }
                                                        };

                                                        match request.send().await {
                                                            Ok(response) if response.ok() => {
                                                                match response.json::<AssetCreateResponse>().await {
                                                                    Ok(payload) => {
                                                                        let asset_id = payload.asset.id.clone();
                                                                        assets.try_update(|rows| rows.push(payload.asset));
                                                                        state.try_set(AssetShellState::Ready);
                                                                        create_draft.try_set(AssetCreateDraft::default());
                                                                        create_feedback.try_set(None);
                                                                        navigate(&asset_create_success_url(&asset_id), Default::default());
                                                                    }
                                                                    Err(_) => {
                                                                        create_feedback.try_set(Some("Asset create response was unavailable.".to_string()));
                                                                    }
                                                                }
                                                            }
                                                            Ok(response) if response.status() == 409 => {
                                                                create_feedback.try_set(Some("Unit number already exists.".to_string()));
                                                            }
                                                            Ok(response) if response.status() == 401 || response.status() == 403 => {
                                                                create_feedback.try_set(Some("Permission denied.".to_string()));
                                                            }
                                                            Ok(_) | Err(_) => {
                                                                create_feedback.try_set(Some("Asset could not be created.".to_string()));
                                                            }
                                                        }
                                                    }
                                                });
                                            }
                                        }
                                    >
                                        <label>
                                            <span>"Unit"</span>
                                            <input
                                                required=true
                                                prop:value=move || create_draft.get().unit_number
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.unit_number = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Type"</span>
                                            <select
                                                required=true
                                                prop:value=move || create_draft.get().asset_type
                                                on:change=move |event| {
                                                    create_draft.update(|draft| draft.asset_type = event_target_value(&event));
                                                }
                                            >
                                                <option value="">"Select type"</option>
                                                {ASSET_TYPE_FILTERS.iter().filter(|(value, _)| !value.is_empty()).map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                            </select>
                                        </label>
                                        <label>
                                            <span>"Status"</span>
                                            <select
                                                required=true
                                                prop:value=move || create_draft.get().status
                                                on:change=move |event| {
                                                    create_draft.update(|draft| draft.status = event_target_value(&event));
                                                }
                                            >
                                                <option value="">"Select status"</option>
                                                {STATUS_FILTERS.iter().filter(|(value, _)| !value.is_empty()).map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                                            </select>
                                        </label>
                                        <label>
                                            <span>"Ownership"</span>
                                            <select
                                                required=true
                                                prop:value=move || create_draft.get().ownership_type
                                                on:change=move |event| {
                                                    create_draft.update(|draft| draft.ownership_type = event_target_value(&event));
                                                }
                                            >
                                                <option value="">"Select ownership"</option>
                                                <option value="owned">"Owned"</option>
                                                <option value="leased">"Leased"</option>
                                                <option value="carrier_owned">"Carrier owned"</option>
                                                <option value="customer_owned">"Customer owned"</option>
                                                <option value="rented">"Rented"</option>
                                                <option value="unknown">"Unknown"</option>
                                            </select>
                                        </label>
                                        <label>
                                            <span>"Lessor"</span>
                                            <input
                                                prop:value=move || create_draft.get().lessor
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.lessor = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Lease start"</span>
                                            <input
                                                type="date"
                                                prop:value=move || create_draft.get().lease_start
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.lease_start = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Lease end"</span>
                                            <input
                                                type="date"
                                                prop:value=move || create_draft.get().lease_end
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.lease_end = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Ownership notes"</span>
                                            <input
                                                prop:value=move || create_draft.get().ownership_notes
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.ownership_notes = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Ownership cost"</span>
                                            <input
                                                prop:value=move || create_draft.get().ownership_cost
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.ownership_cost = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Class"</span>
                                            <input
                                                required=true
                                                prop:value=move || create_draft.get().equipment_class
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.equipment_class = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Terminal"</span>
                                            <input
                                                prop:value=move || create_draft.get().terminal
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.terminal = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Home base"</span>
                                            <input
                                                prop:value=move || create_draft.get().home_base
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.home_base = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Yard"</span>
                                            <input
                                                prop:value=move || create_draft.get().yard
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.yard = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Region"</span>
                                            <input
                                                prop:value=move || create_draft.get().operating_region
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.operating_region = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Current load"</span>
                                            <input
                                                prop:value=move || create_draft.get().current_load
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.current_load = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Next load"</span>
                                            <input
                                                prop:value=move || create_draft.get().next_planned_load
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.next_planned_load = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Available after"</span>
                                            <input
                                                type="datetime-local"
                                                prop:value=move || create_draft.get().available_after
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.available_after = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Last known location"</span>
                                            <input
                                                prop:value=move || create_draft.get().last_known_location
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.last_known_location = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"Confidence"</span>
                                            <input
                                                prop:value=move || create_draft.get().location_confidence
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.location_confidence = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <label>
                                            <span>"OOS reason"</span>
                                            <input
                                                prop:value=move || create_draft.get().out_of_service_reason
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.out_of_service_reason = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        {[
                                            ("available_now", "Available now"),
                                            ("maintenance_hold", "Maintenance hold"),
                                            ("compliance_hold", "Compliance hold"),
                                            ("dispatch_hold", "Dispatch hold"),
                                        ].into_iter().map(|(key, label)| {
                                            view! {
                                                <label class="checkbox-filter">
                                                    <input
                                                        type="checkbox"
                                                        prop:checked=move || asset_create_flag(&create_draft.get(), key)
                                                        on:change=move |event| {
                                                            create_draft.update(|draft| asset_set_create_flag(draft, key, event_target_checked(&event)));
                                                        }
                                                    />
                                                    <span>{label}</span>
                                                </label>
                                            }
                                        }).collect_view()}
                                        <label>
                                            <span>"Owner"</span>
                                            <input
                                                prop:value=move || create_draft.get().owner
                                                on:input=move |event| {
                                                    create_draft.update(|draft| draft.owner = event_target_value(&event));
                                                }
                                            />
                                        </label>
                                        <div class="carrier-page-actions">
                                            <button type="submit">"Create"</button>
                                            <button
                                                type="button"
                                                on:click={
                                                    let navigate = navigate.clone();
                                                    move |_| navigate("/assets", Default::default())
                                                }
                                            >
                                                "Cancel"
                                            </button>
                                        </div>
                                        {move || create_feedback.get().map(|message| view! { <p class="form-feedback">{message}</p> })}
                                    </form>
                                </div>
                            }.into_view();
                        }

                        let rows = asset_visible_rows(&assets.get(), &filters.get());
                        let selected_id = filters.get().selected_id;
                        match selected_asset_row(&rows, &selected_id) {
                            Some(asset) => view! {
                                <div class="asset-profile-inspector">
                                    <h2>{asset.unit_number.clone()}</h2>
                                    <dl class="detail-list">
                                        {asset_profile_rows(&asset, &permissions.get()).into_iter().map(|(label, value)| view! {
                                            <>
                                                <dt>{label}</dt>
                                                <dd>{value}</dd>
                                            </>
                                        }).collect_view()}
                                    </dl>
                                    <nav class="carrier-profile-links" aria-label="Asset profile links">
                                        {asset_profile_links(&asset, &permissions.get()).into_iter().map(|(label, href)| view! {
                                            <a href=href>{label}</a>
                                        }).collect_view()}
                                    </nav>
                                </div>
                            }.into_view(),
                            None => view! {
                                <>
                                    <h2>{asset_shell_state_label(&state.get())}</h2>
                                    <dl class="detail-list">
                                        <dt>"Route"</dt>
                                        <dd>{asset_list_route()}</dd>
                                        <dt>"Records"</dt>
                                        <dd>{assets.get().len().to_string()}</dd>
                                    </dl>
                                </>
                            }.into_view(),
                        }
                    }}
                </aside>
            </div>
        </section>
    }
}

#[component]
pub fn AssetAssignmentsPage() -> impl IntoView {
    let params = use_params_map();
    let assignments = create_rw_signal(Vec::<AssetAssignmentRow>::new());
    let state = create_rw_signal(AssetShellState::Loading);
    let asset_id = create_memo(move |_| {
        params.with(|params| params.get("asset_id").cloned().unwrap_or_default())
    });

    create_effect(move |_| {
        let asset_id = asset_id.get();
        if asset_id.trim().is_empty() {
            state.set(AssetShellState::Error(
                "Asset assignment history unavailable.".to_string(),
            ));
            assignments.set(Vec::new());
            return;
        }

        let route = asset_assignments_route(&asset_id);
        state.set(AssetShellState::Loading);
        assignments.set(Vec::new());

        spawn_local(async move {
            match Request::get(&route).send().await {
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    state.try_set(AssetShellState::PermissionDenied);
                }
                Ok(response) if response.ok() => {
                    match response.json::<AssetAssignmentListResponse>().await {
                        Ok(payload) if payload.assignments.is_empty() => {
                            assignments.try_set(payload.assignments);
                            state.try_set(AssetShellState::Empty);
                        }
                        Ok(payload) => {
                            assignments.try_set(payload.assignments);
                            state.try_set(AssetShellState::Ready);
                        }
                        Err(_) => {
                            state.try_set(AssetShellState::Error(
                                "Asset assignment history unavailable.".to_string(),
                            ));
                        }
                    }
                }
                Ok(_) | Err(_) => {
                    state.try_set(AssetShellState::Error(
                        "Asset assignment history unavailable.".to_string(),
                    ));
                }
            }
        });
    });

    view! {
        <section class="feature-page">
            <div class="feature-heading">
                <div>
                    <p class="eyebrow">"Assets"</p>
                    <h1>"Assignment History"</h1>
                </div>
                <div class="header-actions">
                    <a class="secondary-action" href="/assets">"Assets"</a>
                </div>
            </div>
            <main class="work-area">
                <div class="data-panel">
                    <div class="panel-toolbar">
                        <h2>{move || asset_id.get()}</h2>
                    </div>
                    <div class="table-scroll">
                        <table class="data-table">
                            <thead>
                                <tr>
                                    {ASSIGNMENT_HISTORY_COLUMNS.iter().map(|column| view! { <th>{*column}</th> }).collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                {move || asset_assignment_history_body(state.get(), assignments.get())}
                            </tbody>
                        </table>
                    </div>
                </div>
            </main>
        </section>
    }
}

#[component]
pub fn AssetMaintenancePage() -> impl IntoView {
    let params = use_params_map();
    let maintenance = create_rw_signal(Option::<AssetMaintenanceSummaryRow>::None);
    let state = create_rw_signal(AssetShellState::Loading);
    let asset_id = create_memo(move |_| {
        params.with(|params| params.get("asset_id").cloned().unwrap_or_default())
    });

    create_effect(move |_| {
        let asset_id = asset_id.get();
        if asset_id.trim().is_empty() {
            state.set(AssetShellState::Error(
                "Asset maintenance summary unavailable.".to_string(),
            ));
            maintenance.set(None);
            return;
        }

        let route = asset_maintenance_route(&asset_id);
        state.set(AssetShellState::Loading);
        maintenance.set(None);

        spawn_local(async move {
            match Request::get(&route).send().await {
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    state.try_set(AssetShellState::PermissionDenied);
                }
                Ok(response) if response.ok() => {
                    match response.json::<AssetMaintenanceSummaryResponse>().await {
                        Ok(payload) => {
                            maintenance.try_set(Some(payload.maintenance));
                            state.try_set(AssetShellState::Ready);
                        }
                        Err(_) => {
                            state.try_set(AssetShellState::Error(
                                "Asset maintenance summary unavailable.".to_string(),
                            ));
                        }
                    }
                }
                Ok(_) | Err(_) => {
                    state.try_set(AssetShellState::Error(
                        "Asset maintenance summary unavailable.".to_string(),
                    ));
                }
            }
        });
    });

    view! {
        <section class="feature-page">
            <div class="feature-heading">
                <div>
                    <p class="eyebrow">"Assets"</p>
                    <h1>"Maintenance"</h1>
                </div>
                <div class="header-actions">
                    <a class="secondary-action" href="/assets">"Assets"</a>
                </div>
            </div>
            <main class="work-area">
                <div class="data-panel">
                    <div class="panel-toolbar">
                        <h2>{move || asset_id.get()}</h2>
                    </div>
                    {move || match maintenance.get() {
                        Some(summary) => view! {
                            <dl class="detail-list">
                                {asset_maintenance_rows(&summary).into_iter().map(|(label, value)| view! {
                                    <>
                                        <dt>{label}</dt>
                                        <dd>{value}</dd>
                                    </>
                                }).collect_view()}
                            </dl>
                        }.into_view(),
                        None => view! {
                            <p class="empty-state">{asset_shell_state_label(&state.get())}</p>
                        }.into_view(),
                    }}
                </div>
            </main>
        </section>
    }
}

fn asset_table_body(
    state: AssetShellState,
    assets: Vec<AssetRow>,
    selected_id: Option<String>,
) -> View {
    match state {
        AssetShellState::Loading => asset_state_row("Loading assets"),
        AssetShellState::Empty => asset_state_row("No assets returned."),
        AssetShellState::PermissionDenied => asset_state_row("Permission denied"),
        AssetShellState::Error(message) => asset_state_row(&message),
        AssetShellState::Ready => assets
            .into_iter()
            .map(|asset| {
                let is_selected = selected_id.as_deref() == Some(asset.id.as_str());
                let href = asset_selected_href(&asset);
                let cells = asset_directory_cells(&asset);
                view! {
                    <tr class:selected=is_selected>
                        <td><a href=href>{cells[0].clone()}</a></td>
                        {cells.into_iter().skip(1).map(|cell| view! { <td>{cell}</td> }).collect_view()}
                    </tr>
                }
            })
            .collect_view(),
    }
}

fn asset_state_row(message: &str) -> View {
    view! {
        <tr>
            <td colspan=COLUMNS.len().to_string() class="empty-state">{message.to_string()}</td>
        </tr>
    }
    .into_view()
}

fn asset_assignment_history_body(
    state: AssetShellState,
    assignments: Vec<AssetAssignmentRow>,
) -> View {
    if assignments.is_empty() {
        return view! {
            <tr>
                <td colspan=ASSIGNMENT_HISTORY_COLUMNS.len().to_string() class="empty-state">
                    {asset_shell_state_label(&state)}
                </td>
            </tr>
        }
        .into_view();
    }

    assignments
        .into_iter()
        .map(|assignment| {
            let load_href = asset_assignment_load_href(&assignment);
            let tracking_href = asset_assignment_tracking_href(&assignment);
            view! {
                <tr data-assignment-id=assignment.id.clone()>
                    <td>{asset_cell(Some(assignment.assignment_type.clone()))}</td>
                    <td>{asset_assignment_target(&assignment)}</td>
                    <td>{asset_cell(assignment.status.clone())}</td>
                    <td>{asset_cell(assignment.assigned_at.clone())}</td>
                    <td>{asset_cell(assignment.ended_at.clone())}</td>
                    <td>{asset_cell(assignment.created_by.clone())}</td>
                    <td>{asset_cell(assignment.reason.clone())}</td>
                    <td>{asset_assignment_link(load_href, "Loads")}</td>
                    <td>{asset_assignment_link(tracking_href, "Tracking")}</td>
                </tr>
            }
        })
        .collect_view()
}

fn asset_assignment_link(href: Option<String>, label: &'static str) -> View {
    match href {
        Some(href) => view! { <a href=href>{label}</a> }.into_view(),
        None => view! { <span>"-"</span> }.into_view(),
    }
}

fn asset_assignment_target(assignment: &AssetAssignmentRow) -> String {
    match assignment.assignment_type.as_str() {
        "load" => asset_cell(assignment.load_id.clone()),
        "driver" => asset_cell(assignment.driver.clone()),
        "carrier" => asset_cell(assignment.carrier.clone()),
        "terminal" => asset_cell(assignment.terminal.clone()),
        "yard" => asset_cell(assignment.yard.clone()),
        _ => "-".to_string(),
    }
}

fn asset_assignments_route(asset_id: &str) -> String {
    format!(
        "/api/assets/{}/assignments",
        urlencoding::encode(asset_id.trim())
    )
}

fn asset_maintenance_route(asset_id: &str) -> String {
    format!(
        "/api/assets/{}/maintenance",
        urlencoding::encode(asset_id.trim())
    )
}

fn asset_maintenance_rows(summary: &AssetMaintenanceSummaryRow) -> Vec<(String, String)> {
    vec![
        (
            "Unit".to_string(),
            asset_cell(Some(summary.unit_number.clone())),
        ),
        (
            "Maintenance status".to_string(),
            asset_cell(summary.maintenance_status.clone()),
        ),
        (
            "PM schedule".to_string(),
            asset_cell(summary.pm_schedule.clone()),
        ),
        (
            "Next service due".to_string(),
            asset_cell(summary.next_service_due.clone()),
        ),
        (
            "Last service date".to_string(),
            asset_cell(summary.last_service_date.clone()),
        ),
        ("Mileage".to_string(), asset_i32_cell(summary.mileage)),
        (
            "Engine hours".to_string(),
            asset_i32_cell(summary.engine_hours),
        ),
        (
            "Open issues".to_string(),
            asset_i32_cell(summary.open_issues),
        ),
        (
            "Repair orders".to_string(),
            asset_cell(summary.repair_orders.clone()),
        ),
        (
            "Shop / vendor".to_string(),
            asset_cell(summary.shop_vendor.clone()),
        ),
        (
            "Estimated return".to_string(),
            asset_cell(summary.estimated_return_to_service.clone()),
        ),
        (
            "Maintenance due".to_string(),
            asset_bool_cell(summary.maintenance_due, "Yes", "No"),
        ),
        (
            "Maintenance overdue".to_string(),
            asset_bool_cell(summary.maintenance_overdue, "Yes", "No"),
        ),
        (
            "Availability".to_string(),
            asset_cell(summary.availability_status.clone()),
        ),
        (
            "Available now".to_string(),
            asset_bool_cell(summary.available_now, "Yes", "No"),
        ),
        (
            "Maintenance hold".to_string(),
            asset_bool_cell(summary.maintenance_hold, "Yes", "No"),
        ),
        (
            "Compliance hold".to_string(),
            asset_bool_cell(summary.compliance_hold, "Yes", "No"),
        ),
        (
            "Dispatch hold".to_string(),
            asset_bool_cell(summary.dispatch_hold, "Yes", "No"),
        ),
        (
            "Current load".to_string(),
            asset_cell(summary.current_load.clone()),
        ),
        (
            "Documents".to_string(),
            asset_cell(summary.documents.clone()),
        ),
        ("Notes".to_string(), asset_cell(summary.notes.clone())),
        (
            "Updated".to_string(),
            asset_cell(summary.updated_at.clone()),
        ),
    ]
}

fn asset_i32_cell(value: Option<i32>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "-".to_string())
}

fn asset_assignment_load_href(assignment: &AssetAssignmentRow) -> Option<String> {
    if assignment
        .load_href
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        return assignment.load_href.clone();
    }

    assignment
        .load_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|load_id| format!("/loads?selected_id={}", urlencoding::encode(load_id)))
}

fn asset_assignment_tracking_href(assignment: &AssetAssignmentRow) -> Option<String> {
    if assignment
        .tracking_href
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        return assignment.tracking_href.clone();
    }

    assignment
        .load_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|load_id| format!("/tracking?load={}", urlencoding::encode(load_id)))
        .or_else(|| {
            (!assignment.asset_id.trim().is_empty()).then(|| {
                format!(
                    "/tracking?asset={}",
                    urlencoding::encode(assignment.asset_id.trim())
                )
            })
        })
}

fn asset_cell(value: Option<String>) -> String {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn asset_bool_cell(value: Option<bool>, yes: &str, no: &str) -> String {
    match value {
        Some(true) => yes.to_string(),
        Some(false) => no.to_string(),
        None => "-".to_string(),
    }
}

fn asset_hold_cell(asset: &AssetRow) -> String {
    let mut holds = Vec::new();
    if asset.maintenance_hold.unwrap_or(false) {
        holds.push("Maintenance");
    }
    if asset.compliance_hold.unwrap_or(false) {
        holds.push("Compliance");
    }
    if asset.dispatch_hold.unwrap_or(false) {
        holds.push("Dispatch");
    }
    if holds.is_empty() {
        "-".to_string()
    } else {
        holds.join(", ")
    }
}

fn asset_directory_cells(asset: &AssetRow) -> Vec<String> {
    vec![
        asset.unit_number.clone(),
        asset_cell(asset.asset_type.clone()),
        asset_cell(asset.status.clone()),
        asset_cell(asset.current_location.clone()),
        asset_cell(asset.assigned_driver.clone()),
        asset_cell(asset.assigned_carrier.clone()),
        asset_cell(asset.terminal.clone()),
        asset_cell(asset.home_base.clone()),
        asset_cell(asset.yard.clone()),
        asset_cell(asset.operating_region.clone()),
        asset_bool_cell(asset.available_now, "Now", "No"),
        asset_cell(asset.available_after.clone()),
        asset_cell(asset.current_load.clone()),
        asset_cell(asset.next_planned_load.clone()),
        asset_hold_cell(asset),
        asset_cell(asset.location_confidence.clone()),
        asset_cell(asset.equipment_type.clone()),
        asset_cell(asset.vin_or_serial.clone()),
        asset_cell(asset.plate.clone()),
        asset_cell(asset.compliance_flags.clone()),
        asset_cell(asset.maintenance_due.clone()),
        asset_cell(asset.last_inspection.clone()),
        asset_cell(asset.last_movement.clone()),
        asset_cell(asset.owner.clone()),
        asset_cell(asset.risk_flags.clone()),
        asset_cell(asset.setup_blockers.clone()),
    ]
}

fn asset_selected_href(asset: &AssetRow) -> String {
    format!(
        "/assets?selected_id={}",
        urlencoding::encode(asset.id.as_str())
    )
}

fn selected_asset_row(rows: &[AssetRow], selected_id: &str) -> Option<AssetRow> {
    rows.iter()
        .find(|asset| asset.id == selected_id)
        .cloned()
        .or_else(|| rows.first().cloned())
}

fn asset_profile_rows(asset: &AssetRow, permissions: &[String]) -> Vec<(String, String)> {
    let can_view_sensitive = asset_has_permission(permissions, "assets.sensitive")
        || asset_has_permission(permissions, "assets.admin")
        || asset_has_permission(permissions, "search.admin");
    let sensitive = |value: Option<String>| {
        if can_view_sensitive {
            asset_cell(value)
        } else {
            "Restricted".to_string()
        }
    };

    vec![
        ("Unit".to_string(), asset.unit_number.clone()),
        (
            "VIN / Serial".to_string(),
            asset_cell(asset.vin_or_serial.clone()),
        ),
        ("Plate".to_string(), asset_cell(asset.plate.clone())),
        (
            "Plate state".to_string(),
            asset_cell(asset.plate_state.clone()),
        ),
        ("Make".to_string(), asset_cell(asset.make.clone())),
        ("Model".to_string(), asset_cell(asset.model.clone())),
        ("Year".to_string(), asset_cell(asset.year.clone())),
        ("Type".to_string(), asset_cell(asset.asset_type.clone())),
        (
            "Equipment class".to_string(),
            asset_cell(asset.equipment_class.clone()),
        ),
        (
            "Dimensions".to_string(),
            asset_cell(asset.dimensions.clone()),
        ),
        (
            "Weight capacity".to_string(),
            asset_cell(asset.weight_capacity.clone()),
        ),
        (
            "Capabilities".to_string(),
            asset_cell(asset.capabilities.clone()),
        ),
        (
            "Ownership type".to_string(),
            asset_cell(asset.ownership_type.clone()),
        ),
        ("Owner".to_string(), asset_cell(asset.owner.clone())),
        ("Lessor".to_string(), sensitive(asset.lessor.clone())),
        (
            "Lease start".to_string(),
            asset_cell(asset.lease_start.clone()),
        ),
        ("Lease end".to_string(), asset_cell(asset.lease_end.clone())),
        ("Terminal".to_string(), asset_cell(asset.terminal.clone())),
        ("Home base".to_string(), asset_cell(asset.home_base.clone())),
        ("Yard".to_string(), asset_cell(asset.yard.clone())),
        (
            "Operating region".to_string(),
            asset_cell(asset.operating_region.clone()),
        ),
        (
            "Available now".to_string(),
            asset_bool_cell(asset.available_now, "Yes", "No"),
        ),
        (
            "Available after".to_string(),
            asset_cell(asset.available_after.clone()),
        ),
        ("Status".to_string(), asset_cell(asset.status.clone())),
        (
            "Current load".to_string(),
            asset_cell(asset.current_load.clone()),
        ),
        (
            "Next planned load".to_string(),
            asset_cell(asset.next_planned_load.clone()),
        ),
        ("Availability holds".to_string(), asset_hold_cell(asset)),
        (
            "Out-of-service reason".to_string(),
            asset_cell(asset.out_of_service_reason.clone()),
        ),
        (
            "Location confidence".to_string(),
            asset_cell(asset.location_confidence.clone()),
        ),
        (
            "Last known location".to_string(),
            asset_cell(asset.last_known_location.clone()),
        ),
        (
            "Current location".to_string(),
            asset_cell(asset.current_location.clone()),
        ),
        (
            "Ownership notes".to_string(),
            asset_cell(asset.ownership_notes.clone()),
        ),
        (
            "Ownership cost".to_string(),
            sensitive(asset.ownership_cost.clone()),
        ),
        (
            "Setup blockers".to_string(),
            asset_cell(asset.setup_blockers.clone()),
        ),
    ]
}

fn asset_profile_links(asset: &AssetRow, permissions: &[String]) -> Vec<(String, String)> {
    let id = urlencoding::encode(asset.id.as_str()).to_string();
    let mut links = vec![
        ("Loads".to_string(), format!("/loads?asset={id}")),
        (
            "Setup".to_string(),
            format!("/assets/{id}/setup-completeness"),
        ),
    ];
    if asset_can_document(permissions) {
        links.push(("Documents".to_string(), format!("/documents?asset={id}")));
    }
    if asset_can_maintenance(permissions) {
        links.push((
            "Maintenance".to_string(),
            format!("/assets/{id}/maintenance"),
        ));
    }
    if asset_can_compliance(permissions) {
        links.push(("Compliance".to_string(), format!("/assets/{id}/compliance")));
    }
    if asset_can_telematics(permissions) {
        links.push(("Tracking".to_string(), format!("/tracking?asset={id}")));
    }
    if asset_can_assign(permissions) {
        links.push((
            "Assignments".to_string(),
            format!("/assets/{id}/assignments"),
        ));
    }
    if asset_can_admin(permissions) {
        links.push(("Audit".to_string(), format!("/assets/{id}/audit")));
    }
    links
}

fn asset_has_permission(permissions: &[String], permission: &str) -> bool {
    permissions
        .iter()
        .any(|candidate| candidate.trim().eq_ignore_ascii_case(permission))
}

fn asset_has_any_permission(permissions: &[String], permission: &str, aliases: &[&str]) -> bool {
    asset_can_admin(permissions)
        || asset_has_permission(permissions, permission)
        || aliases
            .iter()
            .any(|alias| asset_has_permission(permissions, alias))
}

fn asset_can_admin(permissions: &[String]) -> bool {
    asset_has_permission(permissions, "assets.admin")
        || asset_has_permission(permissions, "search.admin")
}

fn asset_can_create(permissions: &[String]) -> bool {
    asset_has_any_permission(permissions, "assets.create", &["search.network"])
}

fn asset_can_export(permissions: &[String]) -> bool {
    asset_has_any_permission(permissions, "assets.export", &["search.network"])
}

fn asset_can_assign(permissions: &[String]) -> bool {
    asset_has_any_permission(permissions, "assets.assign", &["search.network"])
}

fn asset_can_maintenance(permissions: &[String]) -> bool {
    asset_has_any_permission(permissions, "assets.maintenance", &["search.network"])
}

fn asset_can_compliance(permissions: &[String]) -> bool {
    asset_has_any_permission(permissions, "assets.compliance", &["search.network"])
}

fn asset_can_document(permissions: &[String]) -> bool {
    asset_has_any_permission(
        permissions,
        "assets.document",
        &["search.documents", "search.network"],
    )
}

fn asset_can_telematics(permissions: &[String]) -> bool {
    asset_has_any_permission(permissions, "assets.telematics", &["search.network"])
}

fn asset_list_route() -> &'static str {
    ASSET_LIST_ROUTE
}

fn asset_create_route() -> &'static str {
    "/api/assets"
}

fn asset_create_mode_url() -> &'static str {
    "/assets?mode=create"
}

fn asset_create_success_url(asset_id: &str) -> String {
    let asset_id = asset_id.trim();
    if asset_id.is_empty() {
        "/assets".to_string()
    } else {
        format!("/assets?selected_id={}", urlencoding::encode(asset_id))
    }
}

fn asset_export_route(filters: &AssetFilters) -> String {
    let mut export_filters = filters.clone();
    if export_filters.limit == 0 {
        export_filters.limit = 25;
    }
    asset_filtered_list_route(&export_filters).replacen("/api/assets?", "/api/assets/export?", 1)
}

fn asset_create_validation_error(draft: &AssetCreateDraft) -> Option<String> {
    if draft.unit_number.trim().is_empty() {
        return Some("Unit number is required.".to_string());
    }
    if draft.asset_type.trim().is_empty() {
        return Some("Asset type is required.".to_string());
    }
    if draft.status.trim().is_empty() {
        return Some("Status is required.".to_string());
    }
    if draft.ownership_type.trim().is_empty() {
        return Some("Ownership type is required.".to_string());
    }
    if draft.equipment_class.trim().is_empty() {
        return Some("Equipment class is required.".to_string());
    }
    if draft.terminal.trim().is_empty() && draft.owner.trim().is_empty() {
        return Some("Terminal or owner is required.".to_string());
    }

    None
}

fn asset_create_flag(draft: &AssetCreateDraft, key: &str) -> bool {
    match key {
        "available_now" => draft.available_now,
        "maintenance_hold" => draft.maintenance_hold,
        "compliance_hold" => draft.compliance_hold,
        "dispatch_hold" => draft.dispatch_hold,
        _ => false,
    }
}

fn asset_set_create_flag(draft: &mut AssetCreateDraft, key: &str, value: bool) {
    match key {
        "available_now" => draft.available_now = value,
        "maintenance_hold" => draft.maintenance_hold = value,
        "compliance_hold" => draft.compliance_hold = value,
        "dispatch_hold" => draft.dispatch_hold = value,
        _ => {}
    }
}

fn asset_filtered_list_route(filters: &AssetFilters) -> String {
    let mut params = Vec::new();
    asset_push_param(&mut params, "limit", &filters.limit.to_string());
    if filters.cursor > 0 {
        asset_push_param(&mut params, "cursor", &filters.cursor.to_string());
    }
    if filters.sort != "unit_number_asc" {
        asset_push_param(&mut params, "sort", &filters.sort);
    }
    asset_push_param(&mut params, "asset_type", &filters.asset_type);
    asset_push_param(&mut params, "status", &filters.status);
    asset_push_param(&mut params, "equipment_type", &filters.equipment_type);
    asset_push_param(&mut params, "terminal", &filters.terminal);
    asset_push_param(&mut params, "operating_region", &filters.operating_region);
    asset_push_param(&mut params, "assigned_state", &filters.assigned_state);
    asset_push_param(&mut params, "maintenance_due", &filters.maintenance_due);
    asset_push_bool_param(
        &mut params,
        "expired_compliance",
        filters.expired_compliance,
    );
    asset_push_bool_param(&mut params, "reefer_capable", filters.reefer_capable);
    asset_push_bool_param(&mut params, "hazmat_capable", filters.hazmat_capable);
    asset_push_bool_param(&mut params, "available_now", filters.available_now);
    asset_push_bool_param(&mut params, "maintenance_hold", filters.maintenance_hold);
    asset_push_bool_param(&mut params, "compliance_hold", filters.compliance_hold);
    asset_push_bool_param(&mut params, "dispatch_hold", filters.dispatch_hold);
    asset_push_param(
        &mut params,
        "location_confidence",
        &filters.location_confidence,
    );
    asset_push_bool_param(&mut params, "out_of_service", filters.out_of_service);
    asset_push_bool_param(&mut params, "retired", filters.retired);
    format!("/api/assets?{}", params.join("&"))
}

fn asset_filters_from_query(query: &str) -> AssetFilters {
    let value = |key: &str| asset_query_value(query, key);
    AssetFilters {
        asset_type: value("asset_type"),
        status: value("status"),
        equipment_type: value("equipment_type"),
        terminal: value("terminal"),
        operating_region: value("operating_region"),
        assigned_state: value("assigned_state"),
        maintenance_due: value("maintenance_due"),
        expired_compliance: asset_query_bool(query, "expired_compliance"),
        reefer_capable: asset_query_bool(query, "reefer_capable"),
        hazmat_capable: asset_query_bool(query, "hazmat_capable"),
        available_now: asset_query_bool(query, "available_now"),
        maintenance_hold: asset_query_bool(query, "maintenance_hold"),
        compliance_hold: asset_query_bool(query, "compliance_hold"),
        dispatch_hold: asset_query_bool(query, "dispatch_hold"),
        location_confidence: value("location_confidence"),
        out_of_service: asset_query_bool(query, "out_of_service"),
        retired: asset_query_bool(query, "retired"),
        selected_id: value("selected_id"),
        sort: asset_sort_key(&value("sort")),
        limit: asset_bounded_limit(&value("limit")),
        cursor: asset_bounded_cursor(&value("cursor")),
    }
}

fn asset_filter_url_with(query: &str, key: &str, value: &str) -> String {
    let mut filters = asset_filters_from_query(query);
    match key {
        "asset_type" => filters.asset_type = value.trim().to_string(),
        "status" => filters.status = value.trim().to_string(),
        "equipment_type" => filters.equipment_type = value.trim().to_string(),
        "terminal" => filters.terminal = value.trim().to_string(),
        "operating_region" => filters.operating_region = value.trim().to_string(),
        "assigned_state" => filters.assigned_state = value.trim().to_string(),
        "maintenance_due" => filters.maintenance_due = value.trim().to_string(),
        "expired_compliance" => filters.expired_compliance = asset_bool_value(value),
        "reefer_capable" => filters.reefer_capable = asset_bool_value(value),
        "hazmat_capable" => filters.hazmat_capable = asset_bool_value(value),
        "available_now" => filters.available_now = asset_bool_value(value),
        "maintenance_hold" => filters.maintenance_hold = asset_bool_value(value),
        "compliance_hold" => filters.compliance_hold = asset_bool_value(value),
        "dispatch_hold" => filters.dispatch_hold = asset_bool_value(value),
        "location_confidence" => filters.location_confidence = value.trim().to_string(),
        "out_of_service" => filters.out_of_service = asset_bool_value(value),
        "retired" => filters.retired = asset_bool_value(value),
        "selected_id" => filters.selected_id = value.trim().to_string(),
        "sort" => {
            filters.sort = asset_sort_key(value);
            filters.cursor = 0;
        }
        "limit" => {
            filters.limit = asset_bounded_limit(value);
            filters.cursor = 0;
        }
        "cursor" => filters.cursor = asset_bounded_cursor(value),
        _ => {}
    }
    if key != "cursor" && key != "selected_id" {
        filters.cursor = 0;
    }
    asset_browser_url(&filters)
}

fn asset_pagination_url(query: &str, cursor: usize) -> String {
    let mut filters = asset_filters_from_query(query);
    filters.cursor = asset_bounded_cursor(&cursor.to_string());
    asset_browser_url(&filters)
}

fn asset_filters_clear_url(query: &str) -> String {
    let selected_id = asset_filters_from_query(query).selected_id;
    let filters = AssetFilters {
        selected_id,
        ..AssetFilters::default()
    };
    asset_browser_url(&filters)
}

fn asset_browser_url(filters: &AssetFilters) -> String {
    let mut params = Vec::new();
    asset_push_param(&mut params, "asset_type", &filters.asset_type);
    asset_push_param(&mut params, "status", &filters.status);
    asset_push_param(&mut params, "equipment_type", &filters.equipment_type);
    asset_push_param(&mut params, "terminal", &filters.terminal);
    asset_push_param(&mut params, "operating_region", &filters.operating_region);
    asset_push_param(&mut params, "assigned_state", &filters.assigned_state);
    asset_push_param(&mut params, "maintenance_due", &filters.maintenance_due);
    asset_push_bool_param(
        &mut params,
        "expired_compliance",
        filters.expired_compliance,
    );
    asset_push_bool_param(&mut params, "reefer_capable", filters.reefer_capable);
    asset_push_bool_param(&mut params, "hazmat_capable", filters.hazmat_capable);
    asset_push_bool_param(&mut params, "available_now", filters.available_now);
    asset_push_bool_param(&mut params, "maintenance_hold", filters.maintenance_hold);
    asset_push_bool_param(&mut params, "compliance_hold", filters.compliance_hold);
    asset_push_bool_param(&mut params, "dispatch_hold", filters.dispatch_hold);
    asset_push_param(
        &mut params,
        "location_confidence",
        &filters.location_confidence,
    );
    asset_push_bool_param(&mut params, "out_of_service", filters.out_of_service);
    asset_push_bool_param(&mut params, "retired", filters.retired);
    if !filters.sort.is_empty() && filters.sort != "unit_number_asc" {
        asset_push_param(&mut params, "sort", &filters.sort);
    }
    if filters.limit != 0 && filters.limit != 25 {
        asset_push_param(&mut params, "limit", &filters.limit.to_string());
    }
    if filters.cursor != 0 {
        asset_push_param(&mut params, "cursor", &filters.cursor.to_string());
    }
    asset_push_param(&mut params, "selected_id", &filters.selected_id);
    if params.is_empty() {
        "/assets".to_string()
    } else {
        format!("/assets?{}", params.join("&"))
    }
}

fn asset_filter_flag(filters: &AssetFilters, key: &str) -> bool {
    match key {
        "expired_compliance" => filters.expired_compliance,
        "reefer_capable" => filters.reefer_capable,
        "hazmat_capable" => filters.hazmat_capable,
        "available_now" => filters.available_now,
        "maintenance_hold" => filters.maintenance_hold,
        "compliance_hold" => filters.compliance_hold,
        "dispatch_hold" => filters.dispatch_hold,
        "out_of_service" => filters.out_of_service,
        "retired" => filters.retired,
        _ => false,
    }
}

fn asset_push_param(params: &mut Vec<String>, key: &str, value: &str) {
    let value = value.trim();
    if !value.is_empty() {
        params.push(format!("{key}={}", urlencoding::encode(value)));
    }
}

fn asset_push_bool_param(params: &mut Vec<String>, key: &str, value: bool) {
    if value {
        params.push(format!("{key}=true"));
    }
}

fn asset_query_value(query: &str, key: &str) -> String {
    query
        .trim_start_matches('?')
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find_map(|(pair_key, pair_value)| {
            (pair_key == key).then(|| {
                urlencoding::decode(pair_value)
                    .map(|value| value.trim().to_string())
                    .unwrap_or_default()
            })
        })
        .unwrap_or_default()
}

fn asset_query_bool(query: &str, key: &str) -> bool {
    asset_bool_value(&asset_query_value(query, key))
}

fn asset_bool_value(value: &str) -> bool {
    matches!(value.trim(), "true" | "1" | "yes" | "on")
}

fn asset_bounded_limit(value: &str) -> usize {
    value
        .trim()
        .parse::<usize>()
        .ok()
        .map(|limit| limit.clamp(1, 100))
        .unwrap_or(25)
}

fn asset_bounded_cursor(value: &str) -> usize {
    value
        .trim()
        .parse::<usize>()
        .ok()
        .map(|cursor| cursor.min(10_000))
        .unwrap_or_default()
}

fn asset_sort_key(value: &str) -> String {
    match value.trim() {
        "unit_number_asc"
        | "unit_number_desc"
        | "status_asc"
        | "status_desc"
        | "asset_type_asc"
        | "asset_type_desc"
        | "terminal_asc"
        | "terminal_desc"
        | "maintenance_due_asc"
        | "maintenance_due_desc"
        | "inspection_date_asc"
        | "inspection_date_desc"
        | "last_movement_asc"
        | "last_movement_desc"
        | "owner_asc"
        | "owner_desc"
        | "updated_asc"
        | "updated_desc" => value.trim().to_string(),
        _ => "unit_number_asc".to_string(),
    }
}

fn asset_visible_rows(rows: &[AssetRow], filters: &AssetFilters) -> Vec<AssetRow> {
    let mut rows = rows.to_vec();
    rows.sort_by(|left, right| {
        let ordering = match filters.sort.as_str() {
            "unit_number_asc" | "unit_number_desc" => left.unit_number.cmp(&right.unit_number),
            "status_asc" | "status_desc" => {
                asset_sort_value(&left.status).cmp(&asset_sort_value(&right.status))
            }
            "asset_type_asc" | "asset_type_desc" => {
                asset_sort_value(&left.asset_type).cmp(&asset_sort_value(&right.asset_type))
            }
            "terminal_asc" | "terminal_desc" => {
                asset_sort_value(&left.terminal).cmp(&asset_sort_value(&right.terminal))
            }
            "maintenance_due_asc" | "maintenance_due_desc" => {
                asset_sort_value(&left.maintenance_due)
                    .cmp(&asset_sort_value(&right.maintenance_due))
            }
            "inspection_date_asc" | "inspection_date_desc" => {
                asset_sort_value(&left.last_inspection)
                    .cmp(&asset_sort_value(&right.last_inspection))
            }
            "last_movement_asc" | "last_movement_desc" => {
                asset_sort_value(&left.last_movement).cmp(&asset_sort_value(&right.last_movement))
            }
            "owner_asc" | "owner_desc" => {
                asset_sort_value(&left.owner).cmp(&asset_sort_value(&right.owner))
            }
            "updated_asc" | "updated_desc" => {
                asset_sort_value(&left.updated_at).cmp(&asset_sort_value(&right.updated_at))
            }
            _ => left.unit_number.cmp(&right.unit_number),
        };
        let ordering = if filters.sort.ends_with("_desc") {
            ordering.reverse()
        } else {
            ordering
        };
        ordering.then_with(|| left.id.cmp(&right.id))
    });

    rows.into_iter()
        .skip(filters.cursor)
        .take(filters.limit)
        .collect()
}

fn asset_sort_value(value: &Option<String>) -> String {
    value
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_ascii_lowercase()
}

fn event_target_checked(event: &ev::Event) -> bool {
    event_target::<web_sys::HtmlInputElement>(event).checked()
}

fn asset_shell_state_label(state: &AssetShellState) -> String {
    match state {
        AssetShellState::Loading => "Loading assets".to_string(),
        AssetShellState::Empty => "No assets returned.".to_string(),
        AssetShellState::Ready => "Assets ready".to_string(),
        AssetShellState::Error(message) => message.clone(),
        AssetShellState::PermissionDenied => "Permission denied".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assets_shell_uses_real_route_and_no_demo_empty_copy() {
        let source = include_str!("assets.rs");
        let implementation = source
            .split("#[cfg(test)]")
            .next()
            .unwrap_or(source)
            .to_lowercase();

        assert_eq!(asset_list_route(), "/api/assets?limit=25");
        assert!(source.contains("No assets returned."));
        assert!(!implementation.contains("demo asset"));
        assert!(!implementation.contains("placeholder asset"));
    }

    #[test]
    fn assets_shell_covers_required_states() {
        assert_eq!(
            asset_shell_state_label(&AssetShellState::Loading),
            "Loading assets"
        );
        assert_eq!(
            asset_shell_state_label(&AssetShellState::Empty),
            "No assets returned."
        );
        assert_eq!(
            asset_shell_state_label(&AssetShellState::PermissionDenied),
            "Permission denied"
        );
        assert_eq!(
            asset_shell_state_label(&AssetShellState::Error("Assets unavailable".to_string())),
            "Assets unavailable"
        );
        assert_eq!(
            asset_shell_state_label(&AssetShellState::Ready),
            "Assets ready"
        );
    }

    #[test]
    fn asset_cell_uses_blank_dash_for_missing_production_data() {
        assert_eq!(asset_cell(None), "-");
        assert_eq!(asset_cell(Some(" ".to_string())), "-");
        assert_eq!(asset_cell(Some("available".to_string())), "available");
    }

    #[test]
    fn asset_directory_row_maps_required_table_fields() {
        let row = AssetRow {
            id: "asset 1".to_string(),
            unit_number: "TRK-100".to_string(),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            current_location: Some("Dallas, TX".to_string()),
            assigned_driver: Some("R. Driver".to_string()),
            assigned_carrier: Some("Blue Line".to_string()),
            terminal: Some("DFW".to_string()),
            home_base: Some("Dallas North".to_string()),
            yard: Some("Yard A".to_string()),
            operating_region: Some("South".to_string()),
            current_load: Some("LD-42".to_string()),
            next_planned_load: Some("LD-84".to_string()),
            available_now: Some(false),
            available_after: Some("2026-06-06T08:00:00Z".to_string()),
            out_of_service_reason: Some("PM hold".to_string()),
            maintenance_hold: Some(true),
            compliance_hold: Some(false),
            dispatch_hold: Some(true),
            location_confidence: Some("gps".to_string()),
            last_known_location: Some("Dallas, TX".to_string()),
            equipment_type: Some("53 dry van".to_string()),
            vin_or_serial: Some("1FUJGLDR1CLBU0001".to_string()),
            plate: Some("TX-12345".to_string()),
            compliance_flags: Some("IFTA due".to_string()),
            maintenance_due: Some("2026-06-15".to_string()),
            last_inspection: Some("2026-05-01".to_string()),
            last_movement: Some("2026-05-28".to_string()),
            owner: Some("Saber Fleet".to_string()),
            risk_flags: Some("maintenance due".to_string()),
            setup_blockers: Some("Registration document missing".to_string()),
            updated_at: None,
            plate_state: None,
            make: None,
            model: None,
            year: None,
            equipment_class: None,
            dimensions: None,
            weight_capacity: None,
            capabilities: None,
            ownership_type: None,
            lease_start: None,
            lease_end: None,
            lessor: None,
            ownership_notes: None,
            ownership_cost: None,
        };

        assert_eq!(
            asset_directory_cells(&row),
            vec![
                "TRK-100",
                "tractor",
                "available",
                "Dallas, TX",
                "R. Driver",
                "Blue Line",
                "DFW",
                "Dallas North",
                "Yard A",
                "South",
                "No",
                "2026-06-06T08:00:00Z",
                "LD-42",
                "LD-84",
                "Maintenance, Dispatch",
                "gps",
                "53 dry van",
                "1FUJGLDR1CLBU0001",
                "TX-12345",
                "IFTA due",
                "2026-06-15",
                "2026-05-01",
                "2026-05-28",
                "Saber Fleet",
                "maintenance due",
                "Registration document missing",
            ]
        );
        assert_eq!(asset_selected_href(&row), "/assets?selected_id=asset%201");
    }

    #[test]
    fn asset_filters_persist_in_url_and_clear_individually() {
        let query = "asset_type=tractor&status=available&equipment_type=53%20dry%20van&terminal=DFW&operating_region=South&assigned_state=assigned&maintenance_due=due&expired_compliance=true&reefer_capable=true&hazmat_capable=true&available_now=true&maintenance_hold=true&compliance_hold=true&dispatch_hold=true&location_confidence=gps&out_of_service=true&retired=true&selected_id=asset-1";
        let filters = asset_filters_from_query(query);

        assert_eq!(filters.asset_type, "tractor");
        assert_eq!(filters.status, "available");
        assert_eq!(filters.equipment_type, "53 dry van");
        assert_eq!(filters.terminal, "DFW");
        assert_eq!(filters.operating_region, "South");
        assert_eq!(filters.assigned_state, "assigned");
        assert_eq!(filters.maintenance_due, "due");
        assert!(filters.expired_compliance);
        assert!(filters.reefer_capable);
        assert!(filters.hazmat_capable);
        assert!(filters.available_now);
        assert!(filters.maintenance_hold);
        assert!(filters.compliance_hold);
        assert!(filters.dispatch_hold);
        assert_eq!(filters.location_confidence, "gps");
        assert!(filters.out_of_service);
        assert!(filters.retired);
        assert_eq!(filters.selected_id, "asset-1");

        assert_eq!(
            asset_filter_url_with(query, "status", ""),
            "/assets?asset_type=tractor&equipment_type=53%20dry%20van&terminal=DFW&operating_region=South&assigned_state=assigned&maintenance_due=due&expired_compliance=true&reefer_capable=true&hazmat_capable=true&available_now=true&maintenance_hold=true&compliance_hold=true&dispatch_hold=true&location_confidence=gps&out_of_service=true&retired=true&selected_id=asset-1"
        );
        assert_eq!(
            asset_filter_url_with(query, "reefer_capable", ""),
            "/assets?asset_type=tractor&status=available&equipment_type=53%20dry%20van&terminal=DFW&operating_region=South&assigned_state=assigned&maintenance_due=due&expired_compliance=true&hazmat_capable=true&available_now=true&maintenance_hold=true&compliance_hold=true&dispatch_hold=true&location_confidence=gps&out_of_service=true&retired=true&selected_id=asset-1"
        );
        assert_eq!(
            asset_filters_clear_url(query),
            "/assets?selected_id=asset-1"
        );
    }

    #[test]
    fn asset_filtered_list_route_forwards_supported_filters() {
        let filters = asset_filters_from_query(
            "asset_type=trailer&status=maintenance&equipment_type=reefer&terminal=LAX&operating_region=West&assigned_state=unassigned&maintenance_due=overdue&expired_compliance=true&available_now=true&maintenance_hold=true&location_confidence=manual",
        );

        assert_eq!(
            asset_filtered_list_route(&filters),
            "/api/assets?limit=25&asset_type=trailer&status=maintenance&equipment_type=reefer&terminal=LAX&operating_region=West&assigned_state=unassigned&maintenance_due=overdue&expired_compliance=true&available_now=true&maintenance_hold=true&location_confidence=manual"
        );
    }

    #[test]
    fn asset_sort_and_pagination_state_is_bounded_and_preserves_selection() {
        let filters = asset_filters_from_query(
            "sort=maintenance_due_desc&limit=999&cursor=12050&selected_id=asset-9",
        );

        assert_eq!(filters.sort, "maintenance_due_desc");
        assert_eq!(filters.limit, 100);
        assert_eq!(filters.cursor, 10_000);
        assert_eq!(filters.selected_id, "asset-9");
        assert_eq!(
            asset_pagination_url(
                "sort=owner_asc&limit=50&cursor=100&selected_id=asset-9",
                150
            ),
            "/assets?sort=owner_asc&limit=50&cursor=150&selected_id=asset-9"
        );
        assert_eq!(
            asset_filter_url_with(
                "sort=owner_asc&limit=50&cursor=100&selected_id=asset-9",
                "sort",
                "updated_desc"
            ),
            "/assets?sort=updated_desc&limit=50&selected_id=asset-9"
        );
    }

    #[test]
    fn asset_visible_rows_sort_and_page_stably() {
        let rows = vec![
            AssetRow {
                id: "asset-a".to_string(),
                unit_number: "A-100".to_string(),
                asset_type: Some("trailer".to_string()),
                status: Some("available".to_string()),
                current_location: None,
                assigned_driver: None,
                assigned_carrier: None,
                terminal: Some("DFW".to_string()),
                home_base: None,
                yard: None,
                operating_region: None,
                current_load: None,
                next_planned_load: None,
                available_now: Some(true),
                available_after: None,
                out_of_service_reason: None,
                maintenance_hold: Some(false),
                compliance_hold: Some(false),
                dispatch_hold: Some(false),
                location_confidence: None,
                last_known_location: None,
                equipment_type: None,
                vin_or_serial: None,
                plate: None,
                compliance_flags: None,
                maintenance_due: Some("2026-06-15".to_string()),
                last_inspection: Some("2026-05-01".to_string()),
                last_movement: Some("2026-05-28".to_string()),
                owner: Some("Zeta".to_string()),
                risk_flags: None,
                setup_blockers: None,
                updated_at: Some("2026-05-27T12:00:00Z".to_string()),
                plate_state: None,
                make: None,
                model: None,
                year: None,
                equipment_class: None,
                dimensions: None,
                weight_capacity: None,
                capabilities: None,
                ownership_type: None,
                lease_start: None,
                lease_end: None,
                lessor: None,
                ownership_notes: None,
                ownership_cost: None,
            },
            AssetRow {
                id: "asset-b".to_string(),
                unit_number: "B-200".to_string(),
                asset_type: Some("tractor".to_string()),
                status: Some("maintenance".to_string()),
                current_location: None,
                assigned_driver: None,
                assigned_carrier: None,
                terminal: Some("LAX".to_string()),
                home_base: None,
                yard: None,
                operating_region: None,
                current_load: None,
                next_planned_load: None,
                available_now: Some(false),
                available_after: Some("2026-06-08T09:00:00Z".to_string()),
                out_of_service_reason: Some("Inspection".to_string()),
                maintenance_hold: Some(true),
                compliance_hold: Some(false),
                dispatch_hold: Some(false),
                location_confidence: Some("manual".to_string()),
                last_known_location: Some("Los Angeles, CA".to_string()),
                equipment_type: None,
                vin_or_serial: None,
                plate: None,
                compliance_flags: None,
                maintenance_due: Some("2026-05-30".to_string()),
                last_inspection: Some("2026-05-20".to_string()),
                last_movement: Some("2026-05-29".to_string()),
                owner: Some("Alpha".to_string()),
                risk_flags: None,
                setup_blockers: None,
                updated_at: Some("2026-05-28T12:00:00Z".to_string()),
                plate_state: None,
                make: None,
                model: None,
                year: None,
                equipment_class: None,
                dimensions: None,
                weight_capacity: None,
                capabilities: None,
                ownership_type: None,
                lease_start: None,
                lease_end: None,
                lessor: None,
                ownership_notes: None,
                ownership_cost: None,
            },
        ];
        let filters = asset_filters_from_query("sort=maintenance_due_asc&limit=1&cursor=0");

        let visible = asset_visible_rows(&rows, &filters);
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].id, "asset-b");

        let filters = asset_filters_from_query("sort=owner_desc&limit=1&cursor=1");
        let visible = asset_visible_rows(&rows, &filters);
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].id, "asset-b");
    }

    #[test]
    fn asset_profile_rows_gate_sensitive_ownership_and_cost_fields() {
        let asset = asset_profile_test_row();
        let readonly = Vec::<String>::new();
        let sensitive = vec!["assets.sensitive".to_string()];

        let readonly_rows = asset_profile_rows(&asset, &readonly);
        assert!(readonly_rows.contains(&("Unit".to_string(), "TRK-100".to_string())));
        assert!(
            readonly_rows.contains(&("VIN / Serial".to_string(), "1FUJGLDR1CLBU0001".to_string()))
        );
        assert!(readonly_rows.contains(&("Plate state".to_string(), "TX".to_string())));
        assert!(readonly_rows.contains(&("Dimensions".to_string(), "53 x 102 x 110".to_string())));
        assert!(readonly_rows.contains(&("Weight capacity".to_string(), "45000 lb".to_string())));
        assert!(readonly_rows.contains(&("Ownership cost".to_string(), "Restricted".to_string())));
        assert!(readonly_rows.contains(&("Lessor".to_string(), "Restricted".to_string())));
        assert!(readonly_rows.contains(&("Home base".to_string(), "Dallas North".to_string())));
        assert!(readonly_rows.contains(&("Yard".to_string(), "Yard A".to_string())));
        assert!(readonly_rows.contains(&("Operating region".to_string(), "South".to_string())));
        assert!(readonly_rows.contains(&("Available now".to_string(), "No".to_string())));
        assert!(readonly_rows.contains(&("Next planned load".to_string(), "LD-84".to_string())));
        assert!(readonly_rows.contains(&(
            "Availability holds".to_string(),
            "Maintenance, Dispatch".to_string()
        )));
        assert!(readonly_rows.contains(&("Location confidence".to_string(), "gps".to_string())));
        assert!(
            readonly_rows.contains(&("Last known location".to_string(), "Dallas, TX".to_string()))
        );
        assert!(readonly_rows.contains(&(
            "Setup blockers".to_string(),
            "Registration document missing".to_string()
        )));

        let sensitive_rows = asset_profile_rows(&asset, &sensitive);
        assert!(sensitive_rows.contains(&("Ownership cost".to_string(), "$1,250/mo".to_string())));
        assert!(sensitive_rows.contains(&("Lessor".to_string(), "LeaseCo".to_string())));
    }

    #[test]
    fn asset_profile_links_cover_related_workflows() {
        let asset = asset_profile_test_row();
        let admin = vec!["assets.admin".to_string()];
        let read_only = vec!["assets.read".to_string()];

        assert_eq!(
            asset_profile_links(&asset, &admin),
            vec![
                ("Loads".to_string(), "/loads?asset=asset-100".to_string()),
                (
                    "Setup".to_string(),
                    "/assets/asset-100/setup-completeness".to_string()
                ),
                (
                    "Documents".to_string(),
                    "/documents?asset=asset-100".to_string()
                ),
                (
                    "Maintenance".to_string(),
                    "/assets/asset-100/maintenance".to_string()
                ),
                (
                    "Compliance".to_string(),
                    "/assets/asset-100/compliance".to_string()
                ),
                (
                    "Tracking".to_string(),
                    "/tracking?asset=asset-100".to_string()
                ),
                (
                    "Assignments".to_string(),
                    "/assets/asset-100/assignments".to_string()
                ),
                ("Audit".to_string(), "/assets/asset-100/audit".to_string()),
            ]
        );
        assert_eq!(
            asset_profile_links(&asset, &read_only),
            vec![
                ("Loads".to_string(), "/loads?asset=asset-100".to_string()),
                (
                    "Setup".to_string(),
                    "/assets/asset-100/setup-completeness".to_string()
                ),
            ]
        );
    }

    #[test]
    fn asset_frontend_controls_follow_session_permissions() {
        let create = vec!["assets.create".to_string()];
        let export = vec!["assets.export".to_string()];
        let legacy = vec!["search.network".to_string()];
        let none = Vec::<String>::new();
        let filters = AssetFilters {
            status: "available".to_string(),
            terminal: "DFW".to_string(),
            ..AssetFilters::default()
        };

        assert!(asset_can_create(&create));
        assert!(!asset_can_create(&export));
        assert!(asset_can_export(&export));
        assert!(!asset_can_export(&none));
        assert!(asset_can_create(&legacy));
        assert!(asset_can_export(&legacy));
        assert_eq!(
            asset_export_route(&filters),
            "/api/assets/export?limit=25&status=available&terminal=DFW"
        );
    }

    #[test]
    fn asset_assignment_history_routes_targets_and_links_are_stable() {
        let load_assignment = AssetAssignmentRow {
            id: "assign-1".to_string(),
            asset_id: "asset-100".to_string(),
            assignment_type: "load".to_string(),
            load_id: Some("LD-77".to_string()),
            status: Some("ended".to_string()),
            reason: Some("Delivered".to_string()),
            assigned_at: Some("2026-06-05T10:00:00Z".to_string()),
            ended_at: Some("2026-06-06T10:00:00Z".to_string()),
            created_by: Some("dispatch@saber.test".to_string()),
            ..Default::default()
        };
        let driver_assignment = AssetAssignmentRow {
            assignment_type: "driver".to_string(),
            driver: Some("R. Driver".to_string()),
            ..load_assignment.clone()
        };
        let api_link_assignment = AssetAssignmentRow {
            load_href: Some("/loads?selected_id=LD-API".to_string()),
            tracking_href: Some("/tracking?load=LD-API".to_string()),
            ..load_assignment.clone()
        };

        assert_eq!(
            asset_assignments_route(" asset 100 "),
            "/api/assets/asset%20100/assignments"
        );
        assert_eq!(asset_assignment_target(&load_assignment), "LD-77");
        assert_eq!(asset_assignment_target(&driver_assignment), "R. Driver");
        assert_eq!(
            asset_assignment_load_href(&load_assignment).as_deref(),
            Some("/loads?selected_id=LD-77")
        );
        assert_eq!(
            asset_assignment_tracking_href(&load_assignment).as_deref(),
            Some("/tracking?load=LD-77")
        );
        assert_eq!(
            asset_assignment_load_href(&api_link_assignment).as_deref(),
            Some("/loads?selected_id=LD-API")
        );
        assert_eq!(
            asset_assignment_tracking_href(&api_link_assignment).as_deref(),
            Some("/tracking?load=LD-API")
        );
    }

    #[test]
    fn asset_maintenance_summary_route_and_rows_cover_required_fields() {
        let summary = AssetMaintenanceSummaryRow {
            asset_id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            maintenance_status: Some("due".to_string()),
            pm_schedule: Some("Every 90 days".to_string()),
            next_service_due: Some("2026-06-15".to_string()),
            last_service_date: Some("2026-03-15".to_string()),
            mileage: Some(125_000),
            engine_hours: Some(4_200),
            open_issues: Some(2),
            repair_orders: Some("RO-77".to_string()),
            shop_vendor: Some("Dallas Fleet Shop".to_string()),
            estimated_return_to_service: Some("2026-06-17T12:00:00Z".to_string()),
            notes: Some("PM scheduled".to_string()),
            documents: Some("doc-1".to_string()),
            maintenance_due: Some(true),
            maintenance_overdue: Some(false),
            availability_status: Some("maintenance_hold".to_string()),
            available_now: Some(false),
            maintenance_hold: Some(true),
            compliance_hold: Some(false),
            dispatch_hold: Some(false),
            current_load: Some("LD-77".to_string()),
            updated_at: Some("2026-06-05T10:00:00Z".to_string()),
        };
        let rows = asset_maintenance_rows(&summary);

        assert_eq!(
            asset_maintenance_route(" asset 100 "),
            "/api/assets/asset%20100/maintenance"
        );
        for row in [
            ("Maintenance status".to_string(), "due".to_string()),
            ("PM schedule".to_string(), "Every 90 days".to_string()),
            ("Next service due".to_string(), "2026-06-15".to_string()),
            ("Last service date".to_string(), "2026-03-15".to_string()),
            ("Mileage".to_string(), "125000".to_string()),
            ("Engine hours".to_string(), "4200".to_string()),
            ("Open issues".to_string(), "2".to_string()),
            ("Shop / vendor".to_string(), "Dallas Fleet Shop".to_string()),
            ("Maintenance due".to_string(), "Yes".to_string()),
            ("Maintenance overdue".to_string(), "No".to_string()),
            ("Availability".to_string(), "maintenance_hold".to_string()),
            ("Current load".to_string(), "LD-77".to_string()),
            ("Documents".to_string(), "doc-1".to_string()),
        ] {
            assert!(rows.contains(&row), "missing maintenance row {row:?}");
        }
    }

    #[test]
    fn asset_create_workflow_uses_post_route_and_required_payload_contract() {
        let mut draft = AssetCreateDraft::default();

        assert_eq!(asset_create_route(), "/api/assets");
        assert_eq!(
            asset_create_validation_error(&draft),
            Some("Unit number is required.".to_string())
        );

        draft.unit_number = "TRK-200".to_string();
        draft.asset_type = "tractor".to_string();
        draft.status = "available".to_string();
        draft.ownership_type = "owned".to_string();
        draft.equipment_class = "Class 8".to_string();

        assert_eq!(
            asset_create_validation_error(&draft),
            Some("Terminal or owner is required.".to_string())
        );

        draft.terminal = "DFW".to_string();
        assert_eq!(asset_create_validation_error(&draft), None);
        assert!(asset_create_flag(&draft, "available_now"));
        asset_set_create_flag(&mut draft, "maintenance_hold", true);
        assert!(asset_create_flag(&draft, "maintenance_hold"));
        assert_eq!(asset_create_mode_url(), "/assets?mode=create");
    }

    #[test]
    fn asset_create_success_url_selects_created_asset_and_clears_create_mode() {
        assert_eq!(
            asset_create_success_url(" asset-200 "),
            "/assets?selected_id=asset-200"
        );
    }

    fn asset_profile_test_row() -> AssetRow {
        AssetRow {
            id: "asset-100".to_string(),
            unit_number: "TRK-100".to_string(),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            current_location: Some("Dallas, TX".to_string()),
            assigned_driver: Some("R. Driver".to_string()),
            assigned_carrier: Some("Blue Line".to_string()),
            terminal: Some("DFW".to_string()),
            home_base: Some("Dallas North".to_string()),
            yard: Some("Yard A".to_string()),
            operating_region: Some("South".to_string()),
            current_load: Some("LD-42".to_string()),
            next_planned_load: Some("LD-84".to_string()),
            available_now: Some(false),
            available_after: Some("2026-06-06T08:00:00Z".to_string()),
            out_of_service_reason: Some("PM hold".to_string()),
            maintenance_hold: Some(true),
            compliance_hold: Some(false),
            dispatch_hold: Some(true),
            location_confidence: Some("gps".to_string()),
            last_known_location: Some("Dallas, TX".to_string()),
            equipment_type: Some("53 dry van".to_string()),
            vin_or_serial: Some("1FUJGLDR1CLBU0001".to_string()),
            plate: Some("TX-12345".to_string()),
            compliance_flags: Some("IFTA due".to_string()),
            maintenance_due: Some("2026-06-15".to_string()),
            last_inspection: Some("2026-05-01".to_string()),
            last_movement: Some("2026-05-28".to_string()),
            owner: Some("Saber Fleet".to_string()),
            risk_flags: Some("maintenance due".to_string()),
            setup_blockers: Some("Registration document missing".to_string()),
            updated_at: Some("2026-05-28T12:00:00Z".to_string()),
            plate_state: Some("TX".to_string()),
            make: Some("Freightliner".to_string()),
            model: Some("Cascadia".to_string()),
            year: Some("2024".to_string()),
            equipment_class: Some("Class 8".to_string()),
            dimensions: Some("53 x 102 x 110".to_string()),
            weight_capacity: Some("45000 lb".to_string()),
            capabilities: Some("reefer hazmat".to_string()),
            ownership_type: Some("leased".to_string()),
            lease_start: Some("2026-01-01".to_string()),
            lease_end: Some("2026-12-31".to_string()),
            lessor: Some("LeaseCo".to_string()),
            ownership_notes: Some("Ready for dispatch".to_string()),
            ownership_cost: Some("$1,250/mo".to_string()),
        }
    }
}
