use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_query_map};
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
    "Load",
    "Equipment",
    "VIN / Serial",
    "Plate",
    "Compliance",
    "Maintenance",
    "Inspection",
    "Movement",
    "Owner",
    "Risk",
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

#[derive(Clone, Debug, Deserialize)]
struct AssetListResponse {
    #[serde(default)]
    assets: Vec<AssetRow>,
}

#[derive(Clone, Debug, Deserialize)]
struct AssetCreateResponse {
    asset: AssetRow,
}

#[derive(Clone, Debug, Default, Serialize)]
struct AssetCreateDraft {
    unit_number: String,
    asset_type: String,
    status: String,
    ownership_type: String,
    equipment_class: String,
    terminal: String,
    owner: String,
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
    current_load: Option<String>,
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
    lessor: Option<String>,
    #[serde(default)]
    notes: Option<String>,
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
    assigned_state: String,
    maintenance_due: String,
    expired_compliance: bool,
    reefer_capable: bool,
    hazmat_capable: bool,
    available_now: bool,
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
                    <button
                        class="primary-action"
                        type="button"
                        on:click={
                            let navigate = navigate.clone();
                            move |_| navigate(asset_create_mode_url(), Default::default())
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
                                                <option value="company_owned">"Company owned"</option>
                                                <option value="leased">"Leased"</option>
                                                <option value="owner_operator">"Owner operator"</option>
                                                <option value="third_party">"Third party"</option>
                                            </select>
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
                                        {asset_profile_links(&asset).into_iter().map(|(label, href)| view! {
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

fn asset_cell(value: Option<String>) -> String {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "-".to_string())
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
        asset_cell(asset.current_load.clone()),
        asset_cell(asset.equipment_type.clone()),
        asset_cell(asset.vin_or_serial.clone()),
        asset_cell(asset.plate.clone()),
        asset_cell(asset.compliance_flags.clone()),
        asset_cell(asset.maintenance_due.clone()),
        asset_cell(asset.last_inspection.clone()),
        asset_cell(asset.last_movement.clone()),
        asset_cell(asset.owner.clone()),
        asset_cell(asset.risk_flags.clone()),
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
        ("Terminal".to_string(), asset_cell(asset.terminal.clone())),
        ("Status".to_string(), asset_cell(asset.status.clone())),
        (
            "Current load".to_string(),
            asset_cell(asset.current_load.clone()),
        ),
        (
            "Current location".to_string(),
            asset_cell(asset.current_location.clone()),
        ),
        ("Notes".to_string(), asset_cell(asset.notes.clone())),
        (
            "Ownership cost".to_string(),
            sensitive(asset.ownership_cost.clone()),
        ),
    ]
}

fn asset_profile_links(asset: &AssetRow) -> Vec<(String, String)> {
    let id = urlencoding::encode(asset.id.as_str()).to_string();
    vec![
        ("Loads".to_string(), format!("/loads?asset={id}")),
        ("Documents".to_string(), format!("/documents?asset={id}")),
        (
            "Maintenance".to_string(),
            format!("/assets/{id}/maintenance"),
        ),
        ("Compliance".to_string(), format!("/assets/{id}/compliance")),
        ("Tracking".to_string(), format!("/tracking?asset={id}")),
        (
            "Assignments".to_string(),
            format!("/assets/{id}/assignments"),
        ),
        ("Audit".to_string(), format!("/assets/{id}/audit")),
    ]
}

fn asset_has_permission(permissions: &[String], permission: &str) -> bool {
    permissions
        .iter()
        .any(|candidate| candidate.trim().eq_ignore_ascii_case(permission))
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
        assigned_state: value("assigned_state"),
        maintenance_due: value("maintenance_due"),
        expired_compliance: asset_query_bool(query, "expired_compliance"),
        reefer_capable: asset_query_bool(query, "reefer_capable"),
        hazmat_capable: asset_query_bool(query, "hazmat_capable"),
        available_now: asset_query_bool(query, "available_now"),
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
        "assigned_state" => filters.assigned_state = value.trim().to_string(),
        "maintenance_due" => filters.maintenance_due = value.trim().to_string(),
        "expired_compliance" => filters.expired_compliance = asset_bool_value(value),
        "reefer_capable" => filters.reefer_capable = asset_bool_value(value),
        "hazmat_capable" => filters.hazmat_capable = asset_bool_value(value),
        "available_now" => filters.available_now = asset_bool_value(value),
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
            current_load: Some("LD-42".to_string()),
            equipment_type: Some("53 dry van".to_string()),
            vin_or_serial: Some("1FUJGLDR1CLBU0001".to_string()),
            plate: Some("TX-12345".to_string()),
            compliance_flags: Some("IFTA due".to_string()),
            maintenance_due: Some("2026-06-15".to_string()),
            last_inspection: Some("2026-05-01".to_string()),
            last_movement: Some("2026-05-28".to_string()),
            owner: Some("Saber Fleet".to_string()),
            risk_flags: Some("maintenance due".to_string()),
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
            lessor: None,
            notes: None,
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
                "LD-42",
                "53 dry van",
                "1FUJGLDR1CLBU0001",
                "TX-12345",
                "IFTA due",
                "2026-06-15",
                "2026-05-01",
                "2026-05-28",
                "Saber Fleet",
                "maintenance due",
            ]
        );
        assert_eq!(asset_selected_href(&row), "/assets?selected_id=asset%201");
    }

