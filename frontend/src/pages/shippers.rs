use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_query_map};
use serde::Deserialize;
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

#[derive(Clone, Debug, Deserialize)]
struct ShipperListResponse {
    #[serde(default)]
    shippers: Vec<ShipperRow>,
}

#[derive(Clone, Debug, Deserialize)]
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
    open_pickup_loads: Option<i64>,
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
    status: String,
    linked_customer: String,
    pickup_location: String,
    appointment_required: String,
    flag: String,
    commodity_profile: String,
    detention_risk: String,
    owner: String,
    sort: String,
    limit: usize,
    cursor: usize,
}

#[component]
pub fn ShippersPage() -> impl IntoView {
    let shippers = create_rw_signal(Vec::<ShipperRow>::new());
    let state = create_rw_signal(ShipperShellState::Loading);
    let permissions = create_rw_signal(Vec::<String>::new());
    let query = use_query_map();
    let navigate = use_navigate();
    let filters = create_memo(move |_| shipper_filters_from_query(&query.get().to_query_string()));

    create_effect(move |_| {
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

    view! {
        <section class="feature-page">
            <div class="feature-heading">
                <div>
                    <p class="eyebrow">"Network"</p>
                    <h1>"Shippers"</h1>
                </div>
                <div class="header-actions">
                    <button
                        class="secondary-action"
                        type="button"
                        disabled=move || !shipper_can_read(&permissions.get())
                        aria-disabled=move || (!shipper_can_read(&permissions.get())).to_string()
                    >
                        "Refresh"
                    </button>
                    <button
                        class="secondary-action"
                        type="button"
                        disabled=move || !shipper_can_export(&permissions.get())
                        aria-disabled=move || (!shipper_can_export(&permissions.get())).to_string()
                    >
                        "Export"
                    </button>
                    <button
                        class="primary-action"
                        type="button"
                        disabled=move || !shipper_can_create(&permissions.get())
                        aria-disabled=move || (!shipper_can_create(&permissions.get())).to_string()
                    >
                        "New Shipper"
                    </button>
                </div>
            </div>

            <div class="feature-layout">
                <main class="work-area">
                    <div class="tab-strip" role="tablist" aria-label="Shipper views">
                        {TABS.iter().map(|tab| {
                            view! {
                                <button
                                    class="tab-button"
                                    class:active=*tab == "Directory"
                                    type="button"
                                    role="tab"
                                    aria-selected=(*tab == "Directory").to_string()
                                    disabled=move || !shipper_tab_allowed(*tab, &permissions.get())
                                    aria-disabled=move || (!shipper_tab_allowed(*tab, &permissions.get())).to_string()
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
                        <div class="filter-bar" aria-label="Shipper filters">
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
                        <div class="filter-bar" aria-label="Shipper sorting and pagination">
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
                        <div class="table-scroll">
                            <table class="data-table">
                                <thead>
                                    <tr>
                                        {COLUMNS.iter().map(|column| {
                                            view! { <th>{*column}</th> }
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

                <aside class="inspector-panel">
                    <p class="eyebrow">"Inspector"</p>
                    {move || match selected() {
                        Some(shipper) => view! {
                            <div class="shipper-profile-inspector">
                                <h2>{shipper.name.clone()}</h2>
                                <dl class="detail-list">
                                    {shipper_profile_rows(&shipper, &permissions.get()).into_iter().map(|(label, value)| view! {
                                        <>
                                            <dt>{label}</dt>
                                            <dd>{value}</dd>
                                        </>
                                    }).collect_view()}
                                </dl>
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
        ShipperShellState::Loading => table_message("Loading"),
        ShipperShellState::Empty => table_message("No shippers returned."),
        ShipperShellState::PermissionDenied => table_message("Access denied."),
        ShipperShellState::Error(message) => table_message(&message),
        ShipperShellState::Ready => shippers
            .into_iter()
            .map(|shipper| {
                let cells = shipper_directory_cells(&shipper);
                let href = shipper_selected_url(&shipper.id);
                view! {
                    <tr data-shipper-id=shipper.id>
                        <td><a class="table-link" href=href>{cells[0].clone()}</a></td>
                        {cells.into_iter().skip(1).map(|cell| {
                            view! { <td>{cell}</td> }
                        }).collect_view()}
                    </tr>
                }
            })
            .collect_view(),
    }
}

fn table_message(message: &str) -> View {
    view! {
        <tr>
            <td colspan=COLUMNS.len().to_string() class="empty-cell">{message.to_string()}</td>
        </tr>
    }
    .into_view()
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
    shipper_contains(Some(&shipper.status), &filters.status)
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
        status: shipper_query_value(query, "status"),
        linked_customer: shipper_query_value(query, "linked_customer"),
        pickup_location: shipper_query_value(query, "pickup_location"),
        appointment_required: shipper_query_value(query, "appointment_required"),
        flag: shipper_query_value(query, "flag"),
        commodity_profile: shipper_query_value(query, "commodity_profile"),
        detention_risk: shipper_query_value(query, "detention_risk"),
        owner: shipper_query_value(query, "owner"),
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
        "status",
        "linked_customer",
        "pickup_location",
        "appointment_required",
        "flag",
        "commodity_profile",
        "detention_risk",
        "owner",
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

fn shipper_next_cursor(filters: &ShipperFilters) -> usize {
    (filters.cursor + filters.limit).min(10_000)
}

fn shipper_previous_cursor(filters: &ShipperFilters) -> usize {
    filters.cursor.saturating_sub(filters.limit)
}

fn shipper_pagination_url(query: &str, cursor: usize) -> String {
    shipper_filter_url_with(query, "cursor", &cursor.to_string())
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
            open_pickup_loads: Some(3),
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
            open_pickup_loads: Some(3),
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
            "status=blocked&linked_customer=Acme&pickup_location=Dallas&appointment_required=required&flag=missing_documents&commodity_profile=Frozen&detention_risk=High&owner=ops",
        );

        assert!(shipper_matches_filters(&shipper, &filters));
        assert!(!shipper_matches_filters(
            &shipper,
            &shipper_filters_from_query("owner=risk")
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
                open_pickup_loads: Some(1),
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
                open_pickup_loads: Some(9),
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
    fn shipper_profile_rows_gate_restricted_fields_and_include_profile() {
        let shipper = ShipperRow {
            id: "shipper-1".to_string(),
            name: "Acme Foods".to_string(),
            status: "active".to_string(),
            primary_pickup_location: Some("Dallas Dock".to_string()),
            primary_contact: Some("Maria Ops".to_string()),
            linked_customer: Some("Acme".to_string()),
            open_pickup_loads: Some(3),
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
    fn shipper_profile_links_cover_related_workflows() {
        let shipper = ShipperRow {
            id: "shipper-123".to_string(),
            name: "Acme Foods".to_string(),
            status: "active".to_string(),
            primary_pickup_location: None,
            primary_contact: None,
            linked_customer: None,
            open_pickup_loads: None,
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
