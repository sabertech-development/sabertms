use chrono::{DateTime, Utc};
use gloo_net::http::Request;
use gloo_timers::callback::Timeout;
use leptos::*;
use leptos_router::{use_navigate, use_query_map};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;

const EDI_TENDER_TABLE_ROUTE: &str = "/api/loadboard/loads/tenders";
const EDI_SESSION_ROUTE: &str = "/api/auth/session";
const EDI_SEARCH_DEBOUNCE_MS: u32 = 350;
const EDI_BROAD_EMPTY_SEARCH_ROW_LIMIT: usize = 250;

const EDI_TENDER_TABS: &[&str] = &[
    "Incoming",
    "Pending Review",
    "Accepted",
    "Rejected",
    "Response Issues",
];

const EDI_WORKSPACE_SCOPE: &str = "workspace";

#[cfg(test)]
const EDI_COMMAND_CONTROLS: &[EdiCommandControl] = &[
    EdiCommandControl::filter("q", "Search"),
    EdiCommandControl::filter("status", "Status"),
    EdiCommandControl::filter("customer", "Customer"),
    EdiCommandControl::filter("partner", "Partner"),
    EdiCommandControl::filter("date_range", "Date"),
    EdiCommandControl::filter("deadline", "Deadline"),
    EdiCommandControl::filter("lane", "Lane"),
    EdiCommandControl::filter("mode", "Mode"),
    EdiCommandControl::filter("exception", "Exception"),
    EdiCommandControl::action("refresh", "Refresh"),
    EdiCommandControl::action("export", "Export"),
    EdiCommandControl::action("create_task", "Task"),
];

