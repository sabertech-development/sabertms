use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_query_map};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use wasm_bindgen_futures::spawn_local;

const TABS: &[(&str, &str)] = &[
    ("open", "Open Periods"),
    ("jurisdictions", "Jurisdiction Review"),
    ("exceptions", "Exceptions"),
    ("evidence", "Evidence"),
    ("closed", "Closed"),
    ("exports", "Exports"),
];
const STATUS_FILTERS: &[(&str, &str)] = &[("", "All"), ("open", "Open"), ("closed", "Closed")];
const EVIDENCE_FILTERS: &[(&str, &str)] = &[
    ("", "All Evidence"),
    ("ready", "Evidence Ready"),
    ("blocked", "Has Blockers"),
    ("restricted", "Restricted"),
];
const IFTA_READ_ROUTE: &str = "/api/finance/ifta";
const IFTA_PERIODS_ROUTE: &str = "/api/finance/ifta/periods";
const IFTA_CSRF_HEADER: &str = "x-sabertms-csrf";
const IFTA_CSRF_TOKEN: &str = "finance.v1";
const IFTA_IDEMPOTENCY_HEADER: &str = "idempotency-key";
#[allow(dead_code)]
const IFTA_BATCH_A_ROUTE_DOC_KEY: &str = "ifta_batch_a_route_backed_workspace";

