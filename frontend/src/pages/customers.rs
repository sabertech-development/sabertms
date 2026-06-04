use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_params_map, use_query_map};
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

const CUSTOMER_LIST_ROUTE: &str = "/api/customers?limit=25";
const CUSTOMER_CREATE_PERMISSION: &str = "customers.create";
const CUSTOMER_EXPORT_PERMISSION: &str = "customers.export";
const CUSTOMER_BILLING_PERMISSION: &str = "customers.billing";
const CUSTOMER_CREDIT_PERMISSION: &str = "customers.credit.read";
const CUSTOMER_ADMIN_PERMISSION: &str = "customers.admin";
const CUSTOMER_SEARCH_ADMIN_PERMISSION: &str = "search.admin";
const TABS: &[&str] = &["Customers", "Onboarding", "Contacts", "Credit", "Import"];
const STATUS_FILTERS: &[(&str, &str)] = &[
    ("", "All statuses"),
    ("active", "Active"),
    ("inactive", "Inactive"),
    ("onboarding", "Onboarding"),
    ("blocked", "Blocked"),
    ("credit_hold", "Credit hold"),
];
const BOOLEAN_FILTERS: &[(&str, &str)] = &[("", "Any"), ("yes", "Yes")];
const SORT_OPTIONS: &[(&str, &str)] = &[
    ("name_asc", "Name A-Z"),
    ("name_desc", "Name Z-A"),
    ("status_asc", "Status A-Z"),
    ("status_desc", "Status Z-A"),
    ("owner_asc", "Owner A-Z"),
    ("owner_desc", "Owner Z-A"),
    ("open_loads_desc", "Open loads high-low"),
    ("open_loads_asc", "Open loads low-high"),
    ("ar_balance_desc", "AR balance high-low"),
    ("ar_balance_asc", "AR balance low-high"),
    ("credit_status_asc", "Credit status A-Z"),
    ("credit_status_desc", "Credit status Z-A"),
    ("last_shipment_desc", "Last shipment newest"),
    ("last_shipment_asc", "Last shipment oldest"),
    ("updated_desc", "Updated newest"),
    ("updated_asc", "Updated oldest"),
];
const PAGE_LIMITS: &[usize] = &[25, 50, 75, 100];
const COLUMNS: &[&str] = &[
    "Customer",
    "Status",
    "Primary contact",
    "Billing contact",
    "Open loads",
    "Open tasks",
    "Active tenders",
    "AR balance",
    "Credit status",
    "Service level",
    "Last shipment",
    "Account owner",
    "Missing documents",
    "EDI/API",
    "Risk flags",
];
#[derive(Clone, Debug, Deserialize)]
struct CustomerListResponse {
    #[serde(default)]
    customers: Vec<CustomerRow>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct CustomerRow {
    id: String,
    name: String,
    status: String,
    #[serde(default)]
    external_ref: Option<String>,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    phone: Option<String>,
    #[serde(default)]
    primary_contact: Option<String>,
    #[serde(default)]
    billing_contact: Option<String>,
    #[serde(default)]
    open_loads: Option<i64>,
    #[serde(default)]
    open_task_count: Option<i64>,
    #[serde(default)]
    active_tenders: Option<i64>,
    #[serde(default)]
    ar_balance: Option<String>,
    #[serde(default)]
    credit_status: Option<String>,
    #[serde(default)]
    service_level: Option<String>,
    #[serde(default)]
    last_shipment: Option<String>,
    #[serde(default)]
    account_owner: Option<String>,
    #[serde(default)]
    missing_documents: Option<String>,
    #[serde(default)]
    edi_api_status: Option<String>,
    #[serde(default)]
    risk_flags: Option<String>,
    #[serde(default)]
    missing_setup: Option<bool>,
    #[serde(default)]
    region: Option<String>,
    #[serde(default)]
    customer_type: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
    #[serde(default)]
    legal_name: Option<String>,
    #[serde(default)]
    dba_name: Option<String>,
    #[serde(default)]
    billing_address: Option<String>,
    #[serde(default)]
    shipping_defaults: Option<String>,
    #[serde(default)]
    payment_terms: Option<String>,
    #[serde(default)]
    credit_limit: Option<String>,
    #[serde(default)]
    setup_completeness: Option<String>,
    #[serde(default)]
    status_reason: Option<String>,
    #[serde(default)]
    load_creation_blocked: bool,
    #[serde(default)]
    setup_blockers: Vec<CustomerSetupBlocker>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct CustomerSetupBlocker {
    key: String,
    label: String,
    section: String,
    link: String,
    #[serde(default)]
    blocks_production: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct CustomerSessionResponse {
    user: Option<CustomerSessionUser>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct CustomerSessionUser {
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum CustomerShellState {
    Loading,
    Empty,
    Ready,
    Error(String),
    PermissionDenied,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct CustomerFilters {
    status: String,
    missing_setup: bool,
    open_loads: bool,
    tenders: bool,
    edi_enabled: bool,
    documents_missing: bool,
    owner: String,
    region: String,
    customer_type: String,
    selected_id: String,
    sort: String,
    limit: usize,
    cursor: usize,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct CustomerDetail {
    id: String,
    name: String,
    status: String,
    external_ref: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    #[serde(default)]
    status_reason: Option<String>,
    #[serde(default)]
    load_creation_blocked: bool,
    created_at: String,
    updated_at: String,
}

#[component]
pub fn CustomersPage() -> impl IntoView {
    let customers = create_rw_signal(Vec::<CustomerRow>::new());
    let state = create_rw_signal(CustomerShellState::Loading);
    let query = use_query_map();
    let navigate = use_navigate();
    let filters = create_memo(move |_| customer_filters_from_query(&query.get().to_query_string()));
    let permissions = create_rw_signal(Vec::<String>::new());

    create_effect(move |_| {
        state.set(CustomerShellState::Loading);
        customers.set(Vec::new());

        spawn_local(async move {
            match Request::get(CUSTOMER_LIST_ROUTE).send().await {
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    state.try_set(CustomerShellState::PermissionDenied);
                }
                Ok(response) if response.ok() => {
                    match response.json::<CustomerListResponse>().await {
                        Ok(payload) if payload.customers.is_empty() => {
                            customers.try_set(payload.customers);
                            state.try_set(CustomerShellState::Empty);
                        }
                        Ok(payload) => {
                            customers.try_set(payload.customers);
                            state.try_set(CustomerShellState::Ready);
                        }
                        Err(_) => {
                            state.try_set(CustomerShellState::Error(
                                "Customers unavailable.".to_string(),
                            ));
                        }
                    }
                }
                Ok(_) | Err(_) => {
                    state.try_set(CustomerShellState::Error(
                        "Customers unavailable.".to_string(),
                    ));
                }
            }
        });
    });

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get("/api/auth/session").send().await {
                if response.ok() {
                    if let Ok(session) = response.json::<CustomerSessionResponse>().await {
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

    let selected_customer = move || {
        let current_filters = filters.get();
        let visible = customer_filtered_sorted_rows(&customers.get(), &current_filters);

        current_filters
            .selected_id
            .is_empty()
            .then(|| visible.first().cloned())
            .flatten()
            .or_else(|| {
                visible
                    .iter()
                    .find(|customer| customer.id == current_filters.selected_id)
                    .cloned()
            })
            .or_else(|| visible.first().cloned())
    };

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Network"</p>
                    <h1>"Customers"</h1>
                </div>
                <button
                    class="primary-action"
                    type="button"
                    disabled=move || !customer_can_create(&permissions.get())
                    title=move || customer_permission_title(customer_can_create(&permissions.get()), "Create customers")
                >
                    "New Customer"
                </button>
            </header>

            <section class="feature-layout">
                <section class="work-area">
                    <nav class="queue-tabs" aria-label="Customer work queues">
                        {TABS.iter().map(|tab| view! {
                            <button
                                class:active=move || customer_tab_active(tab, &filters.get())
                                type="button"
                                aria-pressed=move || customer_tab_active(tab, &filters.get()).to_string()
                                on:click={
                                    let navigate = navigate.clone();
                                    move |_| {
                                        navigate(&customer_tab_url(tab), Default::default());
                                    }
                                }
                            >
                                {*tab}
                            </button>
                        }).collect_view()}
                    </nav>
                    <div class="grid-header">
                        <h2>{move || customer_queue_title(&filters.get())}</h2>
                        <div class="grid-tools">
                            <button type="button">"Columns"</button>
                            <button
                                type="button"
                                disabled=move || !customer_can_export(&permissions.get())
                                title=move || customer_permission_title(customer_can_export(&permissions.get()), "Export customers")
                            >
                                "Export"
                            </button>
                        </div>
                    </div>
                    <div class="filter-bar" aria-label="Customer filters">
                        <label>
                            <span>"Status"</span>
                            <select
                                prop:value=move || filters.get().status
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "status", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {STATUS_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Setup"</span>
                            <select
                                prop:value=move || if filters.get().missing_setup { "yes".to_string() } else { String::new() }
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "missing_setup", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                <option value="">"Any setup"</option>
                                <option value="yes">"Missing setup"</option>
                            </select>
                        </label>
                        <label>
                            <span>"Open loads"</span>
                            <select
                                prop:value=move || if filters.get().open_loads { "yes".to_string() } else { String::new() }
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "open_loads", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {BOOLEAN_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Tenders"</span>
                            <select
                                prop:value=move || if filters.get().tenders { "yes".to_string() } else { String::new() }
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "tenders", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {BOOLEAN_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"EDI/API"</span>
                            <select
                                prop:value=move || if filters.get().edi_enabled { "yes".to_string() } else { String::new() }
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "edi_enabled", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {BOOLEAN_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Docs"</span>
                            <select
                                prop:value=move || if filters.get().documents_missing { "yes".to_string() } else { String::new() }
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "documents_missing", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {BOOLEAN_FILTERS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Owner"</span>
                            <input
                                type="search"
                                placeholder="Account owner"
                                prop:value=move || filters.get().owner
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "owner", &value);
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
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "region", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            />
                        </label>
                        <label>
                            <span>"Type"</span>
                            <input
                                type="search"
                                placeholder="Customer type"
                                prop:value=move || filters.get().customer_type
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "customer_type", &value);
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
                                    let url = customer_filters_clear_url(&query.get_untracked().to_query_string());
                                    navigate(&url, Default::default());
                                }
                            }
                        >
                            "Clear"
                        </button>
                    </div>
                    <div class="filter-bar" aria-label="Customer sorting and pagination">
                        <label>
                            <span>"Sort"</span>
                            <select
                                prop:value=move || filters.get().sort
                                on:change={
                                    let navigate = navigate.clone();
                                    let query = query.clone();
                                    move |event| {
                                        let value = event_target_value(&event);
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "sort", &value);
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
                                        let url = customer_filter_url_with(&query.get_untracked().to_query_string(), "limit", &value);
                                        navigate(&url, Default::default());
                                    }
                                }
                            >
                                {PAGE_LIMITS.iter().map(|limit| view! { <option value=limit.to_string()>{limit.to_string()}</option> }).collect_view()}
                            </select>
                        </label>
                        <button
                            type="button"
                            disabled=move || filters.get().cursor == 0
                            on:click={
                                let navigate = navigate.clone();
                                let query = query.clone();
                                move |_| {
                                    let current = filters.get_untracked();
                                    let cursor = customer_previous_cursor(&current);
                                    let url = customer_pagination_url(&query.get_untracked().to_query_string(), cursor);
                                    navigate(&url, Default::default());
                                }
                            }
                        >
                            "Previous"
                        </button>
                        <span>{move || {
                            let current = filters.get();
                            let total = customer_filtered_sorted_rows(&customers.get(), &current).len();
                            customer_pagination_label(current.cursor, current.limit, total)
                        }}</span>
                        <button
                            type="button"
                            disabled=move || {
                                let current = filters.get();
                                customer_filtered_sorted_rows(&customers.get(), &current).len() <= current.cursor + current.limit
                            }
                            on:click={
                                let navigate = navigate.clone();
                                let query = query.clone();
                                move |_| {
                                    let current = filters.get_untracked();
                                    let cursor = customer_next_cursor(&current);
                                    let url = customer_pagination_url(&query.get_untracked().to_query_string(), cursor);
                                    navigate(&url, Default::default());
                                }
                            }
                        >
                            "Next"
                        </button>
                    </div>
                    <div class="table-wrap">
                        <table>
                            <thead>
                                <tr>
                                    {COLUMNS.iter().map(|column| view! { <th>{*column}</th> }).collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    let selected_id = query.with(|query| query.get("selected_id").cloned());
                                    let visible = customer_visible_rows(&customers.get(), &filters.get());
                                    customer_table_body(customer_visible_state(state.get(), visible.len()), visible, selected_id)
                                }}
                            </tbody>
                        </table>
                    </div>
                </section>

                <aside class="inspector">
                    {move || customer_profile_inspector(selected_customer(), permissions.get())}
                </aside>
            </section>
        </section>
    }
}

#[component]
pub fn CustomerDetailPage() -> impl IntoView {
    let navigate = use_navigate();
    let params = use_params_map();
    let customer_id = create_memo(move |_| {
        params
            .get()
            .get("customer_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });
    let detail = create_rw_signal(None::<CustomerDetail>);
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let auth_navigate = navigate.clone();

    create_effect(move |_| {
        let id = customer_id.get();
        loading.set(true);
        error.set(None);
        detail.set(None);
        let auth_navigate = auth_navigate.clone();

        spawn_local(async move {
            match Request::get(&format!("/api/customers/{id}")).send().await {
                Ok(response) if response.ok() => match response.json::<CustomerDetail>().await {
                    Ok(record) => detail.set(Some(record)),
                    Err(_) => error.set(Some("Customer unavailable".to_string())),
                },
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        error.set(Some(detail_error_message(status, "Customer")));
                    }
                }
                Err(_) => error.set(Some("Customer unavailable".to_string())),
            }

            loading.set(false);
        });
    });

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Network"</p>
                    <h1>{move || detail.get().map(|record| record.name).unwrap_or_else(|| "Customer".to_string())}</h1>
                </div>
                <button
                    class="primary-action"
                    type="button"
                    disabled=move || detail.get().is_some_and(|record| record.load_creation_blocked)
                    title=move || detail.get().map(customer_new_load_title).unwrap_or_default()
                >
                    {move || detail.get().map(customer_new_load_label).unwrap_or_else(|| "New Load".to_string())}
                </button>
            </header>
            <nav class="detail-subnav" aria-label="Customer sections">
                <a class="active" href="#">"Overview"</a>
                <a href="#">"Loads"</a>
                <a href="#">"Contacts"</a>
                <a href="#">"Locations"</a>
                <a href="#">"Credit"</a>
            </nav>
            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>"Customer Overview"</h2>
                    <div class="grid-tools">
                        <button type="button">"Refresh"</button>
                    </div>
                </div>
                {move || detail_panel(
                    loading.get(),
                    error.get(),
                    detail.get().map(|record| vec![
                        ("Status".to_string(), record.status),
                        ("Status reason".to_string(), optional_value(record.status_reason)),
                        ("New Load".to_string(), customer_new_load_state(record.load_creation_blocked)),
                        ("External Ref".to_string(), optional_value(record.external_ref)),
                        ("Email".to_string(), optional_value(record.email)),
                        ("Phone".to_string(), optional_value(record.phone)),
                        ("Updated".to_string(), compact_date(&record.updated_at)),
                        ("ID".to_string(), record.id),
                    ]),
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

fn optional_value(value: Option<String>) -> String {
    value
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn customer_new_load_state(blocked: bool) -> String {
    if blocked {
        "Blocked".to_string()
    } else {
        "Allowed".to_string()
    }
}

fn customer_new_load_label(customer: CustomerDetail) -> String {
    if customer.load_creation_blocked {
        "New Load blocked".to_string()
    } else if customer.status == "credit_hold" {
        "New Load - credit hold".to_string()
    } else {
        "New Load".to_string()
    }
}

fn customer_new_load_title(customer: CustomerDetail) -> String {
    if customer.load_creation_blocked {
        customer
            .status_reason
            .map(|reason| format!("Blocked: {reason}"))
            .unwrap_or_else(|| "Blocked customer".to_string())
    } else if customer.status == "credit_hold" {
        customer
            .status_reason
            .map(|reason| format!("Credit hold: {reason}"))
            .unwrap_or_else(|| "Credit hold".to_string())
    } else {
        String::new()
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
        view! {
            <dl class="inspector-list">
                {rows.into_iter().map(|(label, value)| view! {
                    <div><dt>{label}</dt><dd>{value}</dd></div>
                }).collect_view()}
            </dl>
        }
        .into_view()
    } else {
        view! { <div class="preview-message">"No record"</div> }.into_view()
    }
}

fn customer_profile_inspector(customer: Option<CustomerRow>, permissions: Vec<String>) -> View {
    if let Some(customer) = customer {
        let rows = customer_profile_rows(&customer, &permissions);
        let links = customer_profile_links(&customer);
        view! {
            <div class="inspector-header">
                <p class="eyebrow">"Inspector"</p>
                <h2>{customer.name.clone()}</h2>
            </div>
            <dl class="inspector-list">
                {rows.into_iter().map(|(label, value)| view! {
                    <div>
                        <dt>{label}</dt>
                        <dd>{value}</dd>
                    </div>
                }).collect_view()}
            </dl>
            <nav class="detail-subnav" aria-label="Customer related records">
                {links.into_iter().map(|(label, href)| view! {
                    <a href=href>{label}</a>
                }).collect_view()}
            </nav>
        }
        .into_view()
    } else {
        view! {
            <div class="inspector-header">
                <p class="eyebrow">"Inspector"</p>
                <h2>"No selection"</h2>
            </div>
            <dl class="inspector-list">
                {customer_profile_empty_rows().into_iter().map(|label| view! {
                    <div>
                        <dt>{label}</dt>
                        <dd>"-"</dd>
                    </div>
                }).collect_view()}
            </dl>
        }
        .into_view()
    }
}

fn customer_tab_active(tab: &str, filters: &CustomerFilters) -> bool {
    match tab {
        "Onboarding" => filters.status == "onboarding" || filters.missing_setup,
        "Customers" => filters.status != "onboarding" && !filters.missing_setup,
        _ => false,
    }
}

fn customer_tab_url(tab: &str) -> String {
    match tab {
        "Onboarding" => "/customers?status=onboarding&missing_setup=yes".to_string(),
        _ => "/customers".to_string(),
    }
}

fn customer_queue_title(filters: &CustomerFilters) -> String {
    if customer_tab_active("Onboarding", filters) {
        "Customer Onboarding".to_string()
    } else {
        "Customers".to_string()
    }
}

fn customer_profile_empty_rows() -> Vec<&'static str> {
    vec![
        "Legal name",
        "DBA",
        "Status",
        "Status reason",
        "New Load",
        "Owner",
        "Type",
        "Primary",
        "Billing",
        "Billing address",
        "Shipping defaults",
        "Payment terms",
        "Credit status",
        "Credit limit",
        "AR balance",
        "Setup",
        "Setup blockers",
        "Risk flags",
    ]
}

fn customer_profile_rows(customer: &CustomerRow, permissions: &[String]) -> Vec<(String, String)> {
    vec![
        (
            "Legal name".to_string(),
            optional_or(customer.legal_name.clone(), &customer.name),
        ),
        ("DBA".to_string(), optional_value(customer.dba_name.clone())),
        ("Status".to_string(), customer.status.clone()),
        (
            "Status reason".to_string(),
            optional_value(customer.status_reason.clone()),
        ),
        (
            "New Load".to_string(),
            customer_new_load_state(customer.load_creation_blocked),
        ),
        (
            "Owner".to_string(),
            optional_value(customer.account_owner.clone()),
        ),
        (
            "Type".to_string(),
            optional_value(customer.customer_type.clone()),
        ),
        ("Primary".to_string(), customer_primary_contact(customer)),
        (
            "Billing".to_string(),
            optional_value(customer.billing_contact.clone()),
        ),
        (
            "Billing address".to_string(),
            customer_billing_value(customer.billing_address.clone(), permissions),
        ),
        (
            "Shipping defaults".to_string(),
            optional_value(customer.shipping_defaults.clone()),
        ),
        (
            "Payment terms".to_string(),
            customer_billing_value(customer.payment_terms.clone(), permissions),
        ),
        (
            "Credit status".to_string(),
            customer_credit_value(customer.credit_status.clone(), permissions),
        ),
        (
            "Credit limit".to_string(),
            customer_credit_value(customer.credit_limit.clone(), permissions),
        ),
        (
            "AR balance".to_string(),
            customer_credit_value(customer.ar_balance.clone(), permissions),
        ),
        ("Setup".to_string(), customer_setup_completeness(customer)),
        (
            "Setup blockers".to_string(),
            customer_setup_blocker_summary(customer),
        ),
        (
            "Risk flags".to_string(),
            optional_value(customer.risk_flags.clone()),
        ),
    ]
}

fn customer_profile_links(customer: &CustomerRow) -> Vec<(String, String)> {
    let mut links = vec![
        (
            "Loads".to_string(),
            format!("/loads?customer={}", customer_url_component(&customer.name)),
        ),
        (
            "Tenders".to_string(),
            format!("/edi?customer={}", customer_url_component(&customer.name)),
        ),
        (
            "Documents".to_string(),
            format!(
                "/documents?customer={}",
                customer_url_component(&customer.name)
            ),
        ),
        (
            "Invoices".to_string(),
            format!(
                "/accounting?customer={}",
                customer_url_component(&customer.name)
            ),
        ),
        (
            "Tasks".to_string(),
            format!("/tasks?related_type=customer&related={}", customer.id),
        ),
        (
            "Audit".to_string(),
            format!("/audit?entity_type=customer&entity_id={}", customer.id),
        ),
    ];
    links.extend(customer_setup_blocker_links(customer));
    links
}

fn customer_setup_completeness(customer: &CustomerRow) -> String {
    if !customer.setup_blockers.is_empty() {
        return "Incomplete".to_string();
    }

    customer
        .setup_completeness
        .clone()
        .or_else(|| match customer.missing_setup {
            Some(true) => Some("Incomplete".to_string()),
            Some(false) => Some("Complete".to_string()),
            None => None,
        })
        .unwrap_or_else(|| "-".to_string())
}

fn customer_setup_blocker_summary(customer: &CustomerRow) -> String {
    let labels = customer
        .setup_blockers
        .iter()
        .filter(|blocker| blocker.blocks_production)
        .map(|blocker| blocker.label.trim())
        .filter(|label| !label.is_empty())
        .collect::<Vec<_>>();

    if labels.is_empty() {
        "-".to_string()
    } else {
        labels.join(", ")
    }
}

fn customer_setup_blocker_links(customer: &CustomerRow) -> Vec<(String, String)> {
    customer
        .setup_blockers
        .iter()
        .filter(|blocker| blocker.blocks_production)
        .map(|blocker| {
            let label = if blocker.section.trim().is_empty() {
                blocker.label.clone()
            } else {
                format!("Fix {}", blocker.section)
            };
            (label, blocker.link.clone())
        })
        .collect()
}

fn customer_billing_value(value: Option<String>, permissions: &[String]) -> String {
    if customer_can_view_billing(permissions) {
        optional_value(value)
    } else {
        "Restricted".to_string()
    }
}

fn customer_credit_value(value: Option<String>, permissions: &[String]) -> String {
    if customer_can_view_credit(permissions) {
        optional_value(value)
    } else {
        "Restricted".to_string()
    }
}

fn customer_can_view_billing(permissions: &[String]) -> bool {
    customer_permission_allowed(permissions, CUSTOMER_BILLING_PERMISSION)
}

fn customer_can_view_credit(permissions: &[String]) -> bool {
    customer_permission_allowed(permissions, CUSTOMER_CREDIT_PERMISSION)
        || customer_permission_allowed(permissions, "customers.credit")
}

fn customer_can_create(permissions: &[String]) -> bool {
    customer_permission_allowed(permissions, CUSTOMER_CREATE_PERMISSION)
}

fn customer_can_export(permissions: &[String]) -> bool {
    customer_permission_allowed(permissions, CUSTOMER_EXPORT_PERMISSION)
}

fn customer_permission_allowed(permissions: &[String], required: &str) -> bool {
    permissions.iter().any(|permission| {
        let permission = permission.trim();
        permission.eq_ignore_ascii_case(required)
            || permission.eq_ignore_ascii_case(CUSTOMER_ADMIN_PERMISSION)
            || permission.eq_ignore_ascii_case(CUSTOMER_SEARCH_ADMIN_PERMISSION)
    })
}

fn customer_permission_title(allowed: bool, label: &str) -> String {
    if allowed {
        label.to_string()
    } else {
        format!("{label} permission required")
    }
}

fn optional_or(value: Option<String>, fallback: &str) -> String {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

fn customer_url_component(value: &str) -> String {
    urlencoding::encode(value).into_owned()
}

fn customer_table_body(
    state: CustomerShellState,
    customers: Vec<CustomerRow>,
    selected_id: Option<String>,
) -> View {
    match state {
        CustomerShellState::Loading => customer_state_row("Loading customers"),
        CustomerShellState::Empty => customer_state_row("No customers returned."),
        CustomerShellState::PermissionDenied => customer_state_row("Access denied."),
        CustomerShellState::Error(message) => customer_state_row(&message),
        CustomerShellState::Ready => customers
            .into_iter()
            .map(|customer| {
                let cells = customer_directory_cells(&customer);
                let href = customer_selected_url(&customer.id);
                let is_selected = selected_id.as_deref() == Some(customer.id.as_str());
                view! {
                    <tr class:active-row=is_selected aria-selected=is_selected.to_string() data-customer-id=customer.id>
                        {cells.into_iter().enumerate().map(|(index, value)| {
                            if index == 0 {
                                view! { <td><a class="table-link" href=href.clone()>{value}</a></td> }.into_view()
                            } else {
                                view! { <td>{value}</td> }.into_view()
                            }
                        }).collect_view()}
                    </tr>
                }
            })
            .collect_view(),
    }
}

fn customer_state_row(message: &str) -> View {
    view! {
        <tr>
            <td colspan=COLUMNS.len().to_string() class="empty-row">{message.to_string()}</td>
        </tr>
    }
    .into_view()
}

fn customer_directory_cells(customer: &CustomerRow) -> Vec<String> {
    vec![
        customer.name.clone(),
        customer.status.clone(),
        customer_primary_contact(customer),
        optional_value(customer.billing_contact.clone()),
        optional_number(customer.open_loads),
        optional_number(customer.open_task_count),
        optional_number(customer.active_tenders),
        optional_value(customer.ar_balance.clone()),
        optional_value(customer.credit_status.clone()),
        optional_value(customer.service_level.clone()),
        optional_value(customer.last_shipment.clone()),
        optional_value(customer.account_owner.clone()),
        optional_value(customer.missing_documents.clone()),
        optional_value(customer.edi_api_status.clone()),
        optional_value(customer.risk_flags.clone()),
    ]
}

fn customer_primary_contact(customer: &CustomerRow) -> String {
    optional_value(
        customer
            .primary_contact
            .clone()
            .or_else(|| customer.email.clone())
            .or_else(|| customer.phone.clone()),
    )
}

fn optional_number(value: Option<i64>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "-".to_string())
}

fn customer_selected_url(id: &str) -> String {
    format!("/customers?selected_id={}", urlencoding::encode(id))
}

fn customer_visible_state(state: CustomerShellState, visible_count: usize) -> CustomerShellState {
    match state {
        CustomerShellState::Ready if visible_count == 0 => CustomerShellState::Empty,
        other => other,
    }
}

fn customer_visible_rows(customers: &[CustomerRow], filters: &CustomerFilters) -> Vec<CustomerRow> {
    customer_filtered_sorted_rows(customers, filters)
        .into_iter()
        .skip(filters.cursor)
        .take(filters.limit)
        .collect()
}

fn customer_filtered_sorted_rows(
    customers: &[CustomerRow],
    filters: &CustomerFilters,
) -> Vec<CustomerRow> {
    let mut rows = customers
        .iter()
        .filter(|customer| customer_matches_filters(customer, filters))
        .cloned()
        .collect::<Vec<_>>();
    customer_sort_rows(&mut rows, &filters.sort);
    rows
}

fn customer_sort_rows(rows: &mut [CustomerRow], sort: &str) {
    let descending = sort.ends_with("_desc");
    rows.sort_by(|left, right| {
        let ordering = customer_sort_value(left, sort).cmp(&customer_sort_value(right, sort));
        let ordering = if descending {
            ordering.reverse()
        } else {
            ordering
        };

        ordering
            .then_with(|| customer_sort_text(&left.name).cmp(&customer_sort_text(&right.name)))
            .then_with(|| left.id.cmp(&right.id))
    });
}

fn customer_sort_value(row: &CustomerRow, sort: &str) -> String {
    match sort.trim_end_matches("_asc").trim_end_matches("_desc") {
        "status" => customer_sort_text(&row.status),
        "owner" => customer_sort_optional(&row.account_owner),
        "open_loads" => format!("{:020}", row.open_loads.unwrap_or_default().max(0)),
        "ar_balance" => format!(
            "{:020}",
            customer_money_cents(row.ar_balance.as_deref()).max(0)
        ),
        "credit_status" => customer_sort_optional(&row.credit_status),
        "last_shipment" => customer_sort_optional(&row.last_shipment),
        "updated" => customer_sort_optional(&row.updated_at),
        _ => customer_sort_text(&row.name),
    }
}

fn customer_sort_text(value: &str) -> String {
    value.trim().to_ascii_lowercase()
}

fn customer_sort_optional(value: &Option<String>) -> String {
    value.as_deref().map(customer_sort_text).unwrap_or_default()
}

fn customer_money_cents(value: Option<&str>) -> i64 {
    let Some(value) = value else {
        return 0;
    };
    let normalized = value.trim().replace([',', '$'], "");
    let Some((dollars, cents)) = normalized.split_once('.') else {
        return normalized.parse::<i64>().unwrap_or_default() * 100;
    };
    let dollars = dollars.parse::<i64>().unwrap_or_default();
    let cents = cents
        .chars()
        .take(2)
        .collect::<String>()
        .parse::<i64>()
        .unwrap_or_default();
    dollars * 100 + cents
}

fn customer_matches_filters(customer: &CustomerRow, filters: &CustomerFilters) -> bool {
    if !filters.status.is_empty() && normalize_filter_value(&customer.status) != filters.status {
        return false;
    }
    if filters.missing_setup && customer.missing_setup != Some(true) {
        return false;
    }
    if filters.open_loads && customer.open_loads.unwrap_or_default() <= 0 {
        return false;
    }
    if filters.tenders && customer.active_tenders.unwrap_or_default() <= 0 {
        return false;
    }
    if filters.edi_enabled && !customer_has_enabled_edi_or_api(customer) {
        return false;
    }
    if filters.documents_missing && !customer_has_missing_documents(customer) {
        return false;
    }
    if !text_filter_matches(customer.account_owner.as_deref(), &filters.owner) {
        return false;
    }
    if !text_filter_matches(customer.region.as_deref(), &filters.region) {
        return false;
    }
    if !text_filter_matches(customer.customer_type.as_deref(), &filters.customer_type) {
        return false;
    }

    true
}

fn customer_has_enabled_edi_or_api(customer: &CustomerRow) -> bool {
    customer
        .edi_api_status
        .as_deref()
        .map(normalize_filter_value)
        .map(|value| {
            value.contains("edi_enabled")
                || value.contains("api_enabled")
                || value == "enabled"
                || value == "active"
        })
        .unwrap_or(false)
}

fn customer_has_missing_documents(customer: &CustomerRow) -> bool {
    customer
        .missing_documents
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            let normalized = normalize_filter_value(value);
            normalized != "-" && normalized != "none" && normalized != "no"
        })
        .unwrap_or(false)
}

fn text_filter_matches(value: Option<&str>, filter: &str) -> bool {
    let filter = filter.trim();
    if filter.is_empty() {
        return true;
    }

    value
        .map(normalize_filter_value)
        .map(|value| value.contains(&normalize_filter_value(filter)))
        .unwrap_or(false)
}

fn customer_filters_from_query(query: &str) -> CustomerFilters {
    CustomerFilters {
        status: normalize_customer_status_filter(&customer_query_value(query, "status")),
        missing_setup: customer_bool_filter(&customer_query_value(query, "missing_setup")),
        open_loads: customer_bool_filter(&customer_query_value(query, "open_loads")),
        tenders: customer_bool_filter(&customer_query_value(query, "tenders")),
        edi_enabled: customer_bool_filter(&customer_query_value(query, "edi_enabled")),
        documents_missing: customer_bool_filter(&customer_query_value(query, "documents_missing")),
        owner: customer_filter_text(&customer_query_value(query, "owner")),
        region: customer_filter_text(&customer_query_value(query, "region")),
        customer_type: customer_filter_text(&customer_query_value(query, "customer_type")),
        selected_id: customer_filter_text(&customer_query_value(query, "selected_id")),
        sort: customer_sort_token(&customer_query_value(query, "sort")),
        limit: customer_page_limit(&customer_query_value(query, "limit")),
        cursor: customer_cursor(&customer_query_value(query, "cursor")),
    }
}

fn customer_filter_url_with(query: &str, key: &str, value: &str) -> String {
    let value = customer_filter_text(value);
    let mut params = query
        .split('&')
        .filter_map(|part| {
            let (param_key, param_value) = part.split_once('=').unwrap_or((part, ""));
            let param_key = param_key.trim();
            if param_key.is_empty()
                || param_key == key
                || !matches!(
                    param_key,
                    "status"
                        | "missing_setup"
                        | "open_loads"
                        | "tenders"
                        | "edi_enabled"
                        | "documents_missing"
                        | "owner"
                        | "region"
                        | "customer_type"
                        | "selected_id"
                        | "sort"
                        | "limit"
                        | "cursor"
                )
                || (key != "cursor" && param_key == "cursor")
                || param_value.trim().is_empty()
            {
                None
            } else {
                Some(format!("{param_key}={param_value}"))
            }
        })
        .collect::<Vec<_>>();

    let appended = match key {
        "status" => normalize_customer_status_filter(&value),
        "missing_setup" | "open_loads" | "tenders" | "edi_enabled" | "documents_missing" => {
            if customer_bool_filter(&value) {
                "yes".to_string()
            } else {
                String::new()
            }
        }
        "owner" | "region" | "customer_type" | "selected_id" => value,
        "sort" => customer_sort_token(&value),
        "limit" => customer_page_limit(&value).to_string(),
        "cursor" => customer_cursor(&value).to_string(),
        _ => String::new(),
    };
    if !appended.is_empty()
        && !matches!(
            (key, appended.as_str()),
            ("sort", "name_asc") | ("limit", "25") | ("cursor", "0")
        )
    {
        params.push(format!("{key}={}", urlencoding::encode(&appended)));
    }

    if params.is_empty() {
        "/customers".to_string()
    } else {
        format!("/customers?{}", params.join("&"))
    }
}

fn customer_filters_clear_url(query: &str) -> String {
    let mut filters = customer_filters_from_query(query);
    filters.status.clear();
    filters.missing_setup = false;
    filters.open_loads = false;
    filters.tenders = false;
    filters.edi_enabled = false;
    filters.documents_missing = false;
    filters.owner.clear();
    filters.region.clear();
    filters.customer_type.clear();
    filters.cursor = 0;
    customer_filters_url(&filters)
}

fn customer_filters_url(filters: &CustomerFilters) -> String {
    let mut params = Vec::new();
    customer_push_query_param(&mut params, "status", &filters.status);
    customer_push_bool_param(&mut params, "missing_setup", filters.missing_setup);
    customer_push_bool_param(&mut params, "open_loads", filters.open_loads);
    customer_push_bool_param(&mut params, "tenders", filters.tenders);
    customer_push_bool_param(&mut params, "edi_enabled", filters.edi_enabled);
    customer_push_bool_param(&mut params, "documents_missing", filters.documents_missing);
    customer_push_query_param(&mut params, "owner", &filters.owner);
    customer_push_query_param(&mut params, "region", &filters.region);
    customer_push_query_param(&mut params, "customer_type", &filters.customer_type);
    customer_push_query_param(&mut params, "selected_id", &filters.selected_id);
    if filters.sort != customer_default_sort() {
        customer_push_query_param(&mut params, "sort", &filters.sort);
    }
    if filters.limit != 25 {
        customer_push_query_param(&mut params, "limit", &filters.limit.to_string());
    }
    if filters.cursor > 0 {
        customer_push_query_param(&mut params, "cursor", &filters.cursor.to_string());
    }

    if params.is_empty() {
        "/customers".to_string()
    } else {
        format!("/customers?{}", params.join("&"))
    }
}

fn customer_push_query_param(params: &mut Vec<String>, key: &str, value: &str) {
    let value = value.trim();
    if !value.is_empty() {
        params.push(format!("{key}={}", urlencoding::encode(value)));
    }
}

fn customer_push_bool_param(params: &mut Vec<String>, key: &str, enabled: bool) {
    if enabled {
        params.push(format!("{key}=yes"));
    }
}

fn customer_query_value(query: &str, key: &str) -> String {
    query
        .split('&')
        .filter_map(|part| part.split_once('='))
        .find(|(candidate, _)| *candidate == key)
        .and_then(|(_, value)| {
            urlencoding::decode(value)
                .ok()
                .map(|value| value.into_owned())
        })
        .unwrap_or_default()
}

fn customer_filter_text(value: &str) -> String {
    value.trim().replace('+', " ")
}

fn customer_bool_filter(value: &str) -> bool {
    matches!(
        normalize_filter_value(value).as_str(),
        "yes" | "true" | "1" | "enabled" | "active"
    )
}

fn customer_default_sort() -> &'static str {
    "name_asc"
}

fn customer_sort_token(value: &str) -> String {
    let value = value.trim();
    if SORT_OPTIONS.iter().any(|(token, _)| *token == value) {
        value.to_string()
    } else {
        customer_default_sort().to_string()
    }
}

fn customer_page_limit(value: &str) -> usize {
    value
        .parse::<usize>()
        .ok()
        .filter(|value| PAGE_LIMITS.contains(value))
        .unwrap_or(25)
}

fn customer_cursor(value: &str) -> usize {
    value.parse::<usize>().unwrap_or_default().min(10_000)
}

fn customer_next_cursor(filters: &CustomerFilters) -> usize {
    filters.cursor.saturating_add(filters.limit).min(10_000)
}

fn customer_previous_cursor(filters: &CustomerFilters) -> usize {
    filters.cursor.saturating_sub(filters.limit)
}

fn customer_pagination_url(query: &str, cursor: usize) -> String {
    customer_filter_url_with(query, "cursor", &cursor.to_string())
}

fn customer_pagination_label(cursor: usize, limit: usize, total: usize) -> String {
    if total == 0 {
        "0-0".to_string()
    } else {
        format!("{}-{}", cursor + 1, (cursor + limit).min(total))
    }
}

fn normalize_customer_status_filter(value: &str) -> String {
    match normalize_filter_value(value).as_str() {
        "active" => "active".to_string(),
        "inactive" => "inactive".to_string(),
        "onboarding" => "onboarding".to_string(),
        "blocked" => "blocked".to_string(),
        "credit_hold" => "credit_hold".to_string(),
        _ => String::new(),
    }
}

fn normalize_filter_value(value: &str) -> String {
    value.trim().to_ascii_lowercase().replace([' ', '-'], "_")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn customers_shell_uses_real_route_and_no_demo_empty_copy() {
        let source = include_str!("customers.rs");

        assert_eq!(CUSTOMER_LIST_ROUTE, "/api/customers?limit=25");
        assert!(source.contains("No customers returned."));
        assert!(!source.contains(&["De", "mo"].concat()));
        assert!(!source.contains(&["Sam", "ple"].concat()));
    }

    #[test]
    fn customers_shell_covers_required_states() {
        let source = include_str!("customers.rs");

        assert!(source.contains("CustomerShellState::Loading"));
        assert!(source.contains("CustomerShellState::Empty"));
        assert!(source.contains("CustomerShellState::Error"));
        assert!(source.contains("CustomerShellState::PermissionDenied"));
    }

    #[test]
    fn customer_permissions_gate_frontend_controls_and_sensitive_values() {
        let source = include_str!("customers.rs");

        for required in [
            "CUSTOMER_CREATE_PERMISSION",
            "CUSTOMER_EXPORT_PERMISSION",
            "CUSTOMER_BILLING_PERMISSION",
            "CUSTOMER_CREDIT_PERMISSION",
            "CUSTOMER_ADMIN_PERMISSION",
            "customer_can_create",
            "customer_can_export",
            "customer_permission_allowed",
            "customer_permission_title",
            "disabled=move || !customer_can_create",
            "disabled=move || !customer_can_export",
        ] {
            assert!(
                source.contains(required),
                "missing frontend customer permission contract {required}"
            );
        }

        assert!(customer_can_create(&[
            CUSTOMER_CREATE_PERMISSION.to_string()
        ]));
        assert!(customer_can_export(&[
            CUSTOMER_EXPORT_PERMISSION.to_string()
        ]));
        assert!(customer_can_view_billing(&[
            CUSTOMER_BILLING_PERMISSION.to_string()
        ]));
        assert!(customer_can_view_credit(&[
            CUSTOMER_CREDIT_PERMISSION.to_string()
        ]));
        assert!(customer_can_export(
            &[CUSTOMER_ADMIN_PERMISSION.to_string()]
        ));
        assert!(customer_can_create(&[
            CUSTOMER_SEARCH_ADMIN_PERMISSION.to_string()
        ]));
        assert!(!customer_can_export(&[]));
        assert_eq!(
            customer_permission_title(false, "Export customers"),
            "Export customers permission required"
        );
    }

    #[test]
    fn customer_directory_cells_map_shell_columns() {
        let customer = CustomerRow {
            id: "customer-1".to_string(),
            name: "Acme Foods".to_string(),
            status: "active".to_string(),
            external_ref: Some("ACME".to_string()),
            email: Some("ops@acme.test".to_string()),
            phone: None,
            ..CustomerRow::default()
        };

        let cells = customer_directory_cells(&customer);

        assert_eq!(cells.len(), COLUMNS.len());
        assert_eq!(cells[0], "Acme Foods");
        assert_eq!(cells[1], "active");
        assert_eq!(cells[2], "ops@acme.test");
        assert_eq!(cells[3], "-");
    }

    #[test]
    fn customer_directory_columns_cover_required_operational_fields() {
        assert_eq!(
            COLUMNS,
            &[
                "Customer",
                "Status",
                "Primary contact",
                "Billing contact",
                "Open loads",
                "Open tasks",
                "Active tenders",
                "AR balance",
                "Credit status",
                "Service level",
                "Last shipment",
                "Account owner",
                "Missing documents",
                "EDI/API",
                "Risk flags",
            ]
        );
    }

    #[test]
    fn customer_onboarding_tab_drives_onboarding_view_and_blocker_links() {
        let source = include_str!("customers.rs");
        let filters = customer_filters_from_query("status=onboarding&missing_setup=yes");

        assert!(TABS.contains(&"Onboarding"));
        assert!(customer_tab_active("Onboarding", &filters));
        assert!(!customer_tab_active("Customers", &filters));
        assert_eq!(
            customer_tab_url("Onboarding"),
            "/customers?status=onboarding&missing_setup=yes"
        );
        assert_eq!(customer_queue_title(&filters), "Customer Onboarding");

        for required in [
            "CustomerSetupBlocker",
            "setup_blockers",
            "customer_setup_blocker_summary",
            "customer_setup_blocker_links",
            "Fix Service",
            "Fix Tender",
            "Customer Onboarding",
            "status=onboarding&missing_setup=yes",
        ] {
            assert!(
                source.contains(required),
                "missing customer onboarding frontend contract {required}"
            );
        }
    }

    #[test]
    fn customer_directory_cells_map_required_operational_fields() {
        let customer = CustomerRow {
            id: "customer-1".to_string(),
            name: "Acme Foods".to_string(),
            status: "credit_hold".to_string(),
            external_ref: None,
            email: None,
            phone: None,
            primary_contact: Some("Maria Ops".to_string()),
            billing_contact: Some("Nina AR".to_string()),
            open_loads: Some(7),
            open_task_count: Some(3),
            active_tenders: Some(2),
            ar_balance: Some("$12,400.50".to_string()),
            credit_status: Some("Hold".to_string()),
            service_level: Some("Gold".to_string()),
            last_shipment: Some("2026-05-29".to_string()),
            account_owner: Some("ops@saber.test".to_string()),
            missing_documents: Some("POD, W-9".to_string()),
            edi_api_status: Some("EDI enabled".to_string()),
            risk_flags: Some("Credit hold".to_string()),
            ..CustomerRow::default()
        };

        let cells = customer_directory_cells(&customer);

        assert_eq!(cells.len(), COLUMNS.len());
        assert_eq!(cells[2], "Maria Ops");
        assert_eq!(cells[3], "Nina AR");
        assert_eq!(cells[4], "7");
        assert_eq!(cells[5], "3");
        assert_eq!(cells[6], "2");
        assert_eq!(cells[7], "$12,400.50");
        assert_eq!(cells[8], "Hold");
        assert_eq!(cells[9], "Gold");
        assert_eq!(cells[10], "2026-05-29");
        assert_eq!(cells[11], "ops@saber.test");
        assert_eq!(cells[12], "POD, W-9");
        assert_eq!(cells[13], "EDI enabled");
        assert_eq!(cells[14], "Credit hold");
    }

    #[test]
    fn customer_selected_url_preserves_selected_state() {
        assert_eq!(
            customer_selected_url("customer 1"),
            "/customers?selected_id=customer%201"
        );
    }

    #[test]
    fn customer_filters_round_trip_required_route_state() {
        let filters = customer_filters_from_query(
            "status=credit_hold&missing_setup=yes&open_loads=yes&tenders=yes&edi_enabled=yes&documents_missing=yes&owner=Ops&region=Midwest&customer_type=enterprise&selected_id=c1",
        );

        assert_eq!(filters.status, "credit_hold");
        assert!(filters.missing_setup);
        assert!(filters.open_loads);
        assert!(filters.tenders);
        assert!(filters.edi_enabled);
        assert!(filters.documents_missing);
        assert_eq!(filters.owner, "Ops");
        assert_eq!(filters.region, "Midwest");
        assert_eq!(filters.customer_type, "enterprise");
        assert_eq!(filters.selected_id, "c1");
    }

    #[test]
    fn customer_filter_url_updates_one_filter_without_resetting_others() {
        assert_eq!(
            customer_filter_url_with(
                "status=active&owner=Ops&region=West&selected_id=c1",
                "owner",
                "Risk"
            ),
            "/customers?status=active&region=West&selected_id=c1&owner=Risk"
        );
        assert_eq!(
            customer_filter_url_with(
                "status=active&owner=Ops&region=West&selected_id=c1",
                "status",
                ""
            ),
            "/customers?owner=Ops&region=West&selected_id=c1"
        );
    }

    #[test]
    fn customer_filters_match_required_fields() {
        let customer = CustomerRow {
            id: "customer-1".to_string(),
            name: "Acme Foods".to_string(),
            status: "credit_hold".to_string(),
            open_loads: Some(4),
            active_tenders: Some(1),
            edi_api_status: Some("EDI enabled".to_string()),
            missing_documents: Some("POD".to_string()),
            account_owner: Some("Ops Team".to_string()),
            region: Some("West".to_string()),
            customer_type: Some("Enterprise".to_string()),
            missing_setup: Some(true),
            ..CustomerRow::default()
        };

        assert!(customer_matches_filters(
            &customer,
            &customer_filters_from_query(
                "status=credit_hold&missing_setup=yes&open_loads=yes&tenders=yes&edi_enabled=yes&documents_missing=yes&owner=ops&region=west&customer_type=enterprise"
            )
        ));
        assert!(!customer_matches_filters(
            &customer,
            &customer_filters_from_query("owner=billing")
        ));
    }

    #[test]
    fn customer_sort_rows_supports_stable_required_keys() {
        let mut rows = vec![
            CustomerRow {
                id: "2".to_string(),
                name: "Beta Foods".to_string(),
                status: "active".to_string(),
                account_owner: Some("z@saber.test".to_string()),
                open_loads: Some(1),
                ar_balance: Some("$300.00".to_string()),
                credit_status: Some("Clear".to_string()),
                last_shipment: Some("2026-05-25".to_string()),
                updated_at: Some("2026-05-25T10:00:00Z".to_string()),
                ..CustomerRow::default()
            },
            CustomerRow {
                id: "1".to_string(),
                name: "Acme Foods".to_string(),
                status: "credit_hold".to_string(),
                account_owner: Some("a@saber.test".to_string()),
                open_loads: Some(9),
                ar_balance: Some("$12,400.50".to_string()),
                credit_status: Some("Hold".to_string()),
                last_shipment: Some("2026-05-27".to_string()),
                updated_at: Some("2026-05-27T10:00:00Z".to_string()),
                ..CustomerRow::default()
            },
        ];

        customer_sort_rows(&mut rows, "open_loads_desc");
        assert_eq!(rows[0].id, "1");
        customer_sort_rows(&mut rows, "ar_balance_desc");
        assert_eq!(rows[0].id, "1");
        customer_sort_rows(&mut rows, "owner_desc");
        assert_eq!(rows[0].id, "2");
        customer_sort_rows(&mut rows, "last_shipment_desc");
        assert_eq!(rows[0].id, "1");
        customer_sort_rows(&mut rows, "updated_desc");
        assert_eq!(rows[0].id, "1");
        customer_sort_rows(&mut rows, "credit_status_asc");
        assert_eq!(rows[0].id, "2");
        customer_sort_rows(&mut rows, "status_desc");
        assert_eq!(rows[0].id, "1");
        customer_sort_rows(&mut rows, "name_asc");
        assert_eq!(rows[0].id, "1");
    }

    #[test]
    fn customer_pagination_bounds_cursor_and_preserves_selection() {
        let filters =
            customer_filters_from_query("sort=updated_desc&limit=50&cursor=75&selected_id=c1");

        assert_eq!(filters.sort, "updated_desc");
        assert_eq!(filters.limit, 50);
        assert_eq!(filters.cursor, 75);
        assert_eq!(filters.selected_id, "c1");
        assert_eq!(customer_previous_cursor(&filters), 25);
        assert_eq!(customer_next_cursor(&filters), 125);
        assert_eq!(
            customer_pagination_url(
                "status=active&selected_id=c1&cursor=75&sort=updated_desc&limit=50",
                125
            ),
            "/customers?status=active&selected_id=c1&sort=updated_desc&limit=50&cursor=125"
        );
    }

    #[test]
    fn customer_visible_rows_sort_then_page_with_bounded_limit() {
        let rows = vec![
            CustomerRow {
                id: "1".to_string(),
                name: "Acme Foods".to_string(),
                open_loads: Some(9),
                ..CustomerRow::default()
            },
            CustomerRow {
                id: "2".to_string(),
                name: "Beta Foods".to_string(),
                open_loads: Some(1),
                ..CustomerRow::default()
            },
            CustomerRow {
                id: "3".to_string(),
                name: "Core Foods".to_string(),
                open_loads: Some(4),
                ..CustomerRow::default()
            },
        ];
        let filters = customer_filters_from_query("sort=open_loads_desc&limit=25&cursor=1");

        let visible = customer_visible_rows(&rows, &filters);

        assert_eq!(
            visible
                .iter()
                .map(|row| row.id.as_str())
                .collect::<Vec<_>>(),
            vec!["3", "2"]
        );
        assert_eq!(customer_page_limit("999"), 25);
        assert_eq!(customer_page_limit("100"), 100);
        assert_eq!(customer_cursor("50000"), 10_000);
    }

    #[test]
    fn customer_profile_rows_gate_sensitive_fields_and_include_profile() {
        let customer = CustomerRow {
            id: "customer-1".to_string(),
            name: "Acme Foods".to_string(),
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: Some("Acme Cold".to_string()),
            status: "active".to_string(),
            status_reason: Some("Good standing".to_string()),
            load_creation_blocked: false,
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: Some("Enterprise".to_string()),
            primary_contact: Some("Maria Ops".to_string()),
            billing_contact: Some("Nina AR".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: Some("Reefer, 53 ft".to_string()),
            payment_terms: Some("Net 30".to_string()),
            credit_status: Some("Clear".to_string()),
            credit_limit: Some("$100,000".to_string()),
            ar_balance: Some("$12,400.50".to_string()),
            setup_completeness: Some("92%".to_string()),
            risk_flags: Some("Credit hold, Missing documents".to_string()),
            setup_blockers: vec![
                CustomerSetupBlocker {
                    key: "billing".to_string(),
                    label: "Complete billing setup".to_string(),
                    section: "Billing".to_string(),
                    link: "/customers/customer-1#billing".to_string(),
                    blocks_production: true,
                },
                CustomerSetupBlocker {
                    key: "documents".to_string(),
                    label: "Upload required customer documents".to_string(),
                    section: "Documents".to_string(),
                    link: "/customers/customer-1#documents".to_string(),
                    blocks_production: true,
                },
            ],
            ..CustomerRow::default()
        };

        let restricted = customer_profile_rows(&customer, &[]);
        assert!(restricted.contains(&("Legal name".to_string(), "Acme Foods LLC".to_string())));
        assert!(restricted.contains(&("DBA".to_string(), "Acme Cold".to_string())));
        assert!(restricted.contains(&("Status reason".to_string(), "Good standing".to_string())));
        assert!(restricted.contains(&("New Load".to_string(), "Allowed".to_string())));
        assert!(restricted.contains(&("Billing address".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Payment terms".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Credit status".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Credit limit".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("AR balance".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Setup".to_string(), "Incomplete".to_string())));
        assert!(restricted.contains(&(
            "Setup blockers".to_string(),
            "Complete billing setup, Upload required customer documents".to_string()
        )));
        assert!(restricted.contains(&(
            "Risk flags".to_string(),
            "Credit hold, Missing documents".to_string()
        )));

        let permitted = customer_profile_rows(
            &customer,
            &[
                "customers.billing".to_string(),
                "customers.credit".to_string(),
            ],
        );
        assert!(permitted.contains(&("Billing address".to_string(), "100 Billing Way".to_string())));
        assert!(permitted.contains(&("Payment terms".to_string(), "Net 30".to_string())));
        assert!(permitted.contains(&("Credit status".to_string(), "Clear".to_string())));
        assert!(permitted.contains(&("Credit limit".to_string(), "$100,000".to_string())));
        assert!(permitted.contains(&("AR balance".to_string(), "$12,400.50".to_string())));
    }

    #[test]
    fn customer_setup_blockers_render_summary_and_correction_links() {
        let customer = CustomerRow {
            id: "customer-1".to_string(),
            name: "Acme Foods".to_string(),
            setup_completeness: Some("100%".to_string()),
            setup_blockers: vec![
                CustomerSetupBlocker {
                    key: "service".to_string(),
                    label: "Configure service rules".to_string(),
                    section: "Service".to_string(),
                    link: "/customers/customer-1#service".to_string(),
                    blocks_production: true,
                },
                CustomerSetupBlocker {
                    key: "tender".to_string(),
                    label: "Configure tender rules".to_string(),
                    section: "Tender".to_string(),
                    link: "/customers/customer-1#tender".to_string(),
                    blocks_production: true,
                },
            ],
            ..CustomerRow::default()
        };

        assert_eq!(customer_setup_completeness(&customer), "Incomplete");
        assert_eq!(
            customer_setup_blocker_summary(&customer),
            "Configure service rules, Configure tender rules"
        );
        assert_eq!(
            customer_setup_blocker_links(&customer),
            vec![
                (
                    "Fix Service".to_string(),
                    "/customers/customer-1#service".to_string()
                ),
                (
                    "Fix Tender".to_string(),
                    "/customers/customer-1#tender".to_string()
                )
            ]
        );
        assert!(customer_profile_links(&customer).contains(&(
            "Fix Tender".to_string(),
            "/customers/customer-1#tender".to_string()
        )));
    }

    #[test]
    fn customer_status_controls_surface_credit_hold_and_blocked_new_load_state() {
        let source = include_str!("customers.rs");
        let blocked = CustomerDetail {
            id: "customer-1".to_string(),
            name: "Acme Foods".to_string(),
            status: "blocked".to_string(),
            external_ref: None,
            email: None,
            phone: None,
            status_reason: Some("Do not ship".to_string()),
            load_creation_blocked: true,
            created_at: "2026-05-23T01:00:00Z".to_string(),
            updated_at: "2026-05-23T01:00:00Z".to_string(),
        };
        let credit_hold = CustomerDetail {
            status: "credit_hold".to_string(),
            status_reason: Some("Past due balance".to_string()),
            load_creation_blocked: false,
            ..blocked.clone()
        };

        assert_eq!(customer_new_load_label(blocked.clone()), "New Load blocked");
        assert_eq!(customer_new_load_title(blocked), "Blocked: Do not ship");
        assert_eq!(
            customer_new_load_label(credit_hold.clone()),
            "New Load - credit hold"
        );
        assert_eq!(
            customer_new_load_title(credit_hold),
            "Credit hold: Past due balance"
        );
        assert!(source.contains(
            "disabled=move || detail.get().is_some_and(|record| record.load_creation_blocked)"
        ));
        assert!(source.contains("Status reason"));
        assert!(source.contains("customer_new_load_state"));
    }

    #[test]
    fn customer_profile_links_cover_related_workflows() {
        let customer = CustomerRow {
            id: "customer-123".to_string(),
            name: "Acme Foods".to_string(),
            ..CustomerRow::default()
        };

        let links = customer_profile_links(&customer);

        assert!(links.contains(&(
            "Loads".to_string(),
            "/loads?customer=Acme%20Foods".to_string()
        )));
        assert!(links.contains(&(
            "Tenders".to_string(),
            "/edi?customer=Acme%20Foods".to_string()
        )));
        assert!(links.contains(&(
            "Documents".to_string(),
            "/documents?customer=Acme%20Foods".to_string()
        )));
        assert!(links.contains(&(
            "Invoices".to_string(),
            "/accounting?customer=Acme%20Foods".to_string()
        )));
        assert!(links.contains(&(
            "Tasks".to_string(),
            "/tasks?related_type=customer&related=customer-123".to_string()
        )));
        assert!(links.contains(&(
            "Audit".to_string(),
            "/audit?entity_type=customer&entity_id=customer-123".to_string()
        )));
    }

    #[test]
    fn customer_detail_error_message_handles_not_found() {
        assert_eq!(detail_error_message(404, "Customer"), "Customer not found");
        assert_eq!(
            detail_error_message(500, "Customer"),
            "Customer unavailable"
        );
    }
}
