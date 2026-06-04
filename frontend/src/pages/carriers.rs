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
    notes: Option<String>,
    risk_notes: Option<String>,
    audit_summary: Option<String>,
    tax_id: Option<String>,
    banking_profile: Option<String>,
    packet_state: Option<String>,
    onboarding_progress_percent: Option<i32>,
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
    let query_map_for_filters = query_map.clone();
    let filters = create_memo(move |_| {
        carrier_filters_from_query_string(&query_map_for_filters.get().to_query_string())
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
                <button class="primary-action" type="button">"New Carrier"</button>
            </header>

            <section class="feature-layout">
                <section class="work-area">
                    <nav class="queue-tabs" aria-label="Carrier sections">
                        {TABS.iter().enumerate().map(|(index, tab)| view! {
                            <button type="button" class:active=move || index == 0>{*tab}</button>
                        }).collect_view()}
                    </nav>
                    <div class="grid-header">
                        <h2>"Carrier Directory"</h2>
                        <div class="grid-tools">
                            <button type="button">"Columns"</button>
                            <button type="button">"Export"</button>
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
                <button class="primary-action" type="button">"Assign"</button>
            </header>
            <nav class="detail-subnav" aria-label="Carrier sections">
                <a class="active" href="#">"Overview"</a>
                <a href="#">"Loads"</a>
                <a href="#">"Compliance"</a>
                <a href="#">"Contacts"</a>
                <a href="#">"Documents"</a>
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
        optional_value(row.equipment_types.clone()),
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
        && carrier_contains(row.equipment_types.as_deref(), &filters.equipment)
        && carrier_contains(row.preferred_lanes.as_deref(), &filters.lane)
        && carrier_contains(row.preferred_lanes.as_deref(), &filters.region)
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
            "Onboarding".to_string(),
            carrier_onboarding_progress(record),
        ),
        (
            "Equipment".to_string(),
            optional_value(record.equipment_offered.clone()),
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
                "Van",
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
            notes: Some("Reviewed".to_string()),
            risk_notes: Some("Risk note".to_string()),
            audit_summary: Some("Updated by Ops".to_string()),
            tax_id: Some("12-3456789".to_string()),
            banking_profile: Some("ACH configured".to_string()),
            packet_state: Some("in_progress".to_string()),
            onboarding_progress_percent: Some(60),
        };

        let restricted = carrier_profile_rows(&record, &[]);
        assert!(restricted.contains(&("Legal name".to_string(), "Saber Carrier LLC".to_string())));
        assert!(restricted.contains(&("Remittance".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Tax".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Banking".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Risk notes".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Onboarding".to_string(), "In Progress 60%".to_string())));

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
            "Tasks".to_string(),
            "/tasks?related_type=carrier&related=carrier-123".to_string()
        )));
        assert!(links.contains(&(
            "Audit".to_string(),
            "/carriers/carrier-123/audit".to_string()
        )));
    }
}