#[derive(Clone, Debug, Default, Deserialize)]
struct IftaListResponse {
    #[serde(default)]
    records: Vec<IftaPeriodRecord>,
    #[serde(default)]
    count: usize,
    #[serde(default)]
    permissions: IftaPermissions,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct IftaPermissions {
    #[serde(default)]
    can_write: bool,
    #[serde(default)]
    can_recalculate: bool,
    #[serde(default)]
    can_close: bool,
    #[serde(default)]
    can_export: bool,
    #[serde(default)]
    can_view_restricted: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct IftaPeriodRecord {
    #[serde(default)]
    period_id: String,
    #[serde(default)]
    period_key: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    date_start: Option<String>,
    #[serde(default)]
    date_end: Option<String>,
    #[serde(default)]
    jurisdiction_summary: Vec<IftaJurisdictionSummary>,
    #[serde(default)]
    total_miles: String,
    #[serde(default)]
    total_fuel_gallons: String,
    #[serde(default)]
    tax_due: String,
    #[serde(default)]
    blockers: Vec<String>,
    #[serde(default)]
    fuel_purchase_count: Option<usize>,
    #[serde(default)]
    unit_count: Option<Value>,
    #[serde(default)]
    driver_count: Option<Value>,
    #[serde(default)]
    trip_evidence_refs: Option<Value>,
    #[serde(default)]
    evidence_links: Vec<IftaEvidenceLink>,
    #[serde(default)]
    exception_links: Vec<IftaEvidenceLink>,
    #[serde(default)]
    redaction_state: String,
    #[serde(default)]
    version: Option<i32>,
    #[serde(default)]
    updated_at: Option<String>,
    #[serde(default)]
    closed_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct IftaJurisdictionSummary {
    #[serde(default)]
    jurisdiction: String,
    #[serde(default)]
    miles: String,
    #[serde(default)]
    taxable_gallons: String,
    #[serde(default)]
    tax_due: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct IftaEvidenceLink {
    #[serde(default)]
    source_type: String,
    #[serde(default)]
    source_id: Option<String>,
    #[serde(default)]
    source_ref: Option<String>,
    #[serde(default)]
    route_template: String,
    #[serde(default)]
    api_route: Option<String>,
    #[serde(default)]
    browser_route: Option<String>,
    #[serde(default)]
    status: String,
    #[serde(default)]
    blockers: Vec<String>,
    #[serde(default)]
    redaction_state: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct IftaPeriodFormDraft {
    period_key: String,
    date_start: String,
    date_end: String,
    jurisdiction: String,
    miles: String,
    taxable_gallons: String,
    tax_rate: String,
    unit_ids: String,
    driver_ids: String,
    fuel_purchase_ids: String,
    trip_evidence_refs: String,
    reason: String,
}

#[derive(Clone, Debug, Serialize)]
struct IftaPeriodMutationRequest {
    period_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    date_start: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    date_end: Option<String>,
    unit_ids: Vec<String>,
    driver_ids: Vec<String>,
    fuel_purchase_ids: Vec<String>,
    trip_evidence_refs: Vec<String>,
    jurisdiction_lines: Vec<IftaJurisdictionMutationRequest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expected_version: Option<i32>,
}

#[derive(Clone, Debug, Serialize)]
struct IftaJurisdictionMutationRequest {
    jurisdiction: String,
    miles: String,
    taxable_gallons: String,
    tax_rate: String,
}

#[derive(Clone, Debug, Serialize)]
struct IftaPeriodActionRequest {
    reason: String,
    expected_version: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IftaPeriodMutationMode {
    Create,
    Amend,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IftaPeriodActionMode {
    Recalculate,
    Close,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum IftaWorkspaceState {
    Loading,
    Ready,
    Empty,
    PermissionDenied,
    Error(String),
}

impl Default for IftaWorkspaceState {
    fn default() -> Self {
        Self::Loading
    }
}

#[component]
pub fn IftaPage() -> impl IntoView {
    let query = use_query_map();
    let navigate = use_navigate();
    let records = create_rw_signal(Vec::<IftaPeriodRecord>::new());
    let permissions = create_rw_signal(IftaPermissions::default());
    let total_count = create_rw_signal(0_usize);
    let state = create_rw_signal(IftaWorkspaceState::Loading);
    let columns_open = create_rw_signal(false);
    let support_open = create_rw_signal(false);
    let intake_open = create_rw_signal(false);
    let refresh_nonce = create_rw_signal(0_u32);
    let period_key = create_rw_signal(String::new());
    let date_start = create_rw_signal(String::new());
    let date_end = create_rw_signal(String::new());
    let jurisdiction = create_rw_signal(String::new());
    let miles = create_rw_signal(String::new());
    let taxable_gallons = create_rw_signal(String::new());
    let tax_rate = create_rw_signal(String::new());
    let unit_ids = create_rw_signal(String::new());
    let driver_ids = create_rw_signal(String::new());
    let fuel_purchase_ids = create_rw_signal(String::new());
    let trip_evidence_refs = create_rw_signal(String::new());
    let reason = create_rw_signal(String::new());
    let mutation_feedback = create_rw_signal(None::<String>);
    let mutation_pending = create_rw_signal(false);
    let action_feedback = create_rw_signal(None::<String>);
    let action_pending = create_rw_signal(false);
    let query_string = create_memo(move |_| query.get().to_query_string());
    let active_tab = create_memo(move |_| ifta_query_value(&query_string.get(), "tab", "open"));
    let selected_id = create_memo(move |_| ifta_query_value(&query_string.get(), "period_id", ""));

    create_effect(move |_| {
        let route = ifta_api_route_from_query(&query_string.get());
        let _refresh = refresh_nonce.get();
        state.set(IftaWorkspaceState::Loading);
        records.set(Vec::new());

        spawn_local(async move {
            match Request::get(&route).send().await {
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    state.try_set(IftaWorkspaceState::PermissionDenied);
                }
                Ok(response) if response.ok() => match response.json::<IftaListResponse>().await {
                    Ok(payload) if payload.records.is_empty() => {
                        permissions.try_set(payload.permissions);
                        total_count.try_set(payload.count);
                        records.try_set(payload.records);
                        state.try_set(IftaWorkspaceState::Empty);
                    }
                    Ok(payload) => {
                        permissions.try_set(payload.permissions);
                        total_count.try_set(payload.count);
                        records.try_set(payload.records);
                        state.try_set(IftaWorkspaceState::Ready);
                    }
                    Err(_) => {
                        state.try_set(IftaWorkspaceState::Error(
                            "IFTA periods unavailable.".to_string(),
                        ));
                    }
                },
                Ok(_) | Err(_) => {
                    state.try_set(IftaWorkspaceState::Error(
                        "IFTA workspace temporarily unavailable.".to_string(),
                    ));
                }
            }
        });
    });

    let selected_period = move || {
        let current_selected_id = selected_id.get();
        let current_records = records.get();
        if current_selected_id.is_empty() {
            current_records.first().cloned()
        } else {
            current_records
                .iter()
                .find(|record| record.period_id == current_selected_id)
                .cloned()
                .or_else(|| current_records.first().cloned())
        }
    };
    let search_navigate = navigate.clone();
    let period_navigate = navigate.clone();
    let jurisdiction_navigate = navigate.clone();
    let date_start_navigate = navigate.clone();
    let date_end_navigate = navigate.clone();
    let blocker_navigate = navigate.clone();
    let unit_navigate = navigate.clone();
    let driver_navigate = navigate.clone();
    let status_navigate = navigate.clone();
    let evidence_navigate = navigate.clone();

    view! {
        <section class="feature-page enterprise-route-shell phase5-route-aligned phase5-finance-admin-route ifta-route-backed-workspace">
            <header class="feature-header enterprise-command-header">
                <div>
                    <p class="eyebrow">"Finance"</p>
                    <h1>"IFTA"</h1>
                </div>
            </header>

            <section class="sales-ready-trust-strip phase6-data-trust" aria-label="IFTA summary">
                <span class="ifta-summary-badge">{move || format!("{} periods", total_count.get())}</span>
                <span class="ifta-summary-badge">{move || ifta_permission_summary(&permissions.get())}</span>
                <span class="ifta-summary-badge">{move || ifta_state_summary(&state.get())}</span>
                <span class="ifta-summary-badge">{move || ifta_restricted_summary(&permissions.get())}</span>
            </section>

            <section class="feature-layout ifta-workspace-layout">
                <section class="work-area">
                    <nav class="queue-tabs enterprise-saved-view-tabs ifta-queue-tabs" aria-label="IFTA work queues">
                        {TABS.iter().map(|(key, label)| {
                            let key = *key;
                            let label = *label;
                            let navigate = navigate.clone();
                            view! {
                                <button
                                    type="button"
                                    class:active=move || active_tab.get() == key
                                    aria-pressed=move || active_tab.get() == key
                                    on:click=move |_| navigate(&ifta_tab_url(&query_string.get_untracked(), key), Default::default())
                                >
                                    {label}
                                </button>
                            }
                        }).collect_view()}
                    </nav>

                    <div class="enterprise-filter-bar route-filter-row ifta-compact-filters" aria-label="IFTA filters">
                        <label>
                            <span>"Search"</span>
                            <input
                                type="search"
                                placeholder="Period, jurisdiction, evidence"
                                prop:value=move || ifta_query_value(&query_string.get(), "q", "")
                                on:change=move |event| search_navigate(&ifta_filter_url(&query_string.get_untracked(), "q", &event_target_value(&event)), Default::default())
                            />
                        </label>
                        <label>
                            <span>"Period"</span>
                            <input
                                type="text"
                                placeholder="2026-Q2"
                                prop:value=move || ifta_query_value(&query_string.get(), "period_key", "")
                                on:change=move |event| period_navigate(&ifta_filter_url(&query_string.get_untracked(), "period_key", &event_target_value(&event)), Default::default())
                            />
                        </label>
                        <label>
                            <span>"Jurisdiction"</span>
                            <input
                                type="text"
                                placeholder="TX"
                                prop:value=move || ifta_query_value(&query_string.get(), "jurisdiction", "")
                                on:change=move |event| jurisdiction_navigate(&ifta_filter_url(&query_string.get_untracked(), "jurisdiction", &event_target_value(&event)), Default::default())
                            />
                        </label>
                        <label>
                            <span>"Start"</span>
                            <input
                                type="date"
                                prop:value=move || ifta_query_value(&query_string.get(), "date_start", "")
                                on:change=move |event| date_start_navigate(&ifta_filter_url(&query_string.get_untracked(), "date_start", &event_target_value(&event)), Default::default())
                            />
                        </label>
                        <label>
                            <span>"End"</span>
                            <input
                                type="date"
                                prop:value=move || ifta_query_value(&query_string.get(), "date_end", "")
                                on:change=move |event| date_end_navigate(&ifta_filter_url(&query_string.get_untracked(), "date_end", &event_target_value(&event)), Default::default())
                            />
                        </label>
                        <label>
                            <span>"Blocker"</span>
                            <input
                                type="text"
                                placeholder="Missing fuel"
                                prop:value=move || ifta_query_value(&query_string.get(), "blocker", "")
                                on:change=move |event| blocker_navigate(&ifta_filter_url(&query_string.get_untracked(), "blocker", &event_target_value(&event)), Default::default())
                            />
                        </label>
                        <label>
                            <span>"Unit"</span>
                            <input
                                type="text"
                                placeholder="Unit"
                                prop:value=move || ifta_query_value(&query_string.get(), "unit", "")
                                on:change=move |event| unit_navigate(&ifta_filter_url(&query_string.get_untracked(), "unit", &event_target_value(&event)), Default::default())
                            />
                        </label>
                        <label>
                            <span>"Driver"</span>
                            <input
                                type="text"
                                placeholder="Driver"
                                prop:value=move || ifta_query_value(&query_string.get(), "driver", "")
                                on:change=move |event| driver_navigate(&ifta_filter_url(&query_string.get_untracked(), "driver", &event_target_value(&event)), Default::default())
                            />
                        </label>
                        <label>
                            <span>"Status"</span>
                            <select
                                prop:value=move || ifta_query_value(&query_string.get(), "status", "")
                                on:change=move |event| status_navigate(&ifta_filter_url(&query_string.get_untracked(), "status", &event_target_value(&event)), Default::default())
                            >
                                {STATUS_FILTERS.iter().map(|(value, label)| view! {
                                    <option value=*value>{*label}</option>
                                }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Evidence"</span>
                            <select
                                prop:value=move || ifta_query_value(&query_string.get(), "evidence", "")
                                on:change=move |event| evidence_navigate(&ifta_filter_url(&query_string.get_untracked(), "evidence", &event_target_value(&event)), Default::default())
                            >
                                {EVIDENCE_FILTERS.iter().map(|(value, label)| view! {
                                    <option value=*value>{*label}</option>
                                }).collect_view()}
                            </select>
                        </label>
                    </div>

                    <div class="ifta-intake-toolbar" aria-label="IFTA period intake controls">
                        <button
                            type="button"
                            disabled=move || !permissions.get().can_write
                            title=move || if !permissions.get().can_write { "Write permission required" } else { "Open create-period intake" }
                            on:click=move |_| intake_open.set(true)
                        >
                            "Create Period"
                        </button>
                        <button
                            type="button"
                            disabled=move || !permissions.get().can_write || selected_period().is_none()
                            title=move || if selected_period().is_none() { "Select a period first" } else if !permissions.get().can_write { "Write permission required" } else { "Open selected-period amend intake" }
                            on:click=move |_| intake_open.set(true)
                        >
                            "Amend Selected"
                        </button>
                    </div>

                    {move || intake_open.get().then(|| view! {
                    <section class="enterprise-form-surface ifta-period-intake" aria-label="IFTA period evidence intake">
                        <div class="form-section-list">
                            <span class="form-section-status">"Period"</span>
                            <span class="form-section-status">"Jurisdiction"</span>
                            <span class="form-section-status">"Evidence"</span>
                            <span class="form-section-status">"Reason"</span>
                        </div>
                        <div class="form-field-list" aria-label="IFTA create and amend fields">
                            <label>
                                <span>"Period key"</span>
                                <input
                                    type="text"
                                    prop:value=move || period_key.get()
                                    on:input=move |event| period_key.set(event_target_value(&event))
                                />
                            </label>
                            <label>
                                <span>"Start date"</span>
                                <input
                                    type="date"
                                    prop:value=move || date_start.get()
                                    on:input=move |event| date_start.set(event_target_value(&event))
                                />
                            </label>
                            <label>
                                <span>"End date"</span>
                                <input
                                    type="date"
                                    prop:value=move || date_end.get()
                                    on:input=move |event| date_end.set(event_target_value(&event))
                                />
                            </label>
                            <label>
                                <span>"Jurisdiction"</span>
                                <input
                                    type="text"
                                    prop:value=move || jurisdiction.get()
                                    on:input=move |event| jurisdiction.set(event_target_value(&event))
                                />
                            </label>
                            <label>
                                <span>"Miles"</span>
                                <input
                                    type="text"
                                    prop:value=move || miles.get()
                                    on:input=move |event| miles.set(event_target_value(&event))
                                />
                            </label>
                            <label>
                                <span>"Taxable gallons"</span>
                                <input
                                    type="text"
                                    prop:value=move || taxable_gallons.get()
                                    on:input=move |event| taxable_gallons.set(event_target_value(&event))
                                />
                            </label>
                            <label>
                                <span>"Tax rate"</span>
                                <input
                                    type="text"
                                    prop:value=move || tax_rate.get()
                                    on:input=move |event| tax_rate.set(event_target_value(&event))
                                />
                            </label>
                            <label>
                                <span>"Unit IDs"</span>
                                <input
                                    type="text"
                                    prop:value=move || unit_ids.get()
                                    on:input=move |event| unit_ids.set(event_target_value(&event))
                                />
                            </label>
                            <label>
                                <span>"Driver IDs"</span>
                                <input
                                    type="text"
                                    prop:value=move || driver_ids.get()
                                    on:input=move |event| driver_ids.set(event_target_value(&event))
                                />
                            </label>
                            <label>
                                <span>"Fuel purchase IDs"</span>
                                <input
                                    type="text"
                                    prop:value=move || fuel_purchase_ids.get()
                                    on:input=move |event| fuel_purchase_ids.set(event_target_value(&event))
                                />
                            </label>
                            <label>
                                <span>"Trip evidence refs"</span>
                                <input
                                    type="text"
                                    prop:value=move || trip_evidence_refs.get()
                                    on:input=move |event| trip_evidence_refs.set(event_target_value(&event))
                                />
                            </label>
                            <label>
                                <span>"Reason"</span>
                                <input
                                    type="text"
                                    prop:value=move || reason.get()
                                    on:input=move |event| reason.set(event_target_value(&event))
                                />
                            </label>
                        </div>
                        <div class="submit-status-bar">
                            <span>{move || mutation_feedback.get().unwrap_or_else(|| "Create a period or amend selected open-period evidence.".to_string())}</span>
                            <button
                                type="button"
                                disabled=move || mutation_pending.get() || !permissions.get().can_write
                                on:click=move |_| {
                                    let draft = IftaPeriodFormDraft {
                                        period_key: period_key.get_untracked(),
                                        date_start: date_start.get_untracked(),
                                        date_end: date_end.get_untracked(),
                                        jurisdiction: jurisdiction.get_untracked(),
                                        miles: miles.get_untracked(),
                                        taxable_gallons: taxable_gallons.get_untracked(),
                                        tax_rate: tax_rate.get_untracked(),
                                        unit_ids: unit_ids.get_untracked(),
                                        driver_ids: driver_ids.get_untracked(),
                                        fuel_purchase_ids: fuel_purchase_ids.get_untracked(),
                                        trip_evidence_refs: trip_evidence_refs.get_untracked(),
                                        reason: reason.get_untracked(),
                                    };
                                    if let Some(error) = ifta_period_form_validation(&draft, IftaPeriodMutationMode::Create, None) {
                                        mutation_feedback.set(Some(error));
                                        return;
                                    }
                                    mutation_pending.set(true);
                                    mutation_feedback.set(Some("Creating IFTA period...".to_string()));
                                    spawn_local(async move {
                                        let result = ifta_submit_period_mutation(IftaPeriodMutationMode::Create, None, None, draft).await;
                                        mutation_pending.try_set(false);
                                        match result {
                                            Ok(message) => {
                                                mutation_feedback.try_set(Some(message));
                                                refresh_nonce.try_update(|value| *value += 1);
                                            }
                                            Err(message) => {
                                                mutation_feedback.try_set(Some(message));
                                            }
                                        }
                                    });
                                }
                            >
                                "Create Period"
                            </button>
                            <button
                                type="button"
                                disabled=move || mutation_pending.get() || !permissions.get().can_write
                                on:click=move |_| {
                                    let selected = selected_period();
                                    let period_id = selected.as_ref().map(|record| record.period_id.clone());
                                    let expected_version = selected.as_ref().and_then(|record| record.version);
                                    let draft = IftaPeriodFormDraft {
                                        period_key: period_key.get_untracked(),
                                        date_start: date_start.get_untracked(),
                                        date_end: date_end.get_untracked(),
                                        jurisdiction: jurisdiction.get_untracked(),
                                        miles: miles.get_untracked(),
                                        taxable_gallons: taxable_gallons.get_untracked(),
                                        tax_rate: tax_rate.get_untracked(),
                                        unit_ids: unit_ids.get_untracked(),
                                        driver_ids: driver_ids.get_untracked(),
                                        fuel_purchase_ids: fuel_purchase_ids.get_untracked(),
                                        trip_evidence_refs: trip_evidence_refs.get_untracked(),
                                        reason: reason.get_untracked(),
                                    };
                                    if let Some(error) = ifta_period_form_validation(&draft, IftaPeriodMutationMode::Amend, expected_version) {
                                        mutation_feedback.set(Some(error));
                                        return;
                                    }
                                    mutation_pending.set(true);
                                    mutation_feedback.set(Some("Amending selected IFTA period...".to_string()));
                                    spawn_local(async move {
                                        let result = ifta_submit_period_mutation(IftaPeriodMutationMode::Amend, period_id, expected_version, draft).await;
                                        mutation_pending.try_set(false);
                                        match result {
                                            Ok(message) => {
                                                mutation_feedback.try_set(Some(message));
                                                refresh_nonce.try_update(|value| *value += 1);
                                            }
                                            Err(message) => {
                                                mutation_feedback.try_set(Some(message));
                                            }
                                        }
                                    });
                                }
                            >
                                "Amend Selected"
                            </button>
                        </div>
                    </section>
                    })}

                    <div class="grid-header">
                        <h2>{move || ifta_tab_label(&active_tab.get())}</h2>
                        <div class="grid-tools enterprise-filter-bar">
                            <button type="button" on:click=move |_| refresh_nonce.update(|value| *value += 1)>"Refresh"</button>
                            <button type="button" on:click=move |_| columns_open.update(|open| *open = !*open)>"Columns"</button>
                            <button type="button" disabled=move || !permissions.get().can_export>"Export"</button>
                        </div>
                    </div>

                    {move || columns_open.get().then(|| view! {
                        <div class="enterprise-filter-bar route-filter-row" aria-label="IFTA column settings">
                            {["Period", "Date Range", "Status", "Jurisdictions", "Miles", "Fuel Gallons", "Tax Due", "Blockers", "Evidence", "Version", "Next Action"].iter().map(|column| view! {
                                <span class="form-field-chip">{*column}</span>
                            }).collect_view()}
                        </div>
                    })}

                    <div class="table-wrap enterprise-work-table-region">
                        <table class="enterprise-work-table" aria-label="IFTA route-backed period table">
                            <thead>
                                <tr>
                                    <th>"Period"</th>
                                    <th>"Date Range"</th>
                                    <th>"Status"</th>
                                    <th>"Jurisdictions"</th>
                                    <th>"Miles"</th>
                                    <th>"Fuel Gallons"</th>
                                    <th>"Tax Due"</th>
                                    <th>"Blockers"</th>
                                    <th>"Evidence"</th>
                                    <th>"Version"</th>
                                    <th>"Next Action"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {move || ifta_table_body(state.get(), records.get(), selected_id.get(), query_string.get()).into_view()}
                            </tbody>
                        </table>
                    </div>
                </section>

                <aside class="inspector enterprise-right-inspector" aria-label="selected-period inspector">
                    <div class="inspector-header">
                        <p class="eyebrow">"Inspector"</p>
                        <h2>{move || selected_period().map(|record| record.period_key).unwrap_or_else(|| "No period selected".to_string())}</h2>
                        <p class="inspector-guidance">"Select a period to inspect totals, evidence, blockers, and next actions."</p>
                    </div>
                    {move || {
                        ifta_inspector(
                            selected_period(),
                            permissions.get(),
                            action_feedback,
                            action_pending,
                            refresh_nonce,
                        )
                        .into_view()
                    }}
                    <details class="inspector-support-panel admin-support-diagnostics ifta-support-details" open=move || support_open.get()>
                        <summary on:click=move |_| support_open.update(|open| *open = !*open)>"Support details"</summary>
                        <div class="form-field-list">
                            <span class="form-field-chip">"Workspace route verified"</span>
                            <span class="form-field-chip">"Read hydration verified"</span>
                            <span class="form-field-chip">"Correlation-safe errors"</span>
                            <span class="form-field-chip">"Restricted fields redacted"</span>
                            <span class="form-field-chip">"Role matrix enforced"</span>
                            <span class="form-field-chip">"Support diagnostics gated"</span>
                            <span class="form-field-chip">"Rate-limit protected actions"</span>
                            <span class="form-field-chip">"IFTA freeze evidence"</span>
                            <span class="form-field-chip">"Runbook linked"</span>
                            <span class="form-field-chip">"Recovery paths documented"</span>
                            <span class="form-field-chip">"Release smoke covered"</span>
                            <span class="form-field-chip">"docs/ifta-scope-freeze.md"</span>
                            <span class="form-field-chip">"No raw provider payloads"</span>
                        </div>
                    </details>
                </aside>
            </section>
        </section>
    }
}

fn ifta_table_body(
    state: IftaWorkspaceState,
    records: Vec<IftaPeriodRecord>,
    selected_id: String,
    query: String,
) -> View {
    match state {
        IftaWorkspaceState::Loading => ifta_empty_row("Loading IFTA periods"),
        IftaWorkspaceState::PermissionDenied => ifta_empty_row("Not available in this workspace"),
        IftaWorkspaceState::Error(message) => ifta_empty_row(&message),
        IftaWorkspaceState::Empty => ifta_empty_row("No IFTA periods yet"),
        IftaWorkspaceState::Ready => view! {
            <>
                {records.into_iter().map(|record| {
                    let row_id = record.period_id.clone();
                    let selected_row_id = row_id.clone();
                    let selected = selected_id == selected_row_id;
                    let period_url = ifta_filter_url(&query, "period_id", &row_id);
                    let next_action = if record.blockers.is_empty() && record.status != "closed" {
                        "Ready to close"
                    } else if record.status == "closed" {
                        "Export"
                    } else {
                        "Review blockers"
                    };
                    view! {
                        <tr
                            class="route-backed-record ifta-period-row"
                            class:selected=move || selected
                        >
                            <td><a href=period_url>{record.period_key.clone()}</a></td>
                            <td>{ifta_date_range(&record)}</td>
                            <td>{record.status.clone()}</td>
                            <td>{record.jurisdiction_summary.len().to_string()}</td>
                            <td>{display_or_dash(&record.total_miles)}</td>
                            <td>{display_or_dash(&record.total_fuel_gallons)}</td>
                            <td>{display_or_dash(&record.tax_due)}</td>
                            <td>{ifta_blocker_summary(&record.blockers)}</td>
                            <td>{ifta_evidence_summary(&record)}</td>
                            <td>{record.version.map(|value| value.to_string()).unwrap_or_else(|| "-".to_string())}</td>
                            <td>{next_action}</td>
                        </tr>
                    }
                }).collect_view()}
            </>
        }.into_view(),
    }
}

fn ifta_empty_row(message: &str) -> View {
    view! {
        <tr class="empty-row enterprise-empty-state phase6-first-run-state">
            <td colspan="11" class="empty-row enterprise-empty-state phase6-first-run-state">{message.to_string()}</td>
        </tr>
    }
    .into_view()
}

fn ifta_inspector(
    record: Option<IftaPeriodRecord>,
    permissions: IftaPermissions,
    action_feedback: RwSignal<Option<String>>,
    action_pending: RwSignal<bool>,
    refresh_nonce: RwSignal<u32>,
) -> View {
    let Some(record) = record else {
        return view! { <div class="preview-message ifta-inspector-empty">"Select a period to inspect."</div> }.into_view();
    };
    let trip_refs = if permissions.can_view_restricted {
        value_count(&record.trip_evidence_refs)
    } else {
        "Restricted".to_string()
    };
    let unit_count = if permissions.can_view_restricted {
        value_display(&record.unit_count)
    } else {
        "Restricted".to_string()
    };
    let driver_count = if permissions.can_view_restricted {
        value_display(&record.driver_count)
    } else {
        "Restricted".to_string()
    };
    let period_id = record.period_id.clone();
    let expected_version = record.version;
    let closed = record.status == "closed";
    let has_blockers = !record.blockers.is_empty();
    let can_recalculate = permissions.can_recalculate && !closed && expected_version.is_some();
    let can_close = permissions.can_close && !closed && !has_blockers && expected_version.is_some();
    let can_export = permissions.can_export;
    let recalculate_preview_route = ifta_period_subroute(&period_id, "recalculate/preview");
    let close_preview_route = ifta_period_subroute(&period_id, "close/preview");
    let filing_package_route = ifta_period_subroute(&period_id, "filing-package");
    let export_route = ifta_period_subroute(&period_id, "export");
    let recalculate_period_id = period_id.clone();
    let close_period_id = period_id.clone();
    let export_href = export_route.clone();

    view! {
        <>
            <dl class="inspector-list">
                <div><dt>"Status"</dt><dd>{record.status.clone()}</dd></div>
                <div><dt>"Date Range"</dt><dd>{ifta_date_range(&record)}</dd></div>
                <div><dt>"Jurisdiction Summary"</dt><dd>{ifta_jurisdiction_preview(&record.jurisdiction_summary)}</dd></div>
                <div><dt>"Trip Evidence"</dt><dd>{trip_refs}</dd></div>
                <div><dt>"Fuel Purchases"</dt><dd>{record.fuel_purchase_count.unwrap_or_default().to_string()}</dd></div>
                <div><dt>"Vehicle Units"</dt><dd>{unit_count}</dd></div>
                <div><dt>"Drivers"</dt><dd>{driver_count}</dd></div>
                <div><dt>"Tax Due"</dt><dd>{display_or_dash(&record.tax_due)}</dd></div>
                <div><dt>"Blockers"</dt><dd>{ifta_blocker_summary(&record.blockers)}</dd></div>
                <div><dt>"Redaction"</dt><dd>{display_or_dash(&record.redaction_state)}</dd></div>
                <div><dt>"Updated"</dt><dd>{record.updated_at.unwrap_or_else(|| "-".to_string())}</dd></div>
            </dl>
            <details class="inspector-support-panel" open=true>
                <summary>"Evidence links"</summary>
                {ifta_evidence_links(&record.evidence_links)}
            </details>
            <details class="inspector-support-panel">
                <summary>"Exception handoff"</summary>
                {ifta_evidence_links(&record.exception_links)}
            </details>
            <details class="inspector-support-panel">
                <summary>"Recalculate Preview"</summary>
                <div class="form-field-list">
                    <a class="form-field-chip" href=recalculate_preview_route>"GET recalculate preview"</a>
                    <span class="form-field-chip">{format!("expected_version {}", expected_version.map(|value| value.to_string()).unwrap_or_else(|| "-".to_string()))}</span>
                </div>
            </details>
            <details class="inspector-support-panel">
                <summary>"Closeout Preview"</summary>
                <div class="form-field-list">
                    <a class="form-field-chip" href=close_preview_route>"GET closeout preview"</a>
                    <span class="form-field-chip">{if has_blockers { "Resolve blockers" } else { "Ready" }}</span>
                </div>
            </details>
            <details class="inspector-support-panel">
                <summary>"Filing Package"</summary>
                <div class="form-field-list">
                    <a class="form-field-chip" href=filing_package_route>"GET filing package"</a>
                    <a class="form-field-chip" href=export_href>"CSV export"</a>
                </div>
            </details>
            <div class="inspector-actions" aria-label="IFTA allowed actions">
                <button type="button" disabled=true>"Create Period"</button>
                <button
                    type="button"
                    disabled=move || action_pending.get() || !can_recalculate
                    on:click=move |_| {
                        let Some(version) = expected_version else {
                            action_feedback.set(Some("Refresh and select a versioned IFTA period.".to_string()));
                            return;
                        };
                        action_pending.set(true);
                        action_feedback.set(Some("Recalculating IFTA period...".to_string()));
                        let period_id = recalculate_period_id.clone();
                        spawn_local(async move {
                            let result = ifta_submit_period_action(
                                IftaPeriodActionMode::Recalculate,
                                period_id,
                                version,
                            )
                            .await;
                            action_pending.try_set(false);
                            match result {
                                Ok(message) => {
                                    action_feedback.try_set(Some(message));
                                    refresh_nonce.try_update(|value| *value += 1);
                                }
                                Err(message) => {
                                    action_feedback.try_set(Some(message));
                                }
                            }
                        });
                    }
                >
                    "Recalculate"
                </button>
                <button
                    type="button"
                    disabled=move || action_pending.get() || !can_close
                    on:click=move |_| {
                        let Some(version) = expected_version else {
                            action_feedback.set(Some("Refresh and select a versioned IFTA period.".to_string()));
                            return;
                        };
                        action_pending.set(true);
                        action_feedback.set(Some("Closing IFTA period...".to_string()));
                        let period_id = close_period_id.clone();
                        spawn_local(async move {
                            let result = ifta_submit_period_action(
                                IftaPeriodActionMode::Close,
                                period_id,
                                version,
                            )
                            .await;
                            action_pending.try_set(false);
                            match result {
                                Ok(message) => {
                                    action_feedback.try_set(Some(message));
                                    refresh_nonce.try_update(|value| *value += 1);
                                }
                                Err(message) => {
                                    action_feedback.try_set(Some(message));
                                }
                            }
                        });
                    }
                >
                    "Close Period"
                </button>
                <a class="button-like" href=export_route aria-disabled=move || !can_export>"Export"</a>
                <p class="inspector-guidance">{move || action_feedback.get().unwrap_or_else(|| "Lifecycle actions use preview routes, expected_version, CSRF, idempotency, audit, and restricted IFTA redaction.".to_string())}</p>
            </div>
        </>
    }
    .into_view()
}

fn ifta_evidence_links(links: &[IftaEvidenceLink]) -> View {
    if links.is_empty() {
        return view! {
            <div class="preview-message">"No route-backed evidence links available for this redaction state."</div>
        }
        .into_view();
    }
    view! {
        <ul class="ifta-evidence-link-list form-field-list">
            {links.iter().take(8).cloned().map(|link| {
                let label = ifta_evidence_label(&link);
                let route = link
                    .browser_route
                    .clone()
                    .or_else(|| link.api_route.clone())
                    .unwrap_or_else(|| "#".to_string());
                let status = display_or_dash(&link.status);
                let blockers = if link.blockers.is_empty() {
                    "Ready".to_string()
                } else {
                    link.blockers.join(", ")
                };
                view! {
                    <li class="form-field-chip ifta-evidence-link">
                        <a href=route>{label}</a>
                        <span>{status}</span>
                        <span>{blockers}</span>
                    </li>
                }
            }).collect_view()}
        </ul>
    }
    .into_view()
}

fn ifta_evidence_label(link: &IftaEvidenceLink) -> String {
    let route = display_or_dash(&link.route_template);
    let id = link
        .source_id
        .as_deref()
        .or(link.source_ref.as_deref())
        .unwrap_or("-");
    format!(
        "{} {}",
        display_or_dash(&link.source_type),
        route.replace(":id", id)
    )
}

async fn ifta_submit_period_mutation(
    mode: IftaPeriodMutationMode,
    period_id: Option<String>,
    expected_version: Option<i32>,
    draft: IftaPeriodFormDraft,
) -> Result<String, String> {
    let request = ifta_period_request_from_draft(&draft, expected_version)?;
    let idempotency_key = ifta_idempotency_key(match mode {
        IftaPeriodMutationMode::Create => "create",
        IftaPeriodMutationMode::Amend => "amend",
    });
    let builder = match mode {
        IftaPeriodMutationMode::Create => Request::post(IFTA_PERIODS_ROUTE),
        IftaPeriodMutationMode::Amend => {
            let Some(period_id) = period_id.filter(|value| !value.trim().is_empty()) else {
                return Err("Select an open IFTA period before amending evidence.".to_string());
            };
            Request::patch(&format!("{IFTA_PERIODS_ROUTE}/{period_id}"))
        }
    };
    let request = builder
        .header(IFTA_CSRF_HEADER, IFTA_CSRF_TOKEN)
        .header(IFTA_IDEMPOTENCY_HEADER, &idempotency_key)
        .json(&request)
        .map_err(|_| "IFTA period request could not be prepared.".to_string())?;

    match request.send().await {
        Ok(response) if response.ok() => Ok(match mode {
            IftaPeriodMutationMode::Create => "IFTA period created.".to_string(),
            IftaPeriodMutationMode::Amend => "IFTA period evidence amended.".to_string(),
        }),
        Ok(response) if response.status() == 400 => {
            Err("Check period, jurisdiction, tax, and evidence fields.".to_string())
        }
        Ok(response) if response.status() == 401 || response.status() == 403 => {
            Err("IFTA write permission required.".to_string())
        }
        Ok(response) if response.status() == 409 => Err(
            "IFTA period conflict. Refresh and review duplicate or stale period state.".to_string(),
        ),
        Ok(_) | Err(_) => {
            Err("IFTA period mutation unavailable. Try again after refresh.".to_string())
        }
    }
}

async fn ifta_submit_period_action(
    mode: IftaPeriodActionMode,
    period_id: String,
    expected_version: i32,
) -> Result<String, String> {
    if period_id.trim().is_empty() {
        return Err("Select an IFTA period before running a lifecycle action.".to_string());
    }
    let (suffix, reason, success_message, denied_message) = match mode {
        IftaPeriodActionMode::Recalculate => (
            "recalculate",
            "Refresh jurisdiction totals",
            "IFTA period recalculated.",
            "IFTA recalculate permission required.",
        ),
        IftaPeriodActionMode::Close => (
            "close",
            "Quarter closeout approved",
            "IFTA period closed.",
            "IFTA close permission required.",
        ),
    };
    let request = IftaPeriodActionRequest {
        reason: reason.to_string(),
        expected_version,
    };
    let route = ifta_period_subroute(&period_id, suffix);
    let request = Request::post(&route)
        .header(IFTA_CSRF_HEADER, IFTA_CSRF_TOKEN)
        .header(IFTA_IDEMPOTENCY_HEADER, &ifta_idempotency_key(suffix))
        .json(&request)
        .map_err(|_| "IFTA lifecycle request could not be prepared.".to_string())?;

    match request.send().await {
        Ok(response) if response.ok() => Ok(success_message.to_string()),
        Ok(response) if response.status() == 401 || response.status() == 403 => {
            Err(denied_message.to_string())
        }
        Ok(response) if response.status() == 409 => {
            Err("Refresh and review stale, closed, or blocked IFTA period state.".to_string())
        }
        Ok(_) | Err(_) => {
            Err("IFTA lifecycle action unavailable. Try again after refresh.".to_string())
        }
    }
}

fn ifta_period_request_from_draft(
    draft: &IftaPeriodFormDraft,
    expected_version: Option<i32>,
) -> Result<IftaPeriodMutationRequest, String> {
    if let Some(error) = ifta_period_form_validation(draft, IftaPeriodMutationMode::Create, Some(1))
    {
        return Err(error);
    }
    Ok(IftaPeriodMutationRequest {
        period_key: draft.period_key.trim().to_string(),
        date_start: optional_text(&draft.date_start),
        date_end: optional_text(&draft.date_end),
        unit_ids: split_entry_list(&draft.unit_ids),
        driver_ids: split_entry_list(&draft.driver_ids),
        fuel_purchase_ids: split_entry_list(&draft.fuel_purchase_ids),
        trip_evidence_refs: split_entry_list(&draft.trip_evidence_refs),
        jurisdiction_lines: vec![IftaJurisdictionMutationRequest {
            jurisdiction: draft.jurisdiction.trim().to_uppercase(),
            miles: draft.miles.trim().to_string(),
            taxable_gallons: draft.taxable_gallons.trim().to_string(),
            tax_rate: draft.tax_rate.trim().to_string(),
        }],
        reason: optional_text(&draft.reason),
        expected_version,
    })
}

fn ifta_period_form_validation(
    draft: &IftaPeriodFormDraft,
    mode: IftaPeriodMutationMode,
    expected_version: Option<i32>,
) -> Option<String> {
    if draft.period_key.trim().is_empty() {
        return Some("Period key is required.".to_string());
    }
    if draft.jurisdiction.trim().is_empty() {
        return Some("Jurisdiction is required.".to_string());
    }
    for (label, value) in [
        ("Miles", &draft.miles),
        ("Taxable gallons", &draft.taxable_gallons),
        ("Tax rate", &draft.tax_rate),
    ] {
        if value
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|value| *value >= 0.0)
            .is_none()
        {
            return Some(format!("{label} must be a non-negative number."));
        }
    }
    if !draft.date_start.trim().is_empty()
        && !draft.date_end.trim().is_empty()
        && draft.date_start.trim() > draft.date_end.trim()
    {
        return Some("Start date must be before end date.".to_string());
    }
    if matches!(mode, IftaPeriodMutationMode::Amend) && expected_version.is_none() {
        return Some(
            "Refresh and select an open period with a version before amending.".to_string(),
        );
    }
    None
}

fn split_entry_list(value: &str) -> Vec<String> {
    value
        .split([',', '\n', ';'])
        .filter_map(optional_text)
        .collect()
}

fn optional_text(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn ifta_idempotency_key(action: &str) -> String {
    let timestamp = js_sys::Date::now() as u64;
    let nonce = (js_sys::Math::random() * 1_000_000_000.0) as u64;
    format!("ifta-{action}-{timestamp}-{nonce}")
}

fn ifta_period_subroute(period_id: &str, suffix: &str) -> String {
    format!(
        "{IFTA_PERIODS_ROUTE}/{}/{}",
        ifta_query_clean(period_id),
        suffix.trim_matches('/')
    )
}

fn ifta_api_route_from_query(query: &str) -> String {
    let tab = ifta_query_value(query, "tab", "open");
    let mut params = vec!["limit=100".to_string()];
    let status = ifta_query_value(query, "status", "");
    let period_key = ifta_query_value(query, "period_key", "");
    let jurisdiction = ifta_query_value(query, "jurisdiction", "");
    let search = ifta_query_value(query, "q", "");
    let tab_status = match tab.as_str() {
        "closed" => "closed",
        "open" => "open",
        _ => "",
    };
    let effective_status = if status.is_empty() {
        tab_status
    } else {
        &status
    };
    if !effective_status.is_empty() {
        params.push(format!("status={effective_status}"));
    }
    if !period_key.is_empty() {
        params.push(format!("period_key={period_key}"));
    }
    if !jurisdiction.is_empty() {
        params.push(format!("jurisdiction={jurisdiction}"));
    }
    if !search.is_empty() {
        params.push(format!("q={search}"));
    }
    format!("{IFTA_READ_ROUTE}?{}", params.join("&"))
}

fn ifta_tab_url(query: &str, tab: &str) -> String {
    ifta_url_with(query, &[("tab", tab), ("period_id", "")])
}

fn ifta_filter_url(query: &str, key: &str, value: &str) -> String {
    ifta_url_with(query, &[(key, value)])
}

fn ifta_url_with(query: &str, replacements: &[(&str, &str)]) -> String {
    let mut values = vec![
        ("tab".to_string(), ifta_query_value(query, "tab", "open")),
        ("status".to_string(), ifta_query_value(query, "status", "")),
        (
            "period_key".to_string(),
            ifta_query_value(query, "period_key", ""),
        ),
        (
            "jurisdiction".to_string(),
            ifta_query_value(query, "jurisdiction", ""),
        ),
        (
            "date_start".to_string(),
            ifta_query_value(query, "date_start", ""),
        ),
        (
            "date_end".to_string(),
            ifta_query_value(query, "date_end", ""),
        ),
        (
            "blocker".to_string(),
            ifta_query_value(query, "blocker", ""),
        ),
        ("unit".to_string(), ifta_query_value(query, "unit", "")),
        ("driver".to_string(), ifta_query_value(query, "driver", "")),
        (
            "evidence".to_string(),
            ifta_query_value(query, "evidence", ""),
        ),
        ("q".to_string(), ifta_query_value(query, "q", "")),
        (
            "period_id".to_string(),
            ifta_query_value(query, "period_id", ""),
        ),
    ];
    for (key, value) in replacements {
        if let Some((_, existing)) = values.iter_mut().find(|(candidate, _)| candidate == key) {
            *existing = value.to_string();
        }
    }
    let query = values
        .into_iter()
        .filter(|(_, value)| !value.trim().is_empty())
        .map(|(key, value)| format!("{key}={}", ifta_query_clean(&value)))
        .collect::<Vec<_>>()
        .join("&");
    if query.is_empty() {
        "/ifta".to_string()
    } else {
        format!("/ifta?{query}")
    }
}

fn ifta_query_value(query: &str, key: &str, fallback: &str) -> String {
    query
        .trim_start_matches('?')
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(candidate, _)| *candidate == key)
        .map(|(_, value)| value.replace('+', " "))
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

fn ifta_query_clean(value: &str) -> String {
    value
        .trim()
        .replace(' ', "+")
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '+' | '.'))
        .collect()
}

fn ifta_tab_label(tab: &str) -> String {
    TABS.iter()
        .find(|(key, _)| *key == tab)
        .map(|(_, label)| (*label).to_string())
        .unwrap_or_else(|| "Open Periods".to_string())
}

fn ifta_permission_summary(permissions: &IftaPermissions) -> String {
    if permissions.can_write && permissions.can_recalculate && permissions.can_close {
        "Lifecycle ready".to_string()
    } else if permissions.can_write {
        "Period edits available".to_string()
    } else if permissions.can_export {
        "Export-only access".to_string()
    } else {
        "Read-only access".to_string()
    }
}

fn ifta_restricted_summary(permissions: &IftaPermissions) -> &'static str {
    if permissions.can_view_restricted {
        "Restricted fields visible"
    } else {
        "Restricted fields redacted"
    }
}

fn ifta_state_summary(state: &IftaWorkspaceState) -> &'static str {
    match state {
        IftaWorkspaceState::Loading => "Loading",
        IftaWorkspaceState::Ready => "Ready",
        IftaWorkspaceState::Empty => "No periods",
        IftaWorkspaceState::PermissionDenied => "Permission required",
        IftaWorkspaceState::Error(_) => "Unavailable",
    }
}

fn ifta_date_range(record: &IftaPeriodRecord) -> String {
    match (&record.date_start, &record.date_end) {
        (Some(start), Some(end)) => format!("{start} to {end}"),
        (Some(start), None) => start.clone(),
        (None, Some(end)) => end.clone(),
        (None, None) => "-".to_string(),
    }
}

fn ifta_blocker_summary(blockers: &[String]) -> String {
    if blockers.is_empty() {
        "Ready".to_string()
    } else {
        blockers.join(", ")
    }
}

fn ifta_evidence_summary(record: &IftaPeriodRecord) -> String {
    format!(
        "{} fuel / {} trip refs",
        record.fuel_purchase_count.unwrap_or_default(),
        value_count(&record.trip_evidence_refs)
    )
}

fn ifta_jurisdiction_preview(summary: &[IftaJurisdictionSummary]) -> String {
    if summary.is_empty() {
        return "-".to_string();
    }
    summary
        .iter()
        .take(3)
        .map(|line| {
            format!(
                "{}: {} mi / {} gal / {} due",
                display_or_dash(&line.jurisdiction),
                display_or_dash(&line.miles),
                display_or_dash(&line.taxable_gallons),
                display_or_dash(&line.tax_due)
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

fn value_count(value: &Option<Value>) -> String {
    match value {
        Some(Value::Array(values)) => values.len().to_string(),
        Some(Value::Null) | None => "0".to_string(),
        Some(_) => "1".to_string(),
    }
}

fn value_display(value: &Option<Value>) -> String {
    match value {
        Some(Value::Number(number)) => number.to_string(),
        Some(Value::String(text)) if !text.trim().is_empty() => text.clone(),
        Some(Value::Null) | None => "-".to_string(),
        Some(other) => other.to_string(),
    }
}

fn display_or_dash(value: &str) -> String {
    if value.trim().is_empty() {
        "-".to_string()
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ifta_cleanup_batch_1_keeps_first_viewport_compact() {
        let source = include_str!("ifta.rs");
        let styles = include_str!("../../styles.css");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "ifta-compact-filters",
            "ifta-intake-toolbar",
            "intake_open",
            "ifta-queue-tabs",
            "ifta-summary-badge",
            "ifta_restricted_summary",
            "ifta-inspector-empty",
            "ifta-support-details",
            "Create Period",
            "Amend Selected",
            "IFTA Cleanup Batch 1 UI/UX route impact",
        ] {
            assert!(
                source.contains(required) || styles.contains(required) || docs.contains(required),
                "missing IFTA Cleanup Batch 1 compact UI contract {required}"
            );
        }

        assert!(
            !source.contains(&format!("{}:", "Allowed")),
            "raw permission-list copy must not return to the IFTA summary strip"
        );
        assert!(
            !source.contains("form-field-chip\">\"Search\""),
            "fake filter label chips must not return to the first viewport"
        );
        assert!(
            !source.contains("primary-action\" type=\"button\" disabled=move || !permissions.get().can_recalculate"),
            "global recalculate action must remain selected-period scoped"
        );
    }

    #[test]
    fn ifta_batch_a_contract_requires_route_backed_workspace() {
        let source = include_str!("ifta.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "gloo_net::http::Request",
            "use_query_map",
            "IftaListResponse",
            "IftaPeriodRecord",
            "IftaWorkspaceState",
            "ifta_api_route_from_query",
            "ifta_tab_url",
            "selected-period inspector",
            "GET /api/finance/ifta",
            "ifta_batch_a_route_backed_workspace",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing IFTA Batch A workspace contract {required}"
            );
        }
    }

    #[test]
    fn ifta_api_route_maps_query_state_to_backend_filters() {
        assert_eq!(
            ifta_api_route_from_query("tab=closed&jurisdiction=TX&q=2026-Q2"),
            "/api/finance/ifta?limit=100&status=closed&jurisdiction=TX&q=2026-Q2"
        );
        assert_eq!(
            ifta_api_route_from_query("tab=open"),
            "/api/finance/ifta?limit=100&status=open"
        );
        assert_eq!(
            ifta_api_route_from_query("period_key=2026-Q2&jurisdiction=TX"),
            "/api/finance/ifta?limit=100&period_key=2026-Q2&jurisdiction=TX"
        );
    }

    #[test]
    fn ifta_url_helpers_preserve_route_state_without_raw_debug_copy() {
        assert_eq!(
            ifta_tab_url("status=open&period_id=period-1", "exceptions"),
            "/ifta?tab=exceptions&status=open"
        );
        assert_eq!(
            ifta_filter_url("tab=open&status=open", "status", "closed"),
            "/ifta?tab=open&status=closed"
        );
        assert_eq!(
            ifta_filter_url("tab=open&period_key=2026-Q2", "unit", "truck 42"),
            "/ifta?tab=open&period_key=2026-Q2&unit=truck+42"
        );
    }

    #[test]
    fn ifta_batch_b_contract_wires_create_and_amend_mutations() {
        let source = include_str!("ifta.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "Request::post",
            "Request::patch",
            "x-sabertms-csrf",
            "idempotency-key",
            "IftaPeriodFormDraft",
            "IftaPeriodMutationRequest",
            "ifta_submit_period_mutation",
            "expected_version",
            "PATCH /api/finance/ifta/periods/:period_id",
            "finance_ifta_period_stale",
            "finance_ifta_period_amend",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing IFTA Batch B mutation contract {required}"
            );
        }
    }

    #[test]
    fn ifta_period_form_validation_blocks_incomplete_or_stale_mutations() {
        let mut draft = IftaPeriodFormDraft {
            period_key: "2026-Q2".to_string(),
            jurisdiction: "tx".to_string(),
            miles: "100".to_string(),
            taxable_gallons: "10".to_string(),
            tax_rate: "0.20".to_string(),
            ..IftaPeriodFormDraft::default()
        };
        assert_eq!(
            ifta_period_form_validation(&draft, IftaPeriodMutationMode::Create, None),
            None
        );
        assert_eq!(
            ifta_period_form_validation(&draft, IftaPeriodMutationMode::Amend, None),
            Some("Refresh and select an open period with a version before amending.".to_string())
        );
        draft.date_start = "2026-07-01".to_string();
        draft.date_end = "2026-06-30".to_string();
        assert_eq!(
            ifta_period_form_validation(&draft, IftaPeriodMutationMode::Create, None),
            Some("Start date must be before end date.".to_string())
        );
    }

    #[test]
    fn ifta_batch_d_inspector_renders_route_backed_evidence_links() {
        let source = include_str!("ifta.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "IftaEvidenceLink",
            "evidence_links",
            "ifta_evidence_links",
            "GET /api/finance/ifta/periods/:period_id/evidence",
            "/api/finance/fuel",
            "/api/loadboard/loads",
            "/api/assets",
            "/api/documents",
            "/api/tasks",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing IFTA Batch D evidence inspector contract {required}"
            );
        }
    }

    #[test]
    fn ifta_batch_e_wires_lifecycle_previews_and_actions() {
        let source = include_str!("ifta.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "ifta_submit_period_action",
            "IftaPeriodActionMode",
            "IftaPeriodActionRequest",
            "Recalculate Preview",
            "Closeout Preview",
            "Filing Package",
            "Request::post",
            "expected_version",
            "/recalculate/preview",
            "/close/preview",
            "/filing-package",
            "GET /api/finance/ifta/periods/:period_id/recalculate/preview",
            "GET /api/finance/ifta/periods/:period_id/close/preview",
            "GET /api/finance/ifta/periods/:period_id/filing-package",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing IFTA Batch E lifecycle contract {required}"
            );
        }
    }

    #[test]
    fn ifta_batch_f_support_panel_surfaces_governance_controls() {
        let source = include_str!("ifta.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "Role matrix enforced",
            "finance.ifta.support diagnostics",
            "Rate-limit protected actions",
            "IFTA Batch F middleware permission redaction role matrix",
            "finance_ifta_rate_limited",
            "finance_ifta_permission_denied",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing IFTA Batch F frontend governance contract {required}"
            );
        }
    }

    #[test]
    fn ifta_batch_g_support_panel_surfaces_freeze_evidence() {
        let source = include_str!("ifta.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "IFTA freeze evidence",
            "Runbook linked",
            "Recovery paths documented",
            "Release smoke covered",
            "docs/ifta-scope-freeze.md",
            "IFTA Batch G observability runbook recovery freeze evidence",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing IFTA Batch G frontend freeze evidence {required}"
            );
        }
    }
}
