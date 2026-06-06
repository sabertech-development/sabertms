use gloo_net::http::Request;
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

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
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
#[derive(Clone, Debug, Deserialize)]
struct CarrierListResponse {
    #[serde(default)]
    carriers: Vec<CarrierRow>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct CarrierPerformanceResponse {
    performance: CarrierPerformanceSummary,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize, PartialEq)]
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
    check_calls_due: i64,
    check_calls_on_time: i64,
    gps_updates_due: i64,
    gps_updates_on_time: i64,
    eta_updates_due: i64,
    eta_updates_on_time: i64,
    customer_updates_due: i64,
    customer_updates_ready: i64,
    late_responses: i64,
    failed_contact_attempts: i64,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize, PartialEq)]
struct CarrierLanePerformanceSummary {
    lane: String,
    loads_completed: i64,
    on_time_delivery_rate: f64,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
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
    owner: String,
    flag: String,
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
        let _ = loading.try_set(true);
        let _ = permission_denied.try_set(false);
        let _ = error.try_set(None);
        let _ = carriers.try_set(Vec::new());

        let route = carrier_list_route_for_filters(&filters.get());

        spawn_local(async move {
            match Request::get(&route).send().await {
                Ok(response) if response.ok() => match response.json::<CarrierListResponse>().await
                {
                    Ok(body) => {
                        let _ = carriers.try_set(body.carriers);
                    }
                    Err(_) => {
                        let _ = error.try_set(Some("Carriers unavailable".to_string()));
                    }
                },
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    let _ = permission_denied.try_set(true);
                }
                Ok(_) => {
                    let _ = error.try_set(Some("Carriers unavailable".to_string()));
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
                            <button type="button">"Columns"</button>
                            <button
                                type="button"
                                disabled=move || !carrier_can_export(&permissions.get())
                                aria-disabled=move || (!carrier_can_export(&permissions.get())).to_string()
                            >
                                "Export"
                            </button>
                        </div>
                    </div>
                    <div class="filter-bar carrier-filter-bar" aria-label="Carrier filters">
                        <label>
                            <span>"Status"</span>
                            <select
                                prop:value=move || filters.get().status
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
                            <span>"Flag"</span>
                            <select
                                prop:value=move || filters.get().flag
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
                            <span>"Equipment"</span>
                            <input
                                type="search"
                                placeholder="Equipment"
                                prop:value=move || filters.get().equipment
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
                                disabled=move || filters.get().cursor == 0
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
                                disabled=move || carriers.get().len() < filters.get().limit
                                on:click={
                                    let navigate = navigate.clone();
                                    move |_| {
                                        let current = filters.get_untracked();
                                        navigate(&carrier_pagination_url(&current, carrier_next_cursor(&current)), Default::default());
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
    let detail = create_rw_signal(None::<CarrierDetail>);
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
                Ok(response) if response.ok() => match response.json::<CarrierDetail>().await {
                    Ok(record) => detail.set(Some(record)),
                    Err(_) => error.set(Some("Carrier unavailable".to_string())),
                },
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        error.set(Some(detail_error_message(status, "Carrier")));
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
                    <h1>{move || detail.get().map(|record| record.name).unwrap_or_else(|| "Carrier".to_string())}</h1>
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
                <a href="#">"Loads"</a>
                <a
                    href=move || carrier_permissioned_href("#", carrier_can_compliance(&permissions.get()))
                    aria-disabled=move || (!carrier_can_compliance(&permissions.get())).to_string()
                >
                    "Compliance"
                </a>
                <a
                    href=move || carrier_permissioned_href("#", carrier_can_contact(&permissions.get()))
                    aria-disabled=move || (!carrier_can_contact(&permissions.get())).to_string()
                >
                    "Contacts"
                </a>
                <a
                    href=move || carrier_permissioned_href("#", carrier_can_document(&permissions.get()))
                    aria-disabled=move || (!carrier_can_document(&permissions.get())).to_string()
                >
                    "Documents"
                </a>
            </nav>
            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>"Carrier Overview"</h2>
                    <div class="grid-tools">
                        <button type="button">"Refresh"</button>
                    </div>
                </div>
                {move || carrier_profile_panel(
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
                        error.set(Some(detail_error_message(status, "Carrier performance")));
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
        owner: carrier_query_value(query, "owner"),
        flag: carrier_query_value(query, "flag"),
        sort: carrier_sort_token(&carrier_query_value(query, "sort")),
        limit: carrier_page_limit(&carrier_query_value(query, "limit")),
        cursor: carrier_cursor(&carrier_query_value(query, "cursor")),
        selected_id: carrier_filter_text(&carrier_query_value(query, "selected_id")),
    }
}

fn carrier_filter_url_with(query: &str, key: &str, value: &str) -> String {
    let mut filters = carrier_filters_from_query_string(query);
    match key {
        "status" => filters.status = carrier_filter_token(value),
        "equipment" => filters.equipment = carrier_filter_text(value),
        "lane" => filters.lane = carrier_filter_text(value),
        "region" => filters.region = carrier_filter_text(value),
        "safety" => filters.safety = carrier_filter_token(value),
        "owner" => filters.owner = carrier_filter_text(value),
        "flag" => filters.flag = carrier_filter_token(value),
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
        "status" | "equipment" | "lane" | "region" | "safety" | "owner" | "flag" | "sort"
    ) {
        filters.cursor = 0;
    }
    carrier_filters_url(&filters)
}

fn carrier_filters_clear_url(query: &str) -> String {
    let mut filters = carrier_filters_from_query_string(query);
    filters.status.clear();
    filters.equipment.clear();
    filters.lane.clear();
    filters.region.clear();
    filters.safety.clear();
    filters.owner.clear();
    filters.flag.clear();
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
    carrier_push_query_param(&mut params, "owner", &filters.owner);
    carrier_push_query_param(&mut params, "flag", &filters.flag);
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
    carrier_matches_status(row, &filters.status)
        && (carrier_contains(row.equipment_types.as_deref(), &filters.equipment)
            || carrier_equipment_profile_contains(&row.equipment_profile, &filters.equipment)
            || carrier_contains(row.capacity_notes.as_deref(), &filters.equipment))
        && (carrier_contains(row.preferred_lanes.as_deref(), &filters.lane)
            || carrier_contains(row.recurring_capacity.as_deref(), &filters.lane)
            || carrier_contains(row.seasonal_capacity.as_deref(), &filters.lane))
        && (carrier_contains(row.preferred_lanes.as_deref(), &filters.region)
            || carrier_contains(row.preferred_regions.as_deref(), &filters.region))
        && carrier_contains(row.safety_state.as_deref(), &filters.safety)
        && carrier_contains(row.assigned_owner.as_deref(), &filters.owner)
        && carrier_matches_flag(row, &filters.flag)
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

fn compact_date(value: &str) -> String {
    value
        .split_once('.')
        .map(|(prefix, _)| prefix)
        .unwrap_or(value)
        .replace('T', " ")
        .replace('Z', "")
}

fn carrier_profile_panel(
    loading: bool,
    error: Option<String>,
    detail: Option<CarrierDetail>,
    permissions: Vec<String>,
) -> impl IntoView {
    if loading {
        view! { <div class="preview-message">"Loading"</div> }.into_view()
    } else if let Some(message) = error {
        view! { <div class="search-alert">{message}</div> }.into_view()
    } else if let Some(record) = detail {
        let rows = carrier_profile_rows(&record, &permissions);
        let links = carrier_profile_links(&record);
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

    #[test]
    fn carrier_detail_error_message_handles_not_found() {
        assert_eq!(detail_error_message(404, "Carrier"), "Carrier not found");
        assert_eq!(detail_error_message(500, "Carrier"), "Carrier unavailable");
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
            "status=active&equipment=Reefer&lane=Atlanta+GA&region=Southeast&safety=satisfactory&owner=Ops&flag=preferred",
        );

        assert_eq!(filters.status, "active");
        assert_eq!(filters.equipment, "Reefer");
        assert_eq!(filters.lane, "Atlanta GA");
        assert_eq!(filters.region, "Southeast");
        assert_eq!(filters.safety, "satisfactory");
        assert_eq!(filters.owner, "Ops");
        assert_eq!(filters.flag, "preferred");
        assert_eq!(
            carrier_filter_url_with(
                "status=active&equipment=Reefer&lane=Atlanta+GA&region=Southeast&safety=satisfactory&owner=Ops&flag=preferred",
                "lane",
                "",
            ),
            "/carriers?status=active&equipment=Reefer&region=Southeast&safety=satisfactory&owner=Ops&flag=preferred"
        );
        assert_eq!(
            carrier_filters_clear_url("status=blocked&equipment=Flatbed&owner=Ops"),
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
            q: String::new(),
            status: "active".to_string(),
            equipment: "reefer".to_string(),
            lane: "atlanta".to_string(),
            region: "southeast".to_string(),
            safety: "satisfactory".to_string(),
            owner: "ops".to_string(),
            flag: "preferred".to_string(),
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