    #[test]
    fn asset_filters_persist_in_url_and_clear_individually() {
        let query = "asset_type=tractor&status=available&equipment_type=53%20dry%20van&terminal=DFW&assigned_state=assigned&maintenance_due=due&expired_compliance=true&reefer_capable=true&hazmat_capable=true&available_now=true&out_of_service=true&retired=true&selected_id=asset-1";
        let filters = asset_filters_from_query(query);

        assert_eq!(filters.asset_type, "tractor");
        assert_eq!(filters.status, "available");
        assert_eq!(filters.equipment_type, "53 dry van");
        assert_eq!(filters.terminal, "DFW");
        assert_eq!(filters.assigned_state, "assigned");
        assert_eq!(filters.maintenance_due, "due");
        assert!(filters.expired_compliance);
        assert!(filters.reefer_capable);
        assert!(filters.hazmat_capable);
        assert!(filters.available_now);
        assert!(filters.out_of_service);
        assert!(filters.retired);
        assert_eq!(filters.selected_id, "asset-1");

        assert_eq!(
            asset_filter_url_with(query, "status", ""),
            "/assets?asset_type=tractor&equipment_type=53%20dry%20van&terminal=DFW&assigned_state=assigned&maintenance_due=due&expired_compliance=true&reefer_capable=true&hazmat_capable=true&available_now=true&out_of_service=true&retired=true&selected_id=asset-1"
        );
        assert_eq!(
            asset_filter_url_with(query, "reefer_capable", ""),
            "/assets?asset_type=tractor&status=available&equipment_type=53%20dry%20van&terminal=DFW&assigned_state=assigned&maintenance_due=due&expired_compliance=true&hazmat_capable=true&available_now=true&out_of_service=true&retired=true&selected_id=asset-1"
        );
        assert_eq!(
            asset_filters_clear_url(query),
            "/assets?selected_id=asset-1"
        );
    }

    #[test]
    fn asset_filtered_list_route_forwards_supported_filters() {
        let filters = asset_filters_from_query(
            "asset_type=trailer&status=maintenance&equipment_type=reefer&terminal=LAX&assigned_state=unassigned&maintenance_due=overdue&expired_compliance=true&available_now=true",
        );

        assert_eq!(
            asset_filtered_list_route(&filters),
            "/api/assets?limit=25&asset_type=trailer&status=maintenance&equipment_type=reefer&terminal=LAX&assigned_state=unassigned&maintenance_due=overdue&expired_compliance=true&available_now=true"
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
                current_load: None,
                equipment_type: None,
                vin_or_serial: None,
                plate: None,
                compliance_flags: None,
                maintenance_due: Some("2026-06-15".to_string()),
                last_inspection: Some("2026-05-01".to_string()),
                last_movement: Some("2026-05-28".to_string()),
                owner: Some("Zeta".to_string()),
                risk_flags: None,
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
                lessor: None,
                notes: None,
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
                current_load: None,
                equipment_type: None,
                vin_or_serial: None,
                plate: None,
                compliance_flags: None,
                maintenance_due: Some("2026-05-30".to_string()),
                last_inspection: Some("2026-05-20".to_string()),
                last_movement: Some("2026-05-29".to_string()),
                owner: Some("Alpha".to_string()),
                risk_flags: None,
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
                lessor: None,
                notes: None,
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

        let sensitive_rows = asset_profile_rows(&asset, &sensitive);
        assert!(sensitive_rows.contains(&("Ownership cost".to_string(), "$1,250/mo".to_string())));
        assert!(sensitive_rows.contains(&("Lessor".to_string(), "LeaseCo".to_string())));
    }

    #[test]
    fn asset_profile_links_cover_related_workflows() {
        let asset = asset_profile_test_row();

        assert_eq!(
            asset_profile_links(&asset),
            vec![
                ("Loads".to_string(), "/loads?asset=asset-100".to_string()),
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
        draft.ownership_type = "company_owned".to_string();
        draft.equipment_class = "Class 8".to_string();

        assert_eq!(
            asset_create_validation_error(&draft),
            Some("Terminal or owner is required.".to_string())
        );

        draft.terminal = "DFW".to_string();
        assert_eq!(asset_create_validation_error(&draft), None);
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
            current_load: Some("LD-42".to_string()),
            equipment_type: Some("53 dry van".to_string()),
            vin_or_serial: Some("1FUJGLDR1CLBU0001".to_string()),
            plate: Some("TX-12345".to_string()),
            compliance_flags: Some("IFTA due".to_string()),
            maintenance_due: Some("2026-06-15".to_string()),
            last_inspection: Some("2026-05-01".to_string()),
            last_movement: Some("2026-05-28".to_string()),
            owner: Some("Saber Fleet".to_string()),
            risk_flags: Some("maintenance due".to_string()),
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
            lessor: Some("LeaseCo".to_string()),
            notes: Some("Ready for dispatch".to_string()),
            ownership_cost: Some("$1,250/mo".to_string()),
        }
    }
}