const EDI_TENDER_TABLE_COLUMNS: &[EdiTenderTableColumn] = &[
    EdiTenderTableColumn::open("tender_id", "Tender ID", 180),
    EdiTenderTableColumn::open("customer", "Customer", 190),
    EdiTenderTableColumn::open("partner", "Partner", 150),
    EdiTenderTableColumn::open("status", "Status", 125),
    EdiTenderTableColumn::open("response_deadline", "Deadline", 150),
    EdiTenderTableColumn::open("time_remaining", "Time Left", 125),
    EdiTenderTableColumn::open("origin", "Origin", 180),
    EdiTenderTableColumn::open("destination", "Destination", 180),
    EdiTenderTableColumn::open("pickup", "Pickup", 150),
    EdiTenderTableColumn::open("delivery", "Delivery", 150),
    EdiTenderTableColumn::open("mode", "Mode", 120),
    EdiTenderTableColumn::open("equipment", "Equip", 130),
    EdiTenderTableColumn::open("weight", "Weight", 120),
    EdiTenderTableColumn::open("commodity", "Commodity", 170),
    EdiTenderTableColumn::restricted("rate", "Rate", 120, "loads.accounting"),
    EdiTenderTableColumn::restricted("margin", "Margin", 120, "loads.accounting"),
    EdiTenderTableColumn::open("capacity", "Capacity", 140),
    EdiTenderTableColumn::open("pricing", "Pricing", 130),
    EdiTenderTableColumn::open("conflict", "Conflict", 140),
    EdiTenderTableColumn::open("edi_api", "EDI/API", 130),
    EdiTenderTableColumn::open("owner", "Owner", 190),
    EdiTenderTableColumn::open("source", "Source", 110),
    EdiTenderTableColumn::open("updated", "Updated", 150),
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct EdiTenderTableColumn {
    id: &'static str,
    label: &'static str,
    min_width_px: u16,
    permission: Option<&'static str>,
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct EdiCommandControl {
    id: &'static str,
    label: &'static str,
    kind: &'static str,
}

#[cfg(test)]
impl EdiCommandControl {
    const fn filter(id: &'static str, label: &'static str) -> Self {
        Self {
            id,
            label,
            kind: "filter",
        }
    }

    const fn action(id: &'static str, label: &'static str) -> Self {
        Self {
            id,
            label,
            kind: "action",
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct EdiCommandFilters {
    query: String,
    status: String,
    customer: String,
    partner: String,
    owner: String,
    date_range: String,
    deadline: String,
    pickup_window: String,
    delivery_window: String,
    lane: String,
    mode: String,
    equipment: String,
    commodity: String,
    pricing_state: String,
    capacity_state: String,
    duplicate_state: String,
    validation_state: String,
    edi_api_state: String,
    exception: String,
}

impl EdiCommandFilters {
    fn from_pairs(pairs: &[(&str, &str)]) -> Self {
        let mut filters = Self::default();
        for (key, value) in pairs {
            filters.set(key, value);
        }
        filters
    }

    fn from_query_string(query: &str) -> Self {
        let pairs = query
            .trim_start_matches('?')
            .split('&')
            .filter(|part| !part.is_empty())
            .filter_map(|part| {
                let (key, value) = part.split_once('=').unwrap_or((part, ""));
                Some((
                    urlencoding::decode(key).ok()?.to_string(),
                    urlencoding::decode(value).ok()?.to_string(),
                ))
            })
            .collect::<Vec<_>>();
        let borrowed = pairs
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
            .collect::<Vec<_>>();
        Self::from_pairs(&borrowed)
    }

    fn set(&mut self, key: &str, value: &str) {
        let value = value.trim().to_string();
        match key {
            "q" => self.query = value,
            "status" => self.status = value,
            "customer" => self.customer = value,
            "partner" => self.partner = value,
            "owner" => self.owner = value,
            "date_range" => self.date_range = value,
            "deadline" => self.deadline = value,
            "pickup_window" => self.pickup_window = value,
            "delivery_window" => self.delivery_window = value,
            "lane" => self.lane = value,
            "mode" => self.mode = value,
            "equipment" => self.equipment = value,
            "commodity" => self.commodity = value,
            "pricing_state" => self.pricing_state = value,
            "capacity_state" => self.capacity_state = value,
            "duplicate_state" => self.duplicate_state = value,
            "validation_state" => self.validation_state = value,
            "edi_api_state" => self.edi_api_state = value,
            "exception" => self.exception = value,
            _ => {}
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct EdiFilterChip {
    id: &'static str,
    label: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct EdiCommandPermissions {
    can_export: bool,
    can_create_task: bool,
}

impl EdiTenderTableColumn {
    const fn open(id: &'static str, label: &'static str, min_width_px: u16) -> Self {
        Self {
            id,
            label,
            min_width_px,
            permission: None,
        }
    }

    const fn restricted(
        id: &'static str,
        label: &'static str,
        min_width_px: u16,
        permission: &'static str,
    ) -> Self {
        Self {
            id,
            label,
            min_width_px,
            permission: Some(permission),
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct EdiTenderListResponse {
    #[serde(default)]
    tenders: Vec<EdiTenderRecord>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct EdiTenderRecord {
    id: String,
    source: String,
    customer: String,
    #[serde(default)]
    trading_partner: Option<String>,
    origin: String,
    destination: String,
    pickup_at: String,
    delivery_at: String,
    #[serde(default)]
    response_deadline_at: Option<String>,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    equipment: Option<String>,
    #[serde(default)]
    weight: Option<String>,
    #[serde(default)]
    commodity: Option<String>,
    #[serde(default)]
    rate: Option<String>,
    #[serde(default)]
    margin_estimate: Option<String>,
    #[serde(default)]
    capacity_state: Option<String>,
    #[serde(default)]
    pricing_state: Option<String>,
    #[serde(default)]
    conflict_state: Option<String>,
    #[serde(default)]
    validation_state: Option<String>,
    #[serde(default)]
    edi_api_state: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    references: Vec<String>,
    state: String,
    #[serde(default)]
    load_id: Option<String>,
    created_at: String,
    updated_at: String,
    #[serde(default)]
    route_target: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderRow {
    tender_id: String,
    customer: String,
    partner: String,
    status: String,
    response_deadline: String,
    time_remaining: String,
    origin: String,
    destination: String,
    pickup: String,
    delivery: String,
    mode: String,
    equipment: String,
    weight: String,
    commodity: String,
    rate: String,
    margin: String,
    capacity: String,
    pricing: String,
    conflict: String,
    validation: String,
    edi_api: String,
    owner: String,
    source: String,
    updated: String,
    reference_text: String,
    related_load: String,
    route_target: String,
}

impl EdiTenderRow {
    fn from_record(record: EdiTenderRecord) -> Self {
        let source = uppercase_token(&record.source);
        let response_deadline = record
            .response_deadline_at
            .as_deref()
            .map(compact_timestamp)
            .unwrap_or_else(empty_value);
        let time_remaining = record
            .response_deadline_at
            .as_deref()
            .map(time_remaining_label)
            .unwrap_or_else(empty_value);

        Self {
            tender_id: record.id.clone(),
            customer: display_text(&record.customer),
            partner: record
                .trading_partner
                .as_deref()
                .map(display_text)
                .unwrap_or_else(|| source.clone()),
            status: title_case_token(&record.state),
            response_deadline,
            time_remaining,
            origin: display_text(&record.origin),
            destination: display_text(&record.destination),
            pickup: compact_timestamp(&record.pickup_at),
            delivery: compact_timestamp(&record.delivery_at),
            mode: record
                .mode
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            equipment: record
                .equipment
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            weight: record
                .weight
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            commodity: record
                .commodity
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            rate: record
                .rate
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            margin: record
                .margin_estimate
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            capacity: record
                .capacity_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            pricing: record
                .pricing_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            conflict: record
                .conflict_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            validation: record
                .validation_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(|| "Valid".to_string()),
            edi_api: record
                .edi_api_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(|| source.clone()),
            owner: record
                .owner
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            source,
            updated: compact_timestamp(&record.updated_at),
            reference_text: edi_reference_text(&record.references),
            related_load: record
                .load_id
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            route_target: record
                .route_target
                .unwrap_or_else(|| format!("/loads/tenders/{}", record.id)),
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
struct EdiSessionResponse {
    user: Option<EdiSessionUser>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct EdiSessionUser {
    #[serde(default)]
    email: String,
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct EdiSavedView {
    id: String,
    label: String,
    filter: String,
    custom: bool,
}

#[component]
pub fn EdiPage() -> impl IntoView {
    let navigate = use_navigate();
    let query_map = use_query_map();
    let tenders = create_rw_signal(Vec::<EdiTenderRow>::new());
    let loading = create_rw_signal(true);
    let refresh_token = create_rw_signal(0_u64);
    let error = create_rw_signal(None::<String>);
    let permissions = create_rw_signal(Vec::<String>::new());
    let command_filters = create_rw_signal(EdiCommandFilters::from_query_string(
        &query_map.get_untracked().to_query_string(),
    ));
    let user_scope = create_rw_signal(EDI_WORKSPACE_SCOPE.to_string());
    let selected_view = create_rw_signal("new_tenders".to_string());
    let custom_saved_views = create_rw_signal(Vec::<EdiSavedView>::new());
    let custom_view_name = create_rw_signal(String::new());
    let auth_navigate = navigate.clone();
    let search_navigation_handle = Rc::new(RefCell::new(None::<Timeout>));

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get(EDI_SESSION_ROUTE).send().await {
                if response.ok() {
                    if let Ok(session) = response.json::<EdiSessionResponse>().await {
                        let user = session.user.unwrap_or_default();
                        let scope = edi_user_scope(&user.email);
                        permissions.set(user.permissions);
                        user_scope.set(scope.clone());
                        custom_saved_views.set(edi_load_custom_saved_views(&scope));
                        selected_view.set(edi_load_selected_view(&scope));
                    }
                }
            }
        });
    });

    create_effect(move |_| {
        let filters = EdiCommandFilters::from_query_string(&query_map.get().to_query_string());
        if command_filters.get_untracked() != filters {
            command_filters.set(filters);
        }
    });

    create_effect(move |_| {
        refresh_token.get();
        loading.set(true);
        error.set(None);
        let auth_navigate = auth_navigate.clone();

        spawn_local(async move {
            match Request::get(EDI_TENDER_TABLE_ROUTE).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<EdiTenderListResponse>().await {
                        Ok(payload) => {
                            tenders.set(
                                payload
                                    .tenders
                                    .into_iter()
                                    .map(EdiTenderRow::from_record)
                                    .collect(),
                            );
                        }
                        Err(_) => error.set(Some("EDI tenders unavailable".to_string())),
                    }
                }
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        error.set(Some("EDI tenders unavailable".to_string()));
                    }
                }
                Err(_) => error.set(Some("EDI tenders unavailable".to_string())),
            }

            loading.set(false);
        });
    });

    view! {
        <section class="feature-page edi-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"EDI / Tenders"</h1>
                </div>
                <button class="primary-action" type="button">"Import"</button>
            </header>

            <section class="feature-layout edi-layout inspector-closed">
                <section class="work-area edi-work-area">
                    <nav class="queue-tabs" aria-label="EDI tender queues">
                        {EDI_TENDER_TABS.iter().enumerate().map(|(index, tab)| view! {
                            <button type="button" class:active=move || index == 0>{*tab}</button>
                        }).collect_view()}
                    </nav>
                    <div class="grid-header">
                        <div>
                            <h2>"Tender Queue"</h2>
                            <p class="edi-route-note">{EDI_TENDER_TABLE_ROUTE}</p>
                        </div>
                    </div>
                    <div class="edi-command-bar" aria-label="EDI tender command bar">
                        <div class="edi-command-filters">
                            {let schedule_search_navigation = search_navigation_handle.clone();
                            view! {
                            <input
                                type="search"
                                aria-label="Search EDI tenders"
                                placeholder="Search"
                                prop:value=move || command_filters.get().query
                                on:input=move |event| {
                                    let mut filters = command_filters.get();
                                    filters.query = event_target_value(&event);
                                    command_filters.set(filters.clone());
                                    schedule_edi_search_navigation(
                                        schedule_search_navigation.clone(),
                                        filters,
                                    );
                                }
                            />
                            }}
                            <select
                                aria-label="Status"
                                prop:value=move || command_filters.get().status
                                on:change=move |event| {
                                    let mut filters = command_filters.get();
                                    filters.status = event_target_value(&event);
                                    command_filters.set(filters.clone());
                                    edi_replace_command_route(&filters);
                                }
                            >
                                <option value="">"Status"</option>
                                <option value="new_tenders">"New"</option>
                                <option value="pending_review">"Pending"</option>
                                <option value="accepted">"Accepted"</option>
                                <option value="rejected">"Rejected"</option>
                            </select>
                            <input
                                type="text"
                                aria-label="Customer"
                                placeholder="Customer"
                                prop:value=move || command_filters.get().customer
                                on:input=move |event| {
                                    let mut filters = command_filters.get();
                                    filters.customer = event_target_value(&event);
                                    command_filters.set(filters.clone());
                                    edi_replace_command_route(&filters);
                                }
                            />
                            <input
                                type="text"
                                aria-label="Partner"
                                placeholder="Partner"
                                prop:value=move || command_filters.get().partner
                                on:input=move |event| {
                                    let mut filters = command_filters.get();
                                    filters.partner = event_target_value(&event);
                                    command_filters.set(filters.clone());
                                    edi_replace_command_route(&filters);
                                }
                            />
                            <select
                                aria-label="Date range"
                                prop:value=move || command_filters.get().date_range
                                on:change=move |event| {
                                    let mut filters = command_filters.get();
                                    filters.date_range = event_target_value(&event);
                                    command_filters.set(filters.clone());
                                    edi_replace_command_route(&filters);
                                }
                            >
                                <option value="">"Date"</option>
                                <option value="today">"Today"</option>
                                <option value="this_week">"Week"</option>
                            </select>
                            <select
                                aria-label="Response deadline"
                                prop:value=move || command_filters.get().deadline
                                on:change=move |event| {
                                    let mut filters = command_filters.get();
                                    filters.deadline = event_target_value(&event);
                                    command_filters.set(filters.clone());
                                    edi_replace_command_route(&filters);
                                }
                            >
                                <option value="">"Deadline"</option>
                                <option value="expiring_soon">"Expiring"</option>
                                <option value="expired">"Expired"</option>
                            </select>
                            <input
                                type="text"
                                aria-label="Lane"
                                placeholder="Lane"
                                prop:value=move || command_filters.get().lane
                                on:input=move |event| {
                                    let mut filters = command_filters.get();
                                    filters.lane = event_target_value(&event);
                                    command_filters.set(filters.clone());
                                    edi_replace_command_route(&filters);
                                }
                            />
                            <select
                                aria-label="Mode"
                                prop:value=move || command_filters.get().mode
                                on:change=move |event| {
                                    let mut filters = command_filters.get();
                                    filters.mode = event_target_value(&event);
                                    command_filters.set(filters.clone());
                                    edi_replace_command_route(&filters);
                                }
                            >
                                <option value="">"Mode"</option>
                                <option value="truckload">"Truckload"</option>
                                <option value="ltl">"LTL"</option>
                                <option value="intermodal">"Intermodal"</option>
                            </select>
                            <select
                                aria-label="Exception"
                                prop:value=move || command_filters.get().exception
                                on:change=move |event| {
                                    let mut filters = command_filters.get();
                                    filters.exception = event_target_value(&event);
                                    command_filters.set(filters.clone());
                                    edi_replace_command_route(&filters);
                                }
                            >
                                <option value="">"Exception"</option>
                                <option value="needs_pricing">"Pricing"</option>
                                <option value="needs_capacity">"Capacity"</option>
                                <option value="duplicate_conflict">"Conflict"</option>
                                <option value="failed_responses">"Failed"</option>
                            </select>
                        </div>
                        <div class="edi-command-actions">
                            {move || {
                                let action_permissions = edi_command_permissions(&permissions.get());
                                view! {
                                    <button type="button" on:click=move |_| refresh_token.update(|token| *token += 1)>"Refresh"</button>
                                    <button type="button" disabled=!action_permissions.can_export>"Export"</button>
                                    <button type="button" disabled=!action_permissions.can_create_task>"Task"</button>
                                }
                            }}
                        </div>
                    </div>
                    <div class="edi-advanced-filter-panel" aria-label="Advanced EDI tender filters">
                        <input
                            type="text"
                            aria-label="Owner"
                            placeholder="Owner"
                            prop:value=move || command_filters.get().owner
                            on:input=move |event| {
                                let mut filters = command_filters.get();
                                filters.owner = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        />
                        <input
                            type="text"
                            aria-label="Pickup window"
                            placeholder="Pickup"
                            prop:value=move || command_filters.get().pickup_window
                            on:input=move |event| {
                                let mut filters = command_filters.get();
                                filters.pickup_window = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        />
                        <input
                            type="text"
                            aria-label="Delivery window"
                            placeholder="Delivery"
                            prop:value=move || command_filters.get().delivery_window
                            on:input=move |event| {
                                let mut filters = command_filters.get();
                                filters.delivery_window = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        />
                        <select
                            aria-label="Equipment"
                            prop:value=move || command_filters.get().equipment
                            on:change=move |event| {
                                let mut filters = command_filters.get();
                                filters.equipment = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            <option value="">"Equip"</option>
                            <option value="dry_van">"Dry Van"</option>
                            <option value="reefer">"Reefer"</option>
                            <option value="flatbed">"Flatbed"</option>
                        </select>
                        <input
                            type="text"
                            aria-label="Commodity"
                            placeholder="Commodity"
                            prop:value=move || command_filters.get().commodity
                            on:input=move |event| {
                                let mut filters = command_filters.get();
                                filters.commodity = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        />
                        <select
                            aria-label="Pricing state"
                            disabled=move || !edi_can_view_financials(&permissions.get())
                            prop:value=move || command_filters.get().pricing_state
                            on:change=move |event| {
                                let mut filters = command_filters.get();
                                filters.pricing_state = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            <option value="">"Pricing"</option>
                            <option value="ready">"Ready"</option>
                            <option value="needs_pricing">"Needs"</option>
                            <option value="review">"Review"</option>
                        </select>
                        <select
                            aria-label="Capacity state"
                            prop:value=move || command_filters.get().capacity_state
                            on:change=move |event| {
                                let mut filters = command_filters.get();
                                filters.capacity_state = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            <option value="">"Capacity"</option>
                            <option value="ready">"Ready"</option>
                            <option value="needs_capacity">"Needs"</option>
                            <option value="review">"Review"</option>
                        </select>
                        <select
                            aria-label="Duplicate state"
                            prop:value=move || command_filters.get().duplicate_state
                            on:change=move |event| {
                                let mut filters = command_filters.get();
                                filters.duplicate_state = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            <option value="">"Duplicate"</option>
                            <option value="clear">"Clear"</option>
                            <option value="duplicate_conflict">"Conflict"</option>
                        </select>
                        <select
                            aria-label="Validation state"
                            prop:value=move || command_filters.get().validation_state
                            on:change=move |event| {
                                let mut filters = command_filters.get();
                                filters.validation_state = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            <option value="">"Validation"</option>
                            <option value="valid">"Valid"</option>
                            <option value="validation_failed">"Failed"</option>
                            <option value="review">"Review"</option>
                        </select>
                        <select
                            aria-label="EDI/API state"
                            prop:value=move || command_filters.get().edi_api_state
                            on:change=move |event| {
                                let mut filters = command_filters.get();
                                filters.edi_api_state = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            <option value="">"EDI/API"</option>
                            <option value="parsed">"Parsed"</option>
                            <option value="failed">"Failed"</option>
                            <option value="rejected">"Rejected"</option>
                        </select>
                    </div>
                    <div class="edi-filter-chip-row" aria-label="Active EDI tender filters">
                        {move || active_edi_filter_chips(&command_filters.get(), &permissions.get()).into_iter().map(|chip| {
                            view! {
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        let filters = clear_edi_filter(command_filters.get(), chip.id);
                                        command_filters.set(filters.clone());
                                        edi_replace_command_route(&filters);
                                    }
                                >
                                    <span>{chip.label}</span>
                                    <strong>"Clear"</strong>
                                </button>
                            }
                        }).collect_view()}
                        <button
                            type="button"
                            on:click=move |_| {
                                let filters = clear_edi_filter(command_filters.get(), "all");
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            <span>"All"</span>
                            <strong>"Clear"</strong>
                        </button>
                    </div>
                    <div class="edi-saved-view-bar" aria-label="EDI tender saved views">
                        <div class="edi-saved-view-list">
                            {move || edi_all_saved_views(&custom_saved_views.get()).into_iter().map(|view| {
                                let view_id = view.id.clone();
                                let selected = selected_view;
                                let scope = user_scope;
                                view! {
                                    <button
                                        type="button"
                                        class:active=move || selected.get() == view_id
                                        on:click=move |_| {
                                            selected.set(view.id.clone());
                                            edi_save_selected_view(&scope.get(), &view.id);
                                        }
                                    >
                                        {view.label}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                        <div class="edi-save-view">
                            <input
                                type="text"
                                placeholder="View name"
                                prop:value=move || custom_view_name.get()
                                on:input=move |event| custom_view_name.set(event_target_value(&event))
                            />
                            <button
                                type="button"
                                on:click=move |_| {
                                    let label = custom_view_name.get();
                                    if let Some(view) = edi_custom_saved_view(&label, &selected_view.get()) {
                                        let mut views = custom_saved_views.get();
                                        views.retain(|existing| existing.id != view.id);
                                        views.push(view);
                                        edi_save_custom_saved_views(&user_scope.get(), &views);
                                        custom_saved_views.set(views);
                                        custom_view_name.set(String::new());
                                    }
                                }
                            >
                                "Save"
                            </button>
                        </div>
                    </div>

                    <div class="table-wrap edi-table-scroll" role="region" aria-label="EDI tender table" tabindex="0">
                        <table class="edi-tender-table">
                            <colgroup>
                                {move || edi_visible_table_columns(&permissions.get()).iter().map(|column| view! {
                                    <col style=format!("min-width: {}px; width: {}px;", column.min_width_px, column.min_width_px)/>
                                }).collect_view()}
                            </colgroup>
                            <thead>
                                <tr>
                                    {move || edi_visible_table_columns(&permissions.get()).iter().map(|column| view! {
                                        <th scope="col" data-column=column.id>{column.label}</th>
                                    }).collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                {move || edi_table_body(
                                    loading.get(),
                                    error.get(),
                                    edi_apply_command_filters(
                                        &edi_apply_saved_view_with_custom(
                                            &tenders.get(),
                                            &selected_view.get(),
                                            &custom_saved_views.get(),
                                        ),
                                        &command_filters.get(),
                                    ),
                                    edi_visible_table_columns(&permissions.get()),
                                )}
                            </tbody>
                        </table>
                    </div>
                </section>
            </section>
        </section>
    }
}

fn edi_default_saved_views() -> Vec<EdiSavedView> {
    [
        ("new_tenders", "New", "new_tenders"),
        ("pending_review", "Pending Review", "pending_review"),
        ("auto_accept", "Auto Accept", "auto_accept"),
        ("needs_pricing", "Needs Pricing", "needs_pricing"),
        ("needs_capacity", "Needs Capacity", "needs_capacity"),
        ("rejected", "Rejected", "rejected"),
        ("accepted", "Accepted", "accepted"),
        ("expiring_soon", "Expiring Soon", "expiring_soon"),
        ("failed_responses", "Failed Responses", "failed_responses"),
        (
            "duplicate_conflict",
            "Duplicate / Conflict",
            "duplicate_conflict",
        ),
    ]
    .into_iter()
    .map(|(id, label, filter)| EdiSavedView {
        id: id.to_string(),
        label: label.to_string(),
        filter: filter.to_string(),
        custom: false,
    })
    .collect()
}

fn edi_all_saved_views(custom_views: &[EdiSavedView]) -> Vec<EdiSavedView> {
    let mut views = edi_default_saved_views();
    views.extend(custom_views.iter().cloned());
    views
}

fn edi_custom_saved_view(label: &str, selected_filter: &str) -> Option<EdiSavedView> {
    let label = label.trim();
    if label.is_empty() {
        return None;
    }
    let id = format!("custom_{}", normalize_edi_saved_view_id(label));
    Some(EdiSavedView {
        id,
        label: label.chars().take(32).collect(),
        filter: selected_filter.to_string(),
        custom: true,
    })
}

fn normalize_edi_saved_view_id(value: &str) -> String {
    let normalized = value
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect::<String>();
    normalized
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

fn edi_user_scope(email: &str) -> String {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        EDI_WORKSPACE_SCOPE.to_string()
    } else {
        trimmed.to_string()
    }
}

fn edi_saved_views_storage_key(scope: &str) -> String {
    format!("sabertms.edi.saved-views.{}", edi_user_scope(scope))
}

fn edi_selected_view_storage_key(scope: &str) -> String {
    format!("sabertms.edi.selected-view.{}", edi_user_scope(scope))
}

fn edi_load_custom_saved_views(scope: &str) -> Vec<EdiSavedView> {
    let Some(storage) = browser_local_storage() else {
        return Vec::new();
    };
    storage
        .get_item(&edi_saved_views_storage_key(scope))
        .ok()
        .flatten()
        .and_then(|value| serde_json::from_str::<Vec<EdiSavedView>>(&value).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|view| {
            view.custom && !view.label.trim().is_empty() && !view.filter.trim().is_empty()
        })
        .collect()
}

fn edi_save_custom_saved_views(scope: &str, views: &[EdiSavedView]) {
    if let Some(storage) = browser_local_storage() {
        if let Ok(payload) = serde_json::to_string(views) {
            let _ = storage.set_item(&edi_saved_views_storage_key(scope), &payload);
        }
    }
}

fn edi_load_selected_view(scope: &str) -> String {
    let Some(storage) = browser_local_storage() else {
        return "new_tenders".to_string();
    };
    storage
        .get_item(&edi_selected_view_storage_key(scope))
        .ok()
        .flatten()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "new_tenders".to_string())
}

fn edi_save_selected_view(scope: &str, view_id: &str) {
    if let Some(storage) = browser_local_storage() {
        let _ = storage.set_item(&edi_selected_view_storage_key(scope), view_id);
    }
}

fn browser_local_storage() -> Option<web_sys::Storage> {
    web_sys::window().and_then(|window| window.local_storage().ok().flatten())
}

#[cfg(test)]
fn edi_apply_saved_view(rows: &[EdiTenderRow], view_id: &str) -> Vec<EdiTenderRow> {
    edi_apply_saved_view_with_custom(rows, view_id, &[])
}

fn edi_apply_saved_view_with_custom(
    rows: &[EdiTenderRow],
    view_id: &str,
    custom_views: &[EdiSavedView],
) -> Vec<EdiTenderRow> {
    let filter = edi_all_saved_views(custom_views)
        .into_iter()
        .find(|view| view.id == view_id)
        .map(|view| view.filter)
        .unwrap_or_else(|| view_id.to_string());

    rows.iter()
        .filter(|row| edi_row_matches_saved_filter(row, &filter))
        .cloned()
        .collect()
}

fn edi_row_matches_saved_filter(row: &EdiTenderRow, filter: &str) -> bool {
    match filter {
        "new_tenders" => edi_text_has_any(&row.status, &["received", "new"]),
        "pending_review" => edi_text_has_any(&row.status, &["pending", "review", "hold"]),
        "auto_accept" => {
            edi_text_has_any(&row.status, &["received", "new"])
                && edi_text_has_any(&row.pricing, &["ready", "approved"])
                && edi_text_has_any(&row.capacity, &["ready", "available", "approved"])
                && edi_text_has_any(&row.conflict, &["clear", "none"])
                && !edi_text_has_any(&row.edi_api, &["failed", "error", "rejected"])
        }
        "needs_pricing" => edi_text_has_any(&row.pricing, &["needs", "required", "review"]),
        "needs_capacity" => edi_text_has_any(&row.capacity, &["needs", "required", "review"]),
        "rejected" => edi_text_has_any(&row.status, &["rejected"]),
        "accepted" => edi_text_has_any(&row.status, &["accepted"]),
        "expiring_soon" => edi_text_has_any(&row.time_remaining, &["m", "h"]),
        "failed_responses" => edi_text_has_any(&row.edi_api, &["failed", "error", "rejected"]),
        "duplicate_conflict" => !edi_text_has_any(&row.conflict, &["clear", "none", "-"]),
        _ => true,
    }
}

fn edi_text_has_any(value: &str, needles: &[&str]) -> bool {
    let normalized = value.to_ascii_lowercase();
    needles.iter().any(|needle| normalized.contains(needle))
}

#[cfg(test)]
fn edi_command_bar_controls() -> &'static [EdiCommandControl] {
    EDI_COMMAND_CONTROLS
}

fn edi_command_permissions(permissions: &[String]) -> EdiCommandPermissions {
    EdiCommandPermissions {
        can_export: edi_has_permission(permissions, "loads.export")
            || edi_has_permission(permissions, "search.export"),
        can_create_task: edi_has_permission(permissions, "loads.read")
            || edi_has_permission(permissions, "search.read")
            || edi_has_permission(permissions, "loads.create"),
    }
}

fn edi_command_route(filters: &EdiCommandFilters) -> String {
    let pairs = [
        ("q", filters.query.as_str()),
        ("status", filters.status.as_str()),
        ("customer", filters.customer.as_str()),
        ("partner", filters.partner.as_str()),
        ("owner", filters.owner.as_str()),
        ("date_range", filters.date_range.as_str()),
        ("deadline", filters.deadline.as_str()),
        ("pickup_window", filters.pickup_window.as_str()),
        ("delivery_window", filters.delivery_window.as_str()),
        ("lane", filters.lane.as_str()),
        ("mode", filters.mode.as_str()),
        ("equipment", filters.equipment.as_str()),
        ("commodity", filters.commodity.as_str()),
        ("pricing_state", filters.pricing_state.as_str()),
        ("capacity_state", filters.capacity_state.as_str()),
        ("duplicate_state", filters.duplicate_state.as_str()),
        ("validation_state", filters.validation_state.as_str()),
        ("edi_api_state", filters.edi_api_state.as_str()),
        ("exception", filters.exception.as_str()),
    ];
    let query = pairs
        .into_iter()
        .filter(|(_, value)| !value.trim().is_empty())
        .map(|(key, value)| {
            format!(
                "{}={}",
                urlencoding::encode(key),
                urlencoding::encode(value.trim())
            )
        })
        .collect::<Vec<_>>()
        .join("&");

    if query.is_empty() {
        "/edi".to_string()
    } else {
        format!("/edi?{query}")
    }
}

fn schedule_edi_search_navigation(
    handle: Rc<RefCell<Option<Timeout>>>,
    filters: EdiCommandFilters,
) {
    if let Some(timeout) = handle.borrow_mut().take() {
        timeout.cancel();
    }

    *handle.borrow_mut() = Some(Timeout::new(EDI_SEARCH_DEBOUNCE_MS, move || {
        edi_replace_command_route(&filters);
    }));
}

fn edi_replace_command_route(filters: &EdiCommandFilters) {
    let route = edi_command_route(filters);
    if let Some(history) = web_sys::window().and_then(|window| window.history().ok()) {
        let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&route));
    }
}

fn edi_blocks_broad_empty_search(filters: &EdiCommandFilters) -> bool {
    filters.query.trim().is_empty()
        && filters.status.trim().is_empty()
        && filters.customer.trim().is_empty()
        && filters.partner.trim().is_empty()
        && filters.owner.trim().is_empty()
        && filters.date_range.trim().is_empty()
        && filters.deadline.trim().is_empty()
        && filters.pickup_window.trim().is_empty()
        && filters.delivery_window.trim().is_empty()
        && filters.lane.trim().is_empty()
        && filters.mode.trim().is_empty()
        && filters.equipment.trim().is_empty()
        && filters.commodity.trim().is_empty()
        && filters.pricing_state.trim().is_empty()
        && filters.capacity_state.trim().is_empty()
        && filters.duplicate_state.trim().is_empty()
        && filters.validation_state.trim().is_empty()
        && filters.edi_api_state.trim().is_empty()
        && filters.exception.trim().is_empty()
}

fn edi_apply_command_filters(
    rows: &[EdiTenderRow],
    filters: &EdiCommandFilters,
) -> Vec<EdiTenderRow> {
    if edi_blocks_broad_empty_search(filters) && rows.len() > EDI_BROAD_EMPTY_SEARCH_ROW_LIMIT {
        return Vec::new();
    }

    rows.iter()
        .filter(|row| edi_row_matches_command_filters(row, filters))
        .cloned()
        .collect()
}

fn edi_row_matches_command_filters(row: &EdiTenderRow, filters: &EdiCommandFilters) -> bool {
    edi_matches_query(row, &filters.query)
        && edi_matches_token(&row.status, &filters.status)
        && edi_matches_text(&row.customer, &filters.customer)
        && edi_matches_text(&row.partner, &filters.partner)
        && edi_matches_text(&row.owner, &filters.owner)
        && edi_matches_deadline(row, &filters.deadline)
        && edi_matches_text(&row.pickup, &filters.pickup_window)
        && edi_matches_text(&row.delivery, &filters.delivery_window)
        && edi_matches_lane(row, &filters.lane)
        && edi_matches_token(&row.mode, &filters.mode)
        && edi_matches_token(&row.equipment, &filters.equipment)
        && edi_matches_text(&row.commodity, &filters.commodity)
        && edi_matches_token(&row.pricing, &filters.pricing_state)
        && edi_matches_token(&row.capacity, &filters.capacity_state)
        && edi_matches_duplicate_state(row, &filters.duplicate_state)
        && edi_matches_token(&row.validation, &filters.validation_state)
        && edi_matches_token(&row.edi_api, &filters.edi_api_state)
        && edi_matches_exception(row, &filters.exception)
        && edi_matches_date_range(row, &filters.date_range)
}

fn edi_matches_query(row: &EdiTenderRow, query: &str) -> bool {
    if query.trim().is_empty() {
        return true;
    }
    let haystack = [
        row.tender_id.as_str(),
        row.customer.as_str(),
        row.partner.as_str(),
        row.origin.as_str(),
        row.destination.as_str(),
        row.commodity.as_str(),
        row.reference_text.as_str(),
        row.related_load.as_str(),
        row.owner.as_str(),
    ]
    .join(" ");
    let normalized_haystack = edi_search_text(&haystack);
    let normalized_query = edi_search_text(query);
    if normalized_haystack.contains(&normalized_query) {
        return true;
    }

    let query_parts = normalized_query.split_whitespace().collect::<Vec<_>>();
    if query_parts.iter().any(|part| part.len() <= 1) {
        return false;
    }

    query_parts
        .iter()
        .all(|part| normalized_haystack.contains(part))
}

fn edi_matches_text(value: &str, expected: &str) -> bool {
    let expected = expected.trim();
    expected.is_empty()
        || value
            .to_ascii_lowercase()
            .contains(&expected.to_ascii_lowercase())
}

fn edi_matches_token(value: &str, expected: &str) -> bool {
    let expected = expected.trim();
    if expected.is_empty() {
        return true;
    }
    normalize_edi_filter_token(value).contains(&normalize_edi_filter_token(expected))
}

fn edi_matches_lane(row: &EdiTenderRow, lane: &str) -> bool {
    if lane.trim().is_empty() {
        return true;
    }
    let lane_text = format!("{} {}", row.origin, row.destination);
    let normalized_lane = lane_text.to_ascii_lowercase();
    lane.split_whitespace()
        .all(|part| normalized_lane.contains(&part.to_ascii_lowercase()))
}

fn edi_matches_deadline(row: &EdiTenderRow, deadline: &str) -> bool {
    match deadline {
        "" => true,
        "expired" => edi_text_has_any(&row.time_remaining, &["expired"]),
        "expiring_soon" => edi_text_has_any(&row.time_remaining, &["m", "h"]),
        _ => true,
    }
}

fn edi_matches_exception(row: &EdiTenderRow, exception: &str) -> bool {
    match exception {
        "" => true,
        "needs_pricing" => edi_text_has_any(&row.pricing, &["needs", "required", "review"]),
        "needs_capacity" => edi_text_has_any(&row.capacity, &["needs", "required", "review"]),
        "duplicate_conflict" => !edi_text_has_any(&row.conflict, &["clear", "none", "-"]),
        "failed_responses" => edi_text_has_any(&row.edi_api, &["failed", "error", "rejected"]),
        _ => true,
    }
}

fn edi_matches_duplicate_state(row: &EdiTenderRow, duplicate_state: &str) -> bool {
    match duplicate_state {
        "" => true,
        "duplicate_conflict" => !edi_text_has_any(&row.conflict, &["clear", "none", "-"]),
        "clear" => edi_text_has_any(&row.conflict, &["clear", "none", "-"]),
        _ => edi_matches_token(&row.conflict, duplicate_state),
    }
}

fn edi_matches_date_range(_row: &EdiTenderRow, _date_range: &str) -> bool {
    true
}

fn active_edi_filter_chips(
    filters: &EdiCommandFilters,
    permissions: &[String],
) -> Vec<EdiFilterChip> {
    let can_view_pricing = edi_can_view_financials(permissions);
    [
        ("q", "Search", !filters.query.trim().is_empty(), true),
        ("status", "Status", !filters.status.trim().is_empty(), true),
        (
            "customer",
            "Customer",
            !filters.customer.trim().is_empty(),
            true,
        ),
        (
            "partner",
            "Partner",
            !filters.partner.trim().is_empty(),
            true,
        ),
        ("owner", "Owner", !filters.owner.trim().is_empty(), true),
        (
            "deadline",
            "Deadline",
            !filters.deadline.trim().is_empty(),
            true,
        ),
        (
            "pickup_window",
            "Pickup",
            !filters.pickup_window.trim().is_empty(),
            true,
        ),
        (
            "delivery_window",
            "Delivery",
            !filters.delivery_window.trim().is_empty(),
            true,
        ),
        ("lane", "Lane", !filters.lane.trim().is_empty(), true),
        ("mode", "Mode", !filters.mode.trim().is_empty(), true),
        (
            "equipment",
            "Equip",
            !filters.equipment.trim().is_empty(),
            true,
        ),
        (
            "commodity",
            "Commodity",
            !filters.commodity.trim().is_empty(),
            true,
        ),
        (
            "pricing_state",
            "Pricing",
            !filters.pricing_state.trim().is_empty(),
            can_view_pricing,
        ),
        (
            "capacity_state",
            "Capacity",
            !filters.capacity_state.trim().is_empty(),
            true,
        ),
        (
            "duplicate_state",
            "Duplicate",
            !filters.duplicate_state.trim().is_empty(),
            true,
        ),
        (
            "validation_state",
            "Validation",
            !filters.validation_state.trim().is_empty(),
            true,
        ),
        (
            "edi_api_state",
            "EDI/API",
            !filters.edi_api_state.trim().is_empty(),
            true,
        ),
        (
            "exception",
            "Exception",
            !filters.exception.trim().is_empty(),
            true,
        ),
    ]
    .into_iter()
    .filter(|(_, _, active, permitted)| *active && *permitted)
    .map(|(id, label, _, _)| EdiFilterChip { id, label })
    .collect()
}

fn clear_edi_filter(mut filters: EdiCommandFilters, filter_id: &str) -> EdiCommandFilters {
    if filter_id == "all" {
        return EdiCommandFilters::default();
    }

    match filter_id {
        "q" => filters.query.clear(),
        "status" => filters.status.clear(),
        "customer" => filters.customer.clear(),
        "partner" => filters.partner.clear(),
        "owner" => filters.owner.clear(),
        "date_range" => filters.date_range.clear(),
        "deadline" => filters.deadline.clear(),
        "pickup_window" => filters.pickup_window.clear(),
        "delivery_window" => filters.delivery_window.clear(),
        "lane" => filters.lane.clear(),
        "mode" => filters.mode.clear(),
        "equipment" => filters.equipment.clear(),
        "commodity" => filters.commodity.clear(),
        "pricing_state" => filters.pricing_state.clear(),
        "capacity_state" => filters.capacity_state.clear(),
        "duplicate_state" => filters.duplicate_state.clear(),
        "validation_state" => filters.validation_state.clear(),
        "edi_api_state" => filters.edi_api_state.clear(),
        "exception" => filters.exception.clear(),
        _ => {}
    }
    filters
}

fn edi_reference_text(references: &[String]) -> String {
    let value = references
        .iter()
        .map(|reference| reference.trim())
        .filter(|reference| !reference.is_empty())
        .collect::<Vec<_>>()
        .join(" ");

    if value.is_empty() {
        empty_value()
    } else {
        value
    }
}

fn edi_search_text(value: &str) -> String {
    value
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalize_edi_filter_token(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect::<String>()
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

fn edi_table_body(
    loading: bool,
    error: Option<String>,
    tenders: Vec<EdiTenderRow>,
    columns: Vec<EdiTenderTableColumn>,
) -> impl IntoView {
    if loading {
        return view! {
            <tr>
                <td colspan=columns.len().to_string() class="empty-row">"Loading tenders"</td>
            </tr>
        }
        .into_view();
    }

    if let Some(message) = error {
        return view! {
            <tr>
                <td colspan=columns.len().to_string() class="empty-row">{message}</td>
            </tr>
        }
        .into_view();
    }

    if tenders.is_empty() {
        return view! {
            <tr>
                <td colspan=columns.len().to_string() class="empty-row">"No EDI tenders"</td>
            </tr>
        }
        .into_view();
    }

    tenders
        .into_iter()
        .map(|row| {
            let columns = columns.clone();
            view! {
                <tr class="edi-tender-row">
                    {columns.into_iter().map(|column| edi_row_cell(&row, column)).collect_view()}
                </tr>
            }
        })
        .collect_view()
        .into_view()
}

fn edi_visible_table_columns(permissions: &[String]) -> Vec<EdiTenderTableColumn> {
    EDI_TENDER_TABLE_COLUMNS
        .iter()
        .copied()
        .filter(|column| {
            column
                .permission
                .map(|permission| edi_has_permission(permissions, permission))
                .unwrap_or(true)
        })
        .collect()
}

fn edi_has_permission(permissions: &[String], permission: &str) -> bool {
    permissions.iter().any(|candidate| {
        candidate == permission
            || candidate == "loads.admin"
            || candidate == "search.admin"
            || (permission == "loads.accounting" && candidate == "search.accounting")
    })
}

fn edi_can_view_financials(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.accounting")
}

fn edi_row_cell(row: &EdiTenderRow, column: EdiTenderTableColumn) -> View {
    match column.id {
        "tender_id" => view! {
            <td data-label=column.label><a href=row.route_target.clone()>{row.tender_id.clone()}</a></td>
        }
        .into_view(),
        "status" => view! {
            <td data-label=column.label><span class="edi-status-pill">{row.status.clone()}</span></td>
        }
        .into_view(),
        _ => view! { <td data-label=column.label>{edi_row_value(row, column.id)}</td> }.into_view(),
    }
}

fn edi_row_value(row: &EdiTenderRow, column_id: &str) -> String {
    match column_id {
        "customer" => row.customer.clone(),
        "partner" => row.partner.clone(),
        "response_deadline" => row.response_deadline.clone(),
        "time_remaining" => row.time_remaining.clone(),
        "origin" => row.origin.clone(),
        "destination" => row.destination.clone(),
        "pickup" => row.pickup.clone(),
        "delivery" => row.delivery.clone(),
        "mode" => row.mode.clone(),
        "equipment" => row.equipment.clone(),
        "weight" => row.weight.clone(),
        "commodity" => row.commodity.clone(),
        "rate" => row.rate.clone(),
        "margin" => row.margin.clone(),
        "capacity" => row.capacity.clone(),
        "pricing" => row.pricing.clone(),
        "conflict" => row.conflict.clone(),
        "edi_api" => row.edi_api.clone(),
        "owner" => row.owner.clone(),
        "source" => row.source.clone(),
        "updated" => row.updated.clone(),
        _ => empty_value(),
    }
}

fn display_text(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        empty_value()
    } else {
        trimmed.to_string()
    }
}

fn empty_value() -> String {
    "-".to_string()
}

fn compact_timestamp(value: &str) -> String {
    let compact = value
        .split_once('.')
        .map(|(prefix, _)| prefix)
        .unwrap_or(value)
        .trim_end_matches('Z')
        .replace('T', " ");

    if compact.len() >= 16 {
        compact[..16].to_string()
    } else {
        compact
    }
}

fn uppercase_token(value: &str) -> String {
    let token = display_text(value);
    if token == "-" {
        token
    } else {
        token.replace('_', " ").to_ascii_uppercase()
    }
}

fn title_case_token(value: &str) -> String {
    let normalized = value.trim().replace('_', " ");
    if normalized.is_empty() {
        return empty_value();
    }

    normalized
        .split_whitespace()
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

fn time_remaining_label(value: &str) -> String {
    let Ok(deadline) = DateTime::parse_from_rfc3339(value) else {
        return empty_value();
    };
    let remaining = deadline.with_timezone(&Utc) - Utc::now();
    if remaining.num_minutes() < 0 {
        return "Expired".to_string();
    }

    let hours = remaining.num_hours();
    if hours >= 24 {
        format!("{}d", hours / 24)
    } else if hours > 0 {
        format!("{hours}h")
    } else {
        format!("{}m", remaining.num_minutes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edi_tender_table_contract_uses_backend_tender_route_and_dense_columns() {
        assert_eq!(EDI_TENDER_TABLE_ROUTE, "/api/loadboard/loads/tenders");

        let labels: Vec<&str> = edi_visible_table_columns(&["loads.accounting".to_string()])
            .iter()
            .map(|column| column.label)
            .collect();

        assert_eq!(
            labels,
            vec![
                "Tender ID",
                "Customer",
                "Partner",
                "Status",
                "Deadline",
                "Time Left",
                "Origin",
                "Destination",
                "Pickup",
                "Delivery",
                "Mode",
                "Equip",
                "Weight",
                "Commodity",
                "Rate",
                "Margin",
                "Capacity",
                "Pricing",
                "Conflict",
                "EDI/API",
                "Owner",
                "Source",
                "Updated",
            ]
        );

        assert!(
            EDI_TENDER_TABLE_COLUMNS
                .iter()
                .all(|column| column.min_width_px >= 110),
            "operator columns must keep a readable minimum width"
        );
    }

    #[test]
    fn edi_tender_columns_hide_restricted_financial_fields_without_permission() {
        let labels: Vec<&str> = edi_visible_table_columns(&[])
            .iter()
            .map(|column| column.label)
            .collect();

        assert!(!labels.contains(&"Rate"));
        assert!(!labels.contains(&"Margin"));
        assert!(labels.contains(&"Capacity"));
        assert!(labels.contains(&"Pricing"));
    }

    #[test]
    fn edi_tender_rows_are_mapped_from_backend_records_without_demo_values() {
        let row = EdiTenderRow::from_record(EdiTenderRecord {
            id: "tender-123".to_string(),
            source: "edi".to_string(),
            customer: "Acme Foods".to_string(),
            trading_partner: Some("Acme 204".to_string()),
            origin: "Dallas, TX".to_string(),
            destination: "Atlanta, GA".to_string(),
            pickup_at: "2026-05-25T14:00:00Z".to_string(),
            delivery_at: "2026-05-26T09:30:00Z".to_string(),
            response_deadline_at: Some("2026-05-25T13:00:00Z".to_string()),
            mode: Some("truckload".to_string()),
            equipment: Some("dry_van".to_string()),
            weight: Some("43000".to_string()),
            commodity: Some("Frozen meals".to_string()),
            rate: Some("2450.00".to_string()),
            margin_estimate: Some("14%".to_string()),
            capacity_state: Some("needs_capacity".to_string()),
            pricing_state: Some("ready".to_string()),
            conflict_state: Some("clear".to_string()),
            validation_state: Some("valid".to_string()),
            edi_api_state: Some("parsed".to_string()),
            owner: Some("ops@sabertms.com".to_string()),
            references: vec!["ISA-88".to_string(), "BOL-42".to_string()],
            state: "received".to_string(),
            load_id: None,
            created_at: "2026-05-25T12:15:00Z".to_string(),
            updated_at: "2026-05-25T12:45:00Z".to_string(),
            route_target: Some("/loads/tenders/tender-123".to_string()),
        });

        assert_eq!(row.tender_id, "tender-123");
        assert_eq!(row.customer, "Acme Foods");
        assert_eq!(row.partner, "Acme 204");
        assert_eq!(row.status, "Received");
        assert_eq!(row.response_deadline, "2026-05-25 13:00");
        assert_eq!(row.pickup, "2026-05-25 14:00");
        assert_eq!(row.delivery, "2026-05-26 09:30");
        assert_eq!(row.mode, "Truckload");
        assert_eq!(row.equipment, "Dry Van");
        assert_eq!(row.weight, "43000");
        assert_eq!(row.commodity, "Frozen meals");
        assert_eq!(row.rate, "2450.00");
        assert_eq!(row.margin, "14%");
        assert_eq!(row.capacity, "Needs Capacity");
        assert_eq!(row.pricing, "Ready");
        assert_eq!(row.conflict, "Clear");
        assert_eq!(row.edi_api, "Parsed");
        assert_eq!(row.owner, "ops@sabertms.com");
        assert_eq!(row.updated, "2026-05-25 12:45");
        assert_eq!(row.route_target, "/loads/tenders/tender-123");
    }

    #[test]
    fn edi_tender_saved_views_include_required_operator_queues() {
        let labels: Vec<String> = edi_default_saved_views()
            .iter()
            .map(|view| view.label.clone())
            .collect();

        assert_eq!(
            labels,
            vec![
                "New".to_string(),
                "Pending Review".to_string(),
                "Auto Accept".to_string(),
                "Needs Pricing".to_string(),
                "Needs Capacity".to_string(),
                "Rejected".to_string(),
                "Accepted".to_string(),
                "Expiring Soon".to_string(),
                "Failed Responses".to_string(),
                "Duplicate / Conflict".to_string(),
            ]
        );

        assert!(
            edi_default_saved_views()
                .iter()
                .all(|view| !view.filter.is_empty() && !view.label.contains("Tenders")),
            "saved views should use compact operator-facing labels"
        );
    }

    #[test]
    fn edi_tender_saved_view_storage_keys_are_user_scoped() {
        assert_eq!(
            edi_saved_views_storage_key("ops@saber.test"),
            "sabertms.edi.saved-views.ops@saber.test"
        );
        assert_eq!(
            edi_selected_view_storage_key("ops@saber.test"),
            "sabertms.edi.selected-view.ops@saber.test"
        );
        assert_eq!(
            edi_saved_views_storage_key(""),
            "sabertms.edi.saved-views.workspace"
        );
    }

    #[test]
    fn edi_tender_saved_views_filter_backend_rows_without_demo_data() {
        let rows = vec![
            EdiTenderRow {
                tender_id: "new-1".to_string(),
                status: "Received".to_string(),
                pricing: "Ready".to_string(),
                capacity: "Ready".to_string(),
                conflict: "Clear".to_string(),
                edi_api: "Parsed".to_string(),
                response_deadline: "2099-05-25 13:00".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "pricing-1".to_string(),
                status: "Pending Review".to_string(),
                pricing: "Needs Pricing".to_string(),
                capacity: "Ready".to_string(),
                conflict: "Clear".to_string(),
                edi_api: "Parsed".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "conflict-1".to_string(),
                status: "Received".to_string(),
                pricing: "Ready".to_string(),
                capacity: "Ready".to_string(),
                conflict: "Duplicate".to_string(),
                edi_api: "Parsed".to_string(),
                ..test_edi_row()
            },
        ];

        let needs_pricing = edi_apply_saved_view(&rows, "needs_pricing");
        assert_eq!(needs_pricing.len(), 1);
        assert_eq!(needs_pricing[0].tender_id, "pricing-1");

        let conflicts = edi_apply_saved_view(&rows, "duplicate_conflict");
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].tender_id, "conflict-1");

        let auto_accept = edi_apply_saved_view(&rows, "auto_accept");
        assert_eq!(auto_accept.len(), 1);
        assert_eq!(auto_accept[0].tender_id, "new-1");
    }

    #[test]
    fn edi_tender_custom_saved_views_reuse_their_persisted_filter() {
        let rows = vec![
            EdiTenderRow {
                tender_id: "accepted-1".to_string(),
                status: "Accepted".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "received-1".to_string(),
                status: "Received".to_string(),
                ..test_edi_row()
            },
        ];
        let custom = vec![EdiSavedView {
            id: "custom_customer_accepts".to_string(),
            label: "Customer Accepts".to_string(),
            filter: "accepted".to_string(),
            custom: true,
        }];

        let filtered = edi_apply_saved_view_with_custom(&rows, "custom_customer_accepts", &custom);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].tender_id, "accepted-1");
    }

    #[test]
    fn edi_tender_command_bar_exposes_compact_required_controls() {
        let controls: Vec<&str> = edi_command_bar_controls()
            .iter()
            .map(|control| control.id)
            .collect();

        assert_eq!(
            controls,
            vec![
                "q",
                "status",
                "customer",
                "partner",
                "date_range",
                "deadline",
                "lane",
                "mode",
                "exception",
                "refresh",
                "export",
                "create_task",
            ]
        );
        assert!(
            edi_command_bar_controls()
                .iter()
                .all(|control| control.label.len() <= 11),
            "command labels must stay compact"
        );
    }

    #[test]
    fn edi_tender_command_filters_round_trip_through_url() {
        let filters = EdiCommandFilters {
            query: "ACME 204".to_string(),
            status: "pending_review".to_string(),
            customer: "Acme".to_string(),
            partner: "Partner A".to_string(),
            date_range: "this_week".to_string(),
            deadline: "expiring_soon".to_string(),
            lane: "DAL-ATL".to_string(),
            mode: "truckload".to_string(),
            exception: "needs_pricing".to_string(),
            ..Default::default()
        };

        let route = edi_command_route(&filters);
        assert!(route.starts_with("/edi?"));
        assert!(route.contains("q=ACME%20204"));
        assert!(route.contains("status=pending_review"));
        assert!(route.contains("partner=Partner%20A"));
        assert!(route.contains("exception=needs_pricing"));

        let parsed = EdiCommandFilters::from_pairs(&[
            ("q", "ACME 204"),
            ("status", "pending_review"),
            ("customer", "Acme"),
            ("partner", "Partner A"),
            ("date_range", "this_week"),
            ("deadline", "expiring_soon"),
            ("lane", "DAL-ATL"),
            ("mode", "truckload"),
            ("exception", "needs_pricing"),
        ]);
        assert_eq!(parsed, filters);
    }

    #[test]
    fn edi_tender_command_actions_are_permission_gated() {
        let no_export = edi_command_permissions(&["loads.read".to_string()]);
        assert!(!no_export.can_export);
        assert!(no_export.can_create_task);

        let export = edi_command_permissions(&["loads.export".to_string()]);
        assert!(export.can_export);

        let admin = edi_command_permissions(&["search.admin".to_string()]);
        assert!(admin.can_export);
        assert!(admin.can_create_task);
    }

    #[test]
    fn edi_tender_command_filters_apply_to_backend_rows() {
        let rows = vec![
            EdiTenderRow {
                tender_id: "edi-1".to_string(),
                customer: "Acme Foods".to_string(),
                partner: "Partner A".to_string(),
                status: "Pending Review".to_string(),
                origin: "Dallas, TX".to_string(),
                destination: "Atlanta, GA".to_string(),
                mode: "Truckload".to_string(),
                pricing: "Needs Pricing".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "edi-2".to_string(),
                customer: "Beta Retail".to_string(),
                partner: "Partner B".to_string(),
                status: "Accepted".to_string(),
                origin: "Austin, TX".to_string(),
                destination: "Denver, CO".to_string(),
                mode: "Intermodal".to_string(),
                pricing: "Ready".to_string(),
                ..test_edi_row()
            },
        ];
        let filters = EdiCommandFilters {
            query: "acme".to_string(),
            status: "pending_review".to_string(),
            partner: "Partner A".to_string(),
            lane: "Dallas Atlanta".to_string(),
            mode: "truckload".to_string(),
            exception: "needs_pricing".to_string(),
            ..Default::default()
        };

        let filtered = edi_apply_command_filters(&rows, &filters);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].tender_id, "edi-1");
    }

    #[test]
    fn edi_tender_search_matches_reference_control_related_load_lane_and_owner() {
        let rows = vec![
            EdiTenderRow {
                tender_id: "edi-1".to_string(),
                customer: "Acme Foods".to_string(),
                partner: "Partner A".to_string(),
                origin: "Dallas, TX".to_string(),
                destination: "Atlanta, GA".to_string(),
                commodity: "Frozen meals".to_string(),
                owner: "edi.ops@sabertms.com".to_string(),
                reference_text: "BOL-42 ISA-000088".to_string(),
                related_load: "LD-7788".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "edi-2".to_string(),
                customer: "Beta Retail".to_string(),
                partner: "Partner B".to_string(),
                origin: "Austin, TX".to_string(),
                destination: "Denver, CO".to_string(),
                commodity: "Dry goods".to_string(),
                owner: "capacity@sabertms.com".to_string(),
                reference_text: "PO-19".to_string(),
                related_load: "-".to_string(),
                ..test_edi_row()
            },
        ];

        for query in [
            "edi-1",
            "Acme",
            "Partner A",
            "Dallas Atlanta",
            "Frozen",
            "BOL-42",
            "ISA-000088",
            "LD-7788",
            "edi.ops",
        ] {
            let filtered = edi_apply_command_filters(
                &rows,
                &EdiCommandFilters {
                    query: query.to_string(),
                    ..Default::default()
                },
            );
            assert_eq!(filtered.len(), 1, "query {query} should match one tender");
            assert_eq!(filtered[0].tender_id, "edi-1");
        }
    }

    #[test]
    fn edi_tender_search_url_omits_empty_query_and_blocks_unfiltered_broad_search() {
        assert_eq!(edi_command_route(&EdiCommandFilters::default()), "/edi");
        assert!(!edi_command_route(&EdiCommandFilters::default()).contains("q="));
        assert!(edi_blocks_broad_empty_search(&EdiCommandFilters::default()));

        let filtered = EdiCommandFilters {
            status: "pending_review".to_string(),
            ..Default::default()
        };
        assert!(!edi_blocks_broad_empty_search(&filtered));
        assert_eq!(edi_command_route(&filtered), "/edi?status=pending_review");
    }

    #[test]
    fn edi_tender_search_input_is_debounced_before_url_navigation() {
        let source = include_str!("edi.rs");

        assert!(source.contains("Timeout::new(350"));
        assert!(source.contains("schedule_edi_search_navigation"));
        assert!(source.contains("let schedule_search_navigation"));
        assert!(source.contains("on:input"));
    }

    #[test]
    fn edi_tender_advanced_filters_round_trip_chips_and_clear_actions() {
        let filters = EdiCommandFilters {
            status: "pending_review".to_string(),
            customer: "Acme".to_string(),
            partner: "Partner A".to_string(),
            owner: "ops@sabertms.com".to_string(),
            deadline: "expiring_soon".to_string(),
            pickup_window: "2026-05-25".to_string(),
            delivery_window: "2026-05-26".to_string(),
            lane: "Dallas Atlanta".to_string(),
            mode: "truckload".to_string(),
            equipment: "dry_van".to_string(),
            commodity: "Frozen".to_string(),
            pricing_state: "needs_pricing".to_string(),
            capacity_state: "needs_capacity".to_string(),
            duplicate_state: "duplicate_conflict".to_string(),
            validation_state: "validation_failed".to_string(),
            edi_api_state: "failed".to_string(),
            exception: "failed_responses".to_string(),
            ..Default::default()
        };

        let route = edi_command_route(&filters);
        assert!(route.contains("owner=ops%40sabertms.com"));
        assert!(route.contains("pickup_window=2026-05-25"));
        assert!(route.contains("delivery_window=2026-05-26"));
        assert!(route.contains("equipment=dry_van"));
        assert!(route.contains("commodity=Frozen"));
        assert!(route.contains("pricing_state=needs_pricing"));
        assert!(route.contains("capacity_state=needs_capacity"));
        assert!(route.contains("duplicate_state=duplicate_conflict"));
        assert!(route.contains("validation_state=validation_failed"));
        assert!(route.contains("edi_api_state=failed"));
        assert_eq!(
            EdiCommandFilters::from_query_string(route.trim_start_matches("/edi?")),
            filters
        );

        let chips = active_edi_filter_chips(&filters, &["loads.accounting".to_string()]);
        assert_eq!(
            chips
                .iter()
                .map(|chip| (chip.id, chip.label))
                .collect::<Vec<_>>(),
            vec![
                ("status", "Status"),
                ("customer", "Customer"),
                ("partner", "Partner"),
                ("owner", "Owner"),
                ("deadline", "Deadline"),
                ("pickup_window", "Pickup"),
                ("delivery_window", "Delivery"),
                ("lane", "Lane"),
                ("mode", "Mode"),
                ("equipment", "Equip"),
                ("commodity", "Commodity"),
                ("pricing_state", "Pricing"),
                ("capacity_state", "Capacity"),
                ("duplicate_state", "Duplicate"),
                ("validation_state", "Validation"),
                ("edi_api_state", "EDI/API"),
                ("exception", "Exception"),
            ]
        );

        let cleared = clear_edi_filter(filters.clone(), "equipment");
        assert!(cleared.equipment.is_empty());
        assert_eq!(cleared.customer, filters.customer);
        assert_eq!(
            clear_edi_filter(filters, "all"),
            EdiCommandFilters::default()
        );
    }

    #[test]
    fn edi_tender_advanced_filters_apply_to_backend_rows_and_hide_restricted_chips() {
        let rows = vec![
            EdiTenderRow {
                tender_id: "edi-advanced-1".to_string(),
                customer: "Acme Foods".to_string(),
                partner: "Partner A".to_string(),
                status: "Pending Review".to_string(),
                response_deadline: "2026-05-25 14:00".to_string(),
                time_remaining: "45m".to_string(),
                origin: "Dallas, TX".to_string(),
                destination: "Atlanta, GA".to_string(),
                pickup: "2026-05-25 18:00".to_string(),
                delivery: "2026-05-26 08:00".to_string(),
                mode: "Truckload".to_string(),
                equipment: "Dry Van".to_string(),
                commodity: "Frozen meals".to_string(),
                pricing: "Needs Pricing".to_string(),
                capacity: "Needs Capacity".to_string(),
                conflict: "Duplicate".to_string(),
                validation: "Validation Failed".to_string(),
                edi_api: "Failed".to_string(),
                owner: "ops@sabertms.com".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "edi-advanced-2".to_string(),
                customer: "Beta Retail".to_string(),
                partner: "Partner B".to_string(),
                status: "Accepted".to_string(),
                response_deadline: "2026-05-27 14:00".to_string(),
                time_remaining: "2d".to_string(),
                origin: "Austin, TX".to_string(),
                destination: "Denver, CO".to_string(),
                pickup: "2026-05-28 18:00".to_string(),
                delivery: "2026-05-29 08:00".to_string(),
                mode: "Intermodal".to_string(),
                equipment: "Reefer".to_string(),
                commodity: "Dry goods".to_string(),
                pricing: "Ready".to_string(),
                capacity: "Ready".to_string(),
                conflict: "Clear".to_string(),
                validation: "Valid".to_string(),
                edi_api: "Parsed".to_string(),
                owner: "capacity@sabertms.com".to_string(),
                ..test_edi_row()
            },
        ];
        let filters = EdiCommandFilters {
            status: "pending_review".to_string(),
            owner: "ops@sabertms.com".to_string(),
            pickup_window: "2026-05-25".to_string(),
            delivery_window: "2026-05-26".to_string(),
            lane: "Dallas Atlanta".to_string(),
            equipment: "dry_van".to_string(),
            commodity: "Frozen".to_string(),
            pricing_state: "needs_pricing".to_string(),
            capacity_state: "needs_capacity".to_string(),
            duplicate_state: "duplicate_conflict".to_string(),
            validation_state: "validation_failed".to_string(),
            edi_api_state: "failed".to_string(),
            ..Default::default()
        };

        let filtered = edi_apply_command_filters(&rows, &filters);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].tender_id, "edi-advanced-1");

        let restricted = active_edi_filter_chips(&filters, &[]);
        assert!(!restricted.iter().any(|chip| chip.id == "pricing_state"));
        assert!(restricted.iter().any(|chip| chip.id == "capacity_state"));
    }

    #[test]
    fn edi_tender_advanced_filters_have_compact_enterprise_controls() {
        let source = include_str!("edi.rs");
        let styles = include_str!("../../styles.css");

        assert!(source.contains("edi-advanced-filter-panel"));
        assert!(source.contains("aria-label=\"Owner\""));
        assert!(source.contains("aria-label=\"Pickup window\""));
        assert!(source.contains("aria-label=\"Delivery window\""));
        assert!(source.contains("aria-label=\"Equipment\""));
        assert!(source.contains("aria-label=\"Commodity\""));
        assert!(source.contains("aria-label=\"Pricing state\""));
        assert!(source.contains("aria-label=\"Capacity state\""));
        assert!(source.contains("aria-label=\"Duplicate state\""));
        assert!(source.contains("aria-label=\"Validation state\""));
        assert!(source.contains("aria-label=\"EDI/API state\""));
        assert!(source.contains("active_edi_filter_chips"));
        assert!(source.contains("clear_edi_filter"));
        assert!(styles.contains(".edi-filter-chip-row"));
        assert!(styles.contains(".edi-advanced-filter-panel"));
    }

    fn test_edi_row() -> EdiTenderRow {
        EdiTenderRow {
            tender_id: "tender".to_string(),
            customer: "Customer".to_string(),
            partner: "Partner".to_string(),
            status: "Received".to_string(),
            response_deadline: "-".to_string(),
            time_remaining: "-".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            pickup: "-".to_string(),
            delivery: "-".to_string(),
            mode: "Truckload".to_string(),
            equipment: "Dry Van".to_string(),
            weight: "-".to_string(),
            commodity: "-".to_string(),
            rate: "-".to_string(),
            margin: "-".to_string(),
            capacity: "Ready".to_string(),
            pricing: "Ready".to_string(),
            conflict: "Clear".to_string(),
            validation: "Valid".to_string(),
            edi_api: "Parsed".to_string(),
            owner: "-".to_string(),
            source: "EDI".to_string(),
            updated: "-".to_string(),
            reference_text: "-".to_string(),
            related_load: "-".to_string(),
            route_target: "/loads/tenders/tender".to_string(),
        }
    }
}
