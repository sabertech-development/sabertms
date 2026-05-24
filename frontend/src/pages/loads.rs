use gloo_net::http::Request;
use gloo_timers::callback::Timeout;
use leptos::*;
use leptos_router::{use_navigate, use_params_map, use_query_map};
use serde::{Deserialize, Serialize};
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;

const LOADS_DATA_ROUTE: &str = "/api/loadboard/loads";
const LOADS_EXPORT_ROUTE: &str = "/api/loadboard/loads/export";
const LOADS_SESSION_ROUTE: &str = "/api/auth/session";
const LOADS_TABLE_CLASSES: &[&str] = &["loads-table-scroll", "dense-loads-table"];
const LOADS_STATUS_FILTERS: &[(&str, &str)] = &[
    ("", "Status"),
    ("entered", "Entered"),
    ("covered", "Covered"),
    ("dispatched", "Dispatched"),
    ("in-transit", "In Transit"),
    ("delivered", "Delivered"),
    ("cancelled", "Cancelled"),
];
const LOADS_DATE_RANGE_FILTERS: &[(&str, &str)] = &[
    ("", "Dates"),
    ("today", "Today"),
    ("tomorrow", "Tomorrow"),
    ("this_week", "This Week"),
    ("next_week", "Next Week"),
    ("custom", "Custom"),
];
const LOADS_SORT_OPTIONS: &[(&str, &str)] = &[
    ("updated_desc", "Updated"),
    ("updated_asc", "Updated Asc"),
    ("load_asc", "Load Asc"),
    ("load_desc", "Load Desc"),
    ("status_asc", "Status Asc"),
    ("status_desc", "Status Desc"),
    ("customer_asc", "Customer Asc"),
    ("customer_desc", "Customer Desc"),
    ("pickup_asc", "Pickup Asc"),
    ("pickup_desc", "Pickup Desc"),
    ("delivery_asc", "Delivery Asc"),
    ("delivery_desc", "Delivery Desc"),
    ("carrier_asc", "Carrier Asc"),
    ("carrier_desc", "Carrier Desc"),
    ("rate_asc", "Rate Asc"),
    ("rate_desc", "Rate Desc"),
    ("margin_asc", "Margin Asc"),
    ("margin_desc", "Margin Desc"),
    ("owner_asc", "Owner Asc"),
    ("owner_desc", "Owner Desc"),
    ("stloads_asc", "Board Asc"),
    ("stloads_desc", "Board Desc"),
];
const LOADS_COMMAND_CONTROLS: &[LoadCommandControl] = &[
    LoadCommandControl { id: "q" },
    LoadCommandControl { id: "status" },
    LoadCommandControl { id: "date_range" },
    LoadCommandControl { id: "customer" },
    LoadCommandControl { id: "carrier" },
    LoadCommandControl { id: "refresh" },
    LoadCommandControl { id: "export" },
    LoadCommandControl { id: "new_load" },
];

const LOAD_COLUMNS: &[LoadColumn] = &[
    LoadColumn {
        id: "load",
        label: "Load",
        permission: None,
        required: true,
    },
    LoadColumn {
        id: "status",
        label: "Status",
        permission: None,
        required: true,
    },
    LoadColumn {
        id: "customer",
        label: "Customer",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "origin",
        label: "Origin",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "destination",
        label: "Destination",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "pickup",
        label: "Pickup",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "delivery",
        label: "Delivery",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "carrier",
        label: "Carrier",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "driver",
        label: "Driver",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "rate",
        label: "Rate",
        permission: Some("search.accounting"),
        required: false,
    },
    LoadColumn {
        id: "margin",
        label: "Margin",
        permission: Some("search.accounting"),
        required: false,
    },
    LoadColumn {
        id: "documents",
        label: "Docs",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "tracking",
        label: "Track",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "stloads",
        label: "Board",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "updated",
        label: "Updated",
        permission: None,
        required: false,
    },
    LoadColumn {
        id: "owner",
        label: "Owner",
        permission: None,
        required: false,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LoadColumn {
    id: &'static str,
    label: &'static str,
    permission: Option<&'static str>,
    required: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadColumnState {
    visible_columns: Vec<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LoadCommandControl {
    id: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
struct LoadCommandFilters {
    query: String,
    status: String,
    date_range: String,
    customer: String,
    carrier: String,
    sort: String,
    owner: String,
    origin: String,
    destination: String,
    pickup_from: String,
    pickup_to: String,
    delivery_from: String,
    delivery_to: String,
    document_state: String,
    tracking_state: String,
    accounting_state: String,
    stloads_state: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LoadCommandPermissions {
    can_filter: bool,
    can_refresh: bool,
    can_export: bool,
    can_create_load: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct LoadSavedFilter {
    id: String,
    label: String,
    filters: LoadCommandFilters,
    builtin: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadFilterChip {
    id: &'static str,
    label: &'static str,
    value: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadDensity {
    Compact,
    Standard,
    Expanded,
}

#[derive(Clone, Debug, Deserialize)]
struct LoadsSessionResponse {
    authenticated: bool,
    user: Option<LoadsSessionUser>,
}

#[derive(Clone, Debug, Deserialize)]
struct LoadsSessionUser {
    email: String,
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct LoadRecord {
    id: String,
    load_number: String,
    status: String,
    customer_id: Option<String>,
    #[serde(default)]
    customer: Option<String>,
    origin_location_id: Option<String>,
    #[serde(default)]
    origin: Option<String>,
    destination_location_id: Option<String>,
    #[serde(default)]
    destination: Option<String>,
    #[serde(default)]
    pickup_at: Option<String>,
    #[serde(default)]
    delivery_at: Option<String>,
    #[serde(default)]
    carrier: Option<String>,
    #[serde(default)]
    driver_contact: Option<String>,
    #[serde(default)]
    rate: Option<String>,
    #[serde(default)]
    margin: Option<String>,
    #[serde(default)]
    documents: Option<String>,
    #[serde(default)]
    tracking: Option<String>,
    #[serde(default)]
    stloads_state: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    updated_at: String,
}

#[component]
pub fn LoadsPage() -> impl IntoView {
    let navigate = use_navigate();
    let query_map = use_query_map();
    let loads = create_rw_signal(Vec::<LoadRecord>::new());
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let user_permissions = create_rw_signal(Vec::<String>::new());
    let command_filters = create_rw_signal(LoadCommandFilters::default());
    let saved_views_key = create_rw_signal(load_saved_views_storage_key(None));
    let selected_view_key = create_rw_signal(load_selected_view_storage_key(None));
    let custom_saved_views = create_rw_signal(read_custom_load_saved_views(
        &saved_views_key.get_untracked(),
    ));
    let selected_saved_view = create_rw_signal(read_selected_load_saved_view(
        &selected_view_key.get_untracked(),
    ));
    let saved_view_name = create_rw_signal(String::new());
    let load_request_token = create_rw_signal(0_u64);
    let navigation_token = create_rw_signal(0_u64);
    let column_key = create_rw_signal(load_column_storage_key(None));
    let columns = create_rw_signal(LoadColumnState::from_optional_storage(
        read_load_columns(&column_key.get_untracked()).as_deref(),
    ));
    let density_key = create_rw_signal(load_density_storage_key(None));
    let density = create_rw_signal(LoadDensity::from_storage(
        read_load_density(&density_key.get_untracked()).as_deref(),
    ));
    let sort_key = create_rw_signal(load_sort_storage_key(None));

    spawn_local(async move {
        let Ok(response) = Request::get(LOADS_SESSION_ROUTE).send().await else {
            return;
        };
        if !response.ok() {
            return;
        }
        let Ok(session) = response.json::<LoadsSessionResponse>().await else {
            return;
        };
        if !session.authenticated {
            return;
        }
        if let Some(user) = session.user {
            let user_column_key = load_column_storage_key(Some(&user.email));
            let restored_columns = LoadColumnState::from_optional_storage(
                read_load_columns(&user_column_key).as_deref(),
            );
            let user_density_key = load_density_storage_key(Some(&user.email));
            let restored_density =
                LoadDensity::from_storage(read_load_density(&user_density_key).as_deref());
            column_key.set(user_column_key);
            columns.set(restored_columns);
            density_key.set(user_density_key);
            density.set(restored_density);
            let user_sort_key = load_sort_storage_key(Some(&user.email));
            let restored_sort = read_load_sort(&user_sort_key);
            if !query_map
                .get_untracked()
                .to_query_string()
                .contains("sort=")
            {
                command_filters.update(|filters| {
                    filters.sort = restored_sort.unwrap_or_default();
                });
            }
            sort_key.set(user_sort_key);
            let user_saved_views_key = load_saved_views_storage_key(Some(&user.email));
            let user_selected_view_key = load_selected_view_storage_key(Some(&user.email));
            custom_saved_views.set(read_custom_load_saved_views(&user_saved_views_key));
            selected_saved_view.set(read_selected_load_saved_view(&user_selected_view_key));
            saved_views_key.set(user_saved_views_key);
            selected_view_key.set(user_selected_view_key);
            user_permissions.set(user.permissions);
        }
    });

    let load_loads = move |filters: LoadCommandFilters| {
        load_request_token.update(|token| *token += 1);
        let request_token = load_request_token.get_untracked();
        if !should_request_loads(&filters) {
            loads.set(Vec::new());
            loading.set(false);
            error.set(None);
            return;
        }

        loading.set(true);
        error.set(None);
        let url = loads_data_url(&filters);

        spawn_local(async move {
            match Request::get(&url).send().await {
                Ok(response) if response.ok() => match response.json::<Vec<LoadRecord>>().await {
                    Ok(records) => {
                        if load_request_token.get_untracked() == request_token {
                            loads.set(records);
                        }
                    }
                    Err(_) => {
                        if load_request_token.get_untracked() == request_token {
                            error.set(Some("Loads unavailable".to_string()));
                        }
                    }
                },
                Ok(response) => {
                    if load_request_token.get_untracked() == request_token {
                        let _ = response.status();
                        error.set(Some("Loads unavailable".to_string()));
                    }
                }
                Err(_) => {
                    if load_request_token.get_untracked() == request_token {
                        error.set(Some("Loads unavailable".to_string()));
                    }
                }
            }

            if load_request_token.get_untracked() == request_token {
                loading.set(false);
            }
        });
    };

    let load_loads_for_query = load_loads.clone();
    create_effect(move |_| {
        let filters = load_filters_from_query_string(&query_map.get().to_query_string());
        if command_filters.get_untracked() != filters {
            command_filters.set(filters.clone());
        }
        let matching_view = all_load_saved_filters(&custom_saved_views.get_untracked())
            .into_iter()
            .find(|view| view.filters == filters)
            .map(|view| view.id);
        if selected_saved_view.get_untracked() != matching_view {
            selected_saved_view.set(matching_view.clone());
            write_selected_load_saved_view(
                &selected_view_key.get_untracked(),
                matching_view.as_deref(),
            );
        }
        load_loads_for_query(filters);
    });

    let schedule_load_navigation: Rc<dyn Fn(LoadCommandFilters)> = {
        let navigate = navigate.clone();
        Rc::new(move |filters: LoadCommandFilters| {
            navigation_token.update(|token| *token += 1);
            let request_token = navigation_token.get_untracked();
            let url = loads_search_url(&filters);
            let navigate = navigate.clone();
            Timeout::new(350, move || {
                if navigation_token.get_untracked() == request_token {
                    navigate(&url, Default::default());
                }
            })
            .forget();
        })
    };
    let schedule_query_navigation = schedule_load_navigation.clone();
    let schedule_status_navigation = schedule_load_navigation.clone();
    let schedule_date_navigation = schedule_load_navigation.clone();
    let schedule_sort_navigation = schedule_load_navigation.clone();
    let schedule_customer_navigation = schedule_load_navigation.clone();
    let schedule_carrier_navigation = schedule_load_navigation.clone();
    let apply_advanced_filters = schedule_load_navigation.clone();
    let clear_chip_navigation = schedule_load_navigation.clone();

    view! {
        <section class="loads-page feature-page">
            <header class="feature-header loads-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"Loads"</h1>
                </div>
            </header>

            <section class="loads-work-area" aria-label="Loads workspace">
                <div class="loads-grid-header">
                    <div>
                        <p class="eyebrow">"Load Console"</p>
                        <h2>"Production Loads"</h2>
                    </div>
                    <div class="loads-grid-tools">
                        <div class="loads-density-toggle" aria-label="Load table density">
                            {LoadDensity::options().into_iter().map(|option| {
                                view! {
                                    <button
                                        type="button"
                                        class:active=move || density.get() == option
                                        aria-pressed=move || (density.get() == option).to_string()
                                        on:click=move |_| {
                                            density.set(option);
                                            write_load_density(&density_key.get_untracked(), option);
                                        }
                                    >
                                        {option.label()}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                        <details class="loads-column-menu">
                            <summary>"Columns"</summary>
                            <div class="loads-column-panel">
                                {LOAD_COLUMNS.iter().copied().map(|column| {
                                    view! {
                                        <button
                                            type="button"
                                            class:active-column=move || columns.get().is_visible(column.id)
                                            disabled=column.required
                                            on:click=move |_| {
                                                if column.required {
                                                    return;
                                                }
                                                let mut next = columns.get_untracked();
                                                next.toggle(column.id);
                                                write_load_columns(&column_key.get_untracked(), &next);
                                                columns.set(next);
                                            }
                                        >
                                            <span>{column.label}</span>
                                            <small>{move || if column.required { "Required".to_string() } else if columns.get().is_visible(column.id) { "Shown".to_string() } else { "Hidden".to_string() }}</small>
                                        </button>
                                    }
                                }).collect_view()}
                                <button
                                    class="loads-column-reset"
                                    type="button"
                                    on:click=move |_| {
                                        let next = LoadColumnState::default();
                                        write_load_columns(&column_key.get_untracked(), &next);
                                        columns.set(next);
                                    }
                                >
                                    "Reset"
                                </button>
                            </div>
                        </details>
                        <span>{move || if loading.get() { "Loading" } else { "Live" }}</span>
                    </div>
                </div>

                <div class="loads-command-bar" aria-label="Loads commands">
                    <div class="loads-command-filters">
                        <input
                            type="search"
                            aria-label="Search loads"
                            placeholder="Load, customer, location"
                            disabled=move || !loads_command_permissions(&user_permissions.get()).can_filter
                            prop:value=move || command_filters.get().query
                            on:input=move |event| {
                                let mut next = command_filters.get_untracked();
                                next.query = event_target_value(&event);
                                command_filters.set(next.clone());
                                schedule_query_navigation(next);
                            }
                        />
                        <select
                            aria-label="Status"
                            disabled=move || !loads_command_permissions(&user_permissions.get()).can_filter
                            prop:value=move || command_filters.get().status
                            on:change=move |event| {
                                let mut next = command_filters.get_untracked();
                                next.status = event_target_value(&event);
                                command_filters.set(next.clone());
                                schedule_status_navigation(next);
                            }
                        >
                            {LOADS_STATUS_FILTERS.iter().map(|(value, label)| view! {
                                <option value=*value>{*label}</option>
                            }).collect_view()}
                        </select>
                        <select
                            aria-label="Date range"
                            disabled=move || !loads_command_permissions(&user_permissions.get()).can_filter
                            prop:value=move || command_filters.get().date_range
                            on:change=move |event| {
                                let mut next = command_filters.get_untracked();
                                next.date_range = event_target_value(&event);
                                command_filters.set(next.clone());
                                schedule_date_navigation(next);
                            }
                        >
                            {LOADS_DATE_RANGE_FILTERS.iter().map(|(value, label)| view! {
                                <option value=*value>{*label}</option>
                            }).collect_view()}
                        </select>
                        <select
                            aria-label="Sort loads"
                            disabled=move || !loads_command_permissions(&user_permissions.get()).can_filter
                            prop:value=move || load_sort_select_value(&command_filters.get().sort)
                            on:change=move |event| {
                                let mut next = command_filters.get_untracked();
                                next.sort = normalize_load_sort(Some(&event_target_value(&event)));
                                write_load_sort(&sort_key.get_untracked(), &next.sort);
                                command_filters.set(next.clone());
                                schedule_sort_navigation(next);
                            }
                        >
                            {LOADS_SORT_OPTIONS.iter().map(|(value, label)| view! {
                                <option value=*value>{*label}</option>
                            }).collect_view()}
                        </select>
                        <input
                            type="search"
                            aria-label="Customer"
                            placeholder="Customer"
                            disabled=move || !loads_command_permissions(&user_permissions.get()).can_filter
                            prop:value=move || command_filters.get().customer
                            on:input=move |event| {
                                let mut next = command_filters.get_untracked();
                                next.customer = event_target_value(&event);
                                command_filters.set(next.clone());
                                schedule_customer_navigation(next);
                            }
                        />
                        <input
                            type="search"
                            aria-label="Carrier"
                            placeholder="Carrier"
                            disabled=move || !loads_command_permissions(&user_permissions.get()).can_filter
                            prop:value=move || command_filters.get().carrier
                            on:input=move |event| {
                                let mut next = command_filters.get_untracked();
                                next.carrier = event_target_value(&event);
                                command_filters.set(next.clone());
                                schedule_carrier_navigation(next);
                            }
                        />
                    </div>
                    <div class="loads-command-actions">
                        <button
                            type="button"
                            disabled=move || loading.get() || !loads_command_permissions(&user_permissions.get()).can_refresh
                            on:click=move |_| load_loads(command_filters.get_untracked())
                        >
                            {move || if loading.get() { "Loading" } else { "Refresh" }}
                        </button>
                        <a
                            class:disabled-action=move || !loads_command_permissions(&user_permissions.get()).can_export
                            aria-disabled=move || (!loads_command_permissions(&user_permissions.get()).can_export).to_string()
                            href=move || if loads_command_permissions(&user_permissions.get()).can_export {
                                loads_export_url(&command_filters.get())
                            } else {
                                "#".to_string()
                            }
                        >
                            "Export"
                        </a>
                        <a
                            class="primary-action"
                            class:disabled-action=move || !loads_command_permissions(&user_permissions.get()).can_create_load
                            aria-disabled=move || (!loads_command_permissions(&user_permissions.get()).can_create_load).to_string()
                            href=move || if loads_command_permissions(&user_permissions.get()).can_create_load {
                                "/loads/new".to_string()
                            } else {
                                "#".to_string()
                            }
                        >
                            "New Load"
                        </a>
                    </div>
                </div>

                <details class="loads-advanced-filter-panel">
                    <summary>"Filters"</summary>
                    <div class="loads-advanced-filter-grid">
                        <input aria-label="Owner" placeholder="Owner" prop:value=move || command_filters.get().owner on:input=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.owner = event_target_value(&event);
                            command_filters.set(next);
                        }/>
                        <input aria-label="Origin" placeholder="Origin" prop:value=move || command_filters.get().origin on:input=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.origin = event_target_value(&event);
                            command_filters.set(next);
                        }/>
                        <input aria-label="Destination" placeholder="Destination" prop:value=move || command_filters.get().destination on:input=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.destination = event_target_value(&event);
                            command_filters.set(next);
                        }/>
                        <input type="date" aria-label="Pickup from" prop:value=move || command_filters.get().pickup_from on:input=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.pickup_from = event_target_value(&event);
                            command_filters.set(next);
                        }/>
                        <input type="date" aria-label="Pickup to" prop:value=move || command_filters.get().pickup_to on:input=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.pickup_to = event_target_value(&event);
                            command_filters.set(next);
                        }/>
                        <input type="date" aria-label="Delivery from" prop:value=move || command_filters.get().delivery_from on:input=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.delivery_from = event_target_value(&event);
                            command_filters.set(next);
                        }/>
                        <input type="date" aria-label="Delivery to" prop:value=move || command_filters.get().delivery_to on:input=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.delivery_to = event_target_value(&event);
                            command_filters.set(next);
                        }/>
                        <select aria-label="Document state" prop:value=move || command_filters.get().document_state on:change=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.document_state = event_target_value(&event);
                            command_filters.set(next);
                        }>
                            <option value="">"Docs"</option>
                            <option value="ready">"Ready"</option>
                            <option value="missing">"Missing"</option>
                        </select>
                        <select aria-label="Tracking state" prop:value=move || command_filters.get().tracking_state on:change=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.tracking_state = event_target_value(&event);
                            command_filters.set(next);
                        }>
                            <option value="">"Tracking"</option>
                            <option value="current">"Current"</option>
                            <option value="stale">"Stale"</option>
                            <option value="missing">"Missing"</option>
                        </select>
                        <select
                            aria-label="Accounting state"
                            disabled=move || !has_load_permission(&user_permissions.get(), "search.accounting")
                            prop:value=move || command_filters.get().accounting_state
                            on:change=move |event| {
                                let mut next = command_filters.get_untracked();
                                next.accounting_state = event_target_value(&event);
                                command_filters.set(next);
                            }
                        >
                            <option value="">"Acct"</option>
                            <option value="clear">"Clear"</option>
                            <option value="hold">"Hold"</option>
                            <option value="review">"Review"</option>
                        </select>
                        <select aria-label="STLoads state" prop:value=move || command_filters.get().stloads_state on:change=move |event| {
                            let mut next = command_filters.get_untracked();
                            next.stloads_state = event_target_value(&event);
                            command_filters.set(next);
                        }>
                            <option value="">"Board"</option>
                            <option value="internal">"Internal"</option>
                            <option value="queued">"Queued"</option>
                            <option value="posted">"Posted"</option>
                            <option value="failed">"Failed"</option>
                        </select>
                        <button type="button" on:click=move |_| apply_advanced_filters(command_filters.get_untracked())>"Apply"</button>
                    </div>
                </details>

                <div class="loads-filter-chip-row" aria-label="Active load filters">
                    {move || {
                        active_load_filter_chips(&command_filters.get(), &user_permissions.get())
                            .into_iter()
                            .map(|chip| {
                                let chip_id = chip.id;
                                let chip_label = chip.label;
                                let chip_value = chip.value;
                                let clear_navigation = clear_chip_navigation.clone();
                                view! {
                                    <button type="button" on:click=move |_| {
                                        let mut next = command_filters.get_untracked();
                                        clear_load_filter(&mut next, chip_id);
                                        command_filters.set(next.clone());
                                        clear_navigation(next);
                                    }>
                                        <span>{chip_label}</span>
                                        <strong>{chip_value}</strong>
                                    </button>
                                }
                            })
                            .collect_view()
                    }}
                </div>

                <div class="loads-saved-filter-bar" aria-label="Load saved filters">
                    <div class="loads-saved-filter-list">
                        {move || all_load_saved_filters(&custom_saved_views.get()).into_iter().map(|view_record| {
                            let view_id = view_record.id.clone();
                            let view_id_for_class = view_id.clone();
                            let view_id_for_click = view_id.clone();
                            let view_label = view_record.label.clone();
                            let view_filters = view_record.filters.clone();
                            let navigate = navigate.clone();
                            view! {
                                <button
                                    type="button"
                                    class:active=move || selected_saved_view.get().as_deref() == Some(view_id_for_class.as_str())
                                    on:click=move |_| {
                                        selected_saved_view.set(Some(view_id_for_click.clone()));
                                        write_selected_load_saved_view(&selected_view_key.get_untracked(), Some(&view_id_for_click));
                                        navigate(&loads_search_url(&view_filters), Default::default());
                                    }
                                >
                                    {view_label}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                    <form
                        class="loads-save-filter"
                        on:submit=move |event| {
                            event.prevent_default();
                            if saved_view_name.get_untracked().trim().is_empty() {
                                return;
                            }
                            let view_record = custom_load_saved_view(&saved_view_name.get_untracked(), &command_filters.get_untracked());
                            custom_saved_views.update(|views| {
                                views.retain(|view| !view.label.eq_ignore_ascii_case(&view_record.label));
                                views.push(view_record.clone());
                            });
                            let stored = custom_saved_views.get_untracked();
                            write_custom_load_saved_views(&saved_views_key.get_untracked(), &stored);
                            selected_saved_view.set(Some(view_record.id.clone()));
                            write_selected_load_saved_view(&selected_view_key.get_untracked(), Some(&view_record.id));
                            saved_view_name.set(String::new());
                        }
                    >
                        <input
                            type="text"
                            aria-label="Saved filter name"
                            placeholder="View name"
                            prop:value=move || saved_view_name.get()
                            on:input=move |event| saved_view_name.set(event_target_value(&event))
                        />
                        <button type="submit">"Save"</button>
                    </form>
                </div>

                {move || error.get().map(|message| view! {
                    <div class="loads-error" role="alert">{message}</div>
                })}

                <div class=move || format!("{} {}", LOADS_TABLE_CLASSES.join(" "), density.get().class_name())>
                    <table>
                        <thead>
                            <tr>
                                {move || columns.get().visible_columns_for_permissions(&user_permissions.get()).into_iter().map(|column| {
                                    view! { <th scope="col">{column.label}</th> }
                                }).collect_view()}
                            </tr>
                        </thead>
                        <tbody>
                            {move || {
                                if loading.get() && loads.get().is_empty() {
                                    view! {
                                        <tr>
                                            <td class="loads-table-state" colspan=move || columns.get().visible_columns_for_permissions(&user_permissions.get()).len().to_string()>"Loading"</td>
                                        </tr>
                                    }
                                    .into_view()
                                } else if loads.get().is_empty() && error.get().is_none() {
                                    view! {
                                        <tr>
                                            <td class="loads-table-state" colspan=move || columns.get().visible_columns_for_permissions(&user_permissions.get()).len().to_string()>"No records"</td>
                                        </tr>
                                    }
                                    .into_view()
                                } else {
                                    let visible_columns = columns.get().visible_columns_for_permissions(&user_permissions.get());
                                    loads
                                        .get()
                                        .into_iter()
                                        .map(|load| view! {
                                            <tr class=load_row_class(&load)>
                                                {visible_columns.iter().copied().map(|column| {
                                                    view! { <td>{load_cell(&load, column)}</td> }
                                                }).collect_view()}
                                            </tr>
                                        })
                                        .collect_view()
                                        .into_view()
                                }
                            }}
                        </tbody>
                    </table>
                </div>
            </section>
        </section>
    }
}

impl Default for LoadColumnState {
    fn default() -> Self {
        Self {
            visible_columns: LOAD_COLUMNS.iter().map(|column| column.id).collect(),
        }
    }
}

impl LoadColumnState {
    fn from_optional_storage(raw: Option<&str>) -> Self {
        let Some(raw) = raw else {
            return Self::default();
        };
        Self::from_storage(raw)
    }

    fn from_storage(raw: &str) -> Self {
        let mut visible_columns = Vec::<&'static str>::new();
        for column in LOAD_COLUMNS.iter().filter(|column| column.required) {
            visible_columns.push(column.id);
        }

        for id in raw.split(',').map(str::trim).filter(|id| !id.is_empty()) {
            if let Some(column) = LOAD_COLUMNS.iter().find(|column| column.id == id) {
                if !visible_columns.contains(&column.id) {
                    visible_columns.push(column.id);
                }
            }
        }

        Self { visible_columns }
    }

    fn visible_columns_for_permissions(&self, permissions: &[String]) -> Vec<LoadColumn> {
        self.visible_columns
            .iter()
            .filter_map(|id| LOAD_COLUMNS.iter().find(|column| column.id == *id))
            .copied()
            .filter(|column| {
                column
                    .permission
                    .map(|permission| has_load_permission(permissions, permission))
                    .unwrap_or(true)
            })
            .collect()
    }

    fn is_visible(&self, id: &str) -> bool {
        self.visible_columns.contains(&id)
    }

    fn toggle(&mut self, id: &'static str) {
        let Some(column) = LOAD_COLUMNS.iter().find(|column| column.id == id) else {
            return;
        };

        if column.required {
            return;
        }

        if let Some(index) = self
            .visible_columns
            .iter()
            .position(|visible| visible == &id)
        {
            self.visible_columns.remove(index);
        } else {
            self.visible_columns.push(id);
        }
    }

    fn storage_value(&self) -> String {
        self.visible_columns.join(",")
    }
}

impl LoadDensity {
    fn options() -> [Self; 3] {
        [Self::Compact, Self::Standard, Self::Expanded]
    }

    fn from_storage(raw: Option<&str>) -> Self {
        match raw.unwrap_or_default().trim().to_ascii_lowercase().as_str() {
            "compact" => Self::Compact,
            "expanded" => Self::Expanded,
            _ => Self::Standard,
        }
    }

    fn storage_value(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Standard => "standard",
            Self::Expanded => "expanded",
        }
    }

    fn class_name(self) -> &'static str {
        match self {
            Self::Compact => "loads-density-compact",
            Self::Standard => "loads-density-standard",
            Self::Expanded => "loads-density-expanded",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Standard => "Standard",
            Self::Expanded => "Expanded",
        }
    }
}

fn visible_load_columns(permissions: &[String]) -> Vec<LoadColumn> {
    LoadColumnState::default().visible_columns_for_permissions(permissions)
}

fn has_load_permission(permissions: &[String], required: &str) -> bool {
    permissions
        .iter()
        .any(|permission| permission.eq_ignore_ascii_case(required))
}

fn loads_command_permissions(permissions: &[String]) -> LoadCommandPermissions {
    let can_loads = has_load_permission(permissions, "search.loads");
    let can_export = has_load_permission(permissions, "search.export")
        || has_load_permission(permissions, "search.admin");

    LoadCommandPermissions {
        can_filter: can_loads,
        can_refresh: can_loads,
        can_export,
        can_create_load: can_loads,
    }
}

fn loads_export_url(filters: &LoadCommandFilters) -> String {
    filtered_loads_url(LOADS_EXPORT_ROUTE, filters)
}

fn normalize_load_sort(value: Option<&str>) -> String {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return String::new();
    };

    if LOADS_SORT_OPTIONS
        .iter()
        .any(|(sort_value, _)| sort_value.eq_ignore_ascii_case(value))
    {
        value.to_ascii_lowercase()
    } else {
        "updated_desc".to_string()
    }
}

fn load_sort_select_value(value: &str) -> String {
    let normalized = normalize_load_sort(Some(value));
    if normalized.is_empty() {
        "updated_desc".to_string()
    } else {
        normalized
    }
}

fn load_sort_label(value: &str) -> Option<&'static str> {
    LOADS_SORT_OPTIONS
        .iter()
        .find(|(sort_value, _)| *sort_value == value)
        .map(|(_, label)| *label)
}

fn push_load_export_param(params: &mut Vec<String>, key: &str, value: &str) {
    let value = value.trim();
    if value.is_empty() {
        return;
    }

    params.push(format!("{key}={}", urlencoding::encode(value)));
}

fn loads_data_url(filters: &LoadCommandFilters) -> String {
    filtered_loads_url(LOADS_DATA_ROUTE, filters)
}

fn loads_search_url(filters: &LoadCommandFilters) -> String {
    filtered_loads_url("/loads", filters)
}

fn filtered_loads_url(route: &str, filters: &LoadCommandFilters) -> String {
    let mut params = Vec::<String>::new();
    push_load_export_param(&mut params, "q", &filters.query);
    push_load_export_param(&mut params, "status", &filters.status);
    push_load_export_param(&mut params, "date_range", &filters.date_range);
    push_load_export_param(&mut params, "sort", &filters.sort);
    push_load_export_param(&mut params, "customer", &filters.customer);
    push_load_export_param(&mut params, "carrier", &filters.carrier);
    push_load_export_param(&mut params, "owner", &filters.owner);
    push_load_export_param(&mut params, "origin", &filters.origin);
    push_load_export_param(&mut params, "destination", &filters.destination);
    push_load_export_param(&mut params, "pickup_from", &filters.pickup_from);
    push_load_export_param(&mut params, "pickup_to", &filters.pickup_to);
    push_load_export_param(&mut params, "delivery_from", &filters.delivery_from);
    push_load_export_param(&mut params, "delivery_to", &filters.delivery_to);
    push_load_export_param(&mut params, "document_state", &filters.document_state);
    push_load_export_param(&mut params, "tracking_state", &filters.tracking_state);
    push_load_export_param(&mut params, "accounting_state", &filters.accounting_state);
    push_load_export_param(&mut params, "stloads_state", &filters.stloads_state);

    if params.is_empty() {
        route.to_string()
    } else {
        format!("{}?{}", route, params.join("&"))
    }
}

fn should_request_loads(filters: &LoadCommandFilters) -> bool {
    filters.query.trim().chars().count() >= 2
        || !filters.status.trim().is_empty()
        || !filters.date_range.trim().is_empty()
        || !filters.customer.trim().is_empty()
        || !filters.carrier.trim().is_empty()
        || !filters.owner.trim().is_empty()
        || !filters.origin.trim().is_empty()
        || !filters.destination.trim().is_empty()
        || !filters.pickup_from.trim().is_empty()
        || !filters.pickup_to.trim().is_empty()
        || !filters.delivery_from.trim().is_empty()
        || !filters.delivery_to.trim().is_empty()
        || !filters.document_state.trim().is_empty()
        || !filters.tracking_state.trim().is_empty()
        || !filters.accounting_state.trim().is_empty()
        || !filters.stloads_state.trim().is_empty()
}

fn load_filters_from_query_string(query: &str) -> LoadCommandFilters {
    let mut filters = LoadCommandFilters::default();
    let query = query.trim().trim_start_matches('?');
    for pair in query.split('&').filter(|pair| !pair.trim().is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        let value = urlencoding::decode(value)
            .map(|value| value.into_owned())
            .unwrap_or_else(|_| value.to_string());
        match key {
            "q" => filters.query = value,
            "status" => filters.status = value,
            "date_range" => filters.date_range = value,
            "sort" => filters.sort = normalize_load_sort(Some(&value)),
            "customer" => filters.customer = value,
            "carrier" => filters.carrier = value,
            "owner" => filters.owner = value,
            "origin" => filters.origin = value,
            "destination" => filters.destination = value,
            "pickup_from" => filters.pickup_from = value,
            "pickup_to" => filters.pickup_to = value,
            "delivery_from" => filters.delivery_from = value,
            "delivery_to" => filters.delivery_to = value,
            "document_state" => filters.document_state = value,
            "tracking_state" => filters.tracking_state = value,
            "accounting_state" => filters.accounting_state = value,
            "stloads_state" => filters.stloads_state = value,
            _ => {}
        }
    }

    filters
}

fn active_load_filter_chips(
    filters: &LoadCommandFilters,
    permissions: &[String],
) -> Vec<LoadFilterChip> {
    let mut chips = Vec::new();
    push_load_filter_chip(&mut chips, "q", "Search", &filters.query);
    push_load_filter_chip(&mut chips, "status", "Status", &filters.status);
    push_load_filter_chip(&mut chips, "date_range", "Dates", &filters.date_range);
    if !filters.sort.trim().is_empty() {
        push_load_filter_chip(
            &mut chips,
            "sort",
            "Sort",
            load_sort_label(&filters.sort).unwrap_or(filters.sort.as_str()),
        );
    }
    push_load_filter_chip(&mut chips, "customer", "Customer", &filters.customer);
    push_load_filter_chip(&mut chips, "carrier", "Carrier", &filters.carrier);
    push_load_filter_chip(&mut chips, "owner", "Owner", &filters.owner);
    push_load_filter_chip(&mut chips, "origin", "Origin", &filters.origin);
    push_load_filter_chip(&mut chips, "destination", "Dest", &filters.destination);
    push_load_filter_chip(
        &mut chips,
        "pickup_from",
        "Pickup From",
        &filters.pickup_from,
    );
    push_load_filter_chip(&mut chips, "pickup_to", "Pickup To", &filters.pickup_to);
    push_load_filter_chip(
        &mut chips,
        "delivery_from",
        "Delivery From",
        &filters.delivery_from,
    );
    push_load_filter_chip(
        &mut chips,
        "delivery_to",
        "Delivery To",
        &filters.delivery_to,
    );
    push_load_filter_chip(
        &mut chips,
        "document_state",
        "Docs",
        &filters.document_state,
    );
    push_load_filter_chip(
        &mut chips,
        "tracking_state",
        "Track",
        &filters.tracking_state,
    );
    if has_load_permission(permissions, "search.accounting") {
        push_load_filter_chip(
            &mut chips,
            "accounting_state",
            "Acct",
            &filters.accounting_state,
        );
    }
    push_load_filter_chip(&mut chips, "stloads_state", "Board", &filters.stloads_state);
    chips
}

fn push_load_filter_chip(
    chips: &mut Vec<LoadFilterChip>,
    id: &'static str,
    label: &'static str,
    value: &str,
) {
    let value = value.trim();
    if !value.is_empty() {
        chips.push(LoadFilterChip {
            id,
            label,
            value: value.to_string(),
        });
    }
}

fn clear_load_filter(filters: &mut LoadCommandFilters, id: &str) {
    match id {
        "q" => filters.query.clear(),
        "status" => filters.status.clear(),
        "date_range" => filters.date_range.clear(),
        "sort" => filters.sort.clear(),
        "customer" => filters.customer.clear(),
        "carrier" => filters.carrier.clear(),
        "owner" => filters.owner.clear(),
        "origin" => filters.origin.clear(),
        "destination" => filters.destination.clear(),
        "pickup_from" => filters.pickup_from.clear(),
        "pickup_to" => filters.pickup_to.clear(),
        "delivery_from" => filters.delivery_from.clear(),
        "delivery_to" => filters.delivery_to.clear(),
        "document_state" => filters.document_state.clear(),
        "tracking_state" => filters.tracking_state.clear(),
        "accounting_state" => filters.accounting_state.clear(),
        "stloads_state" => filters.stloads_state.clear(),
        _ => {}
    }
}

fn builtin_load_saved_filters() -> Vec<LoadSavedFilter> {
    vec![
        builtin_load_saved_filter("active", "Active", "", "", "", "", ""),
        builtin_load_saved_filter("uncovered", "Uncovered", "", "entered", "", "", ""),
        builtin_load_saved_filter("covered", "Covered", "", "covered", "", "", ""),
        builtin_load_saved_filter("in-transit", "In Transit", "", "in-transit", "", "", ""),
        builtin_load_saved_filter("delivered", "Delivered", "", "delivered", "", "", ""),
        builtin_load_saved_filter("exceptions", "Exceptions", "exception", "", "", "", ""),
        builtin_load_saved_filter("needs-docs", "Needs Docs", "missing docs", "", "", "", ""),
        builtin_load_saved_filter(
            "needs-billing",
            "Needs Billing",
            "billing hold",
            "",
            "",
            "",
            "",
        ),
        builtin_load_saved_filter("stloads-posted", "STLoads Posted", "posted", "", "", "", ""),
    ]
}

fn builtin_load_saved_filter(
    id: &str,
    label: &str,
    query: &str,
    status: &str,
    date_range: &str,
    customer: &str,
    carrier: &str,
) -> LoadSavedFilter {
    LoadSavedFilter {
        id: id.to_string(),
        label: label.to_string(),
        filters: LoadCommandFilters {
            query: query.to_string(),
            status: status.to_string(),
            date_range: date_range.to_string(),
            customer: customer.to_string(),
            carrier: carrier.to_string(),
            ..Default::default()
        },
        builtin: true,
    }
}

fn all_load_saved_filters(custom: &[LoadSavedFilter]) -> Vec<LoadSavedFilter> {
    let mut views = builtin_load_saved_filters();
    views.extend(custom.iter().filter(|view| !view.builtin).cloned());
    views
}

fn custom_load_saved_view(name: &str, filters: &LoadCommandFilters) -> LoadSavedFilter {
    let label = name.trim();
    let id = format!(
        "custom-{}",
        label
            .to_ascii_lowercase()
            .chars()
            .map(|character| if character.is_ascii_alphanumeric() {
                character
            } else {
                '-'
            })
            .collect::<String>()
            .split('-')
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("-")
    );

    LoadSavedFilter {
        id,
        label: label.to_string(),
        filters: filters.clone(),
        builtin: false,
    }
}

fn encode_custom_load_saved_views(views: &[LoadSavedFilter]) -> String {
    serde_json::to_string(views).unwrap_or_else(|_| "[]".to_string())
}

fn decode_custom_load_saved_views(raw: &str) -> Vec<LoadSavedFilter> {
    serde_json::from_str::<Vec<LoadSavedFilter>>(raw)
        .unwrap_or_default()
        .into_iter()
        .filter(|view| !view.builtin && !view.label.trim().is_empty())
        .collect()
}

fn load_saved_views_storage_key(user_email: Option<&str>) -> String {
    format!(
        "sabertms-loads-saved-views-{}",
        load_storage_user(user_email)
    )
}

fn load_selected_view_storage_key(user_email: Option<&str>) -> String {
    format!(
        "sabertms-loads-selected-view-{}",
        load_storage_user(user_email)
    )
}

fn load_storage_user(user_email: Option<&str>) -> String {
    user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string())
}

#[cfg(target_arch = "wasm32")]
fn read_custom_load_saved_views(key: &str) -> Vec<LoadSavedFilter> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
        .map(|raw| decode_custom_load_saved_views(&raw))
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn read_custom_load_saved_views(_key: &str) -> Vec<LoadSavedFilter> {
    Vec::new()
}

#[cfg(target_arch = "wasm32")]
fn write_custom_load_saved_views(key: &str, views: &[LoadSavedFilter]) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, &encode_custom_load_saved_views(views));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_custom_load_saved_views(_key: &str, views: &[LoadSavedFilter]) {
    let _ = encode_custom_load_saved_views(views);
}

#[cfg(target_arch = "wasm32")]
fn read_selected_load_saved_view(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
        .filter(|value| !value.trim().is_empty())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_selected_load_saved_view(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_selected_load_saved_view(key: &str, view_id: Option<&str>) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        if let Some(view_id) = view_id.filter(|value| !value.trim().is_empty()) {
            let _ = storage.set_item(key, view_id);
        } else {
            let _ = storage.remove_item(key);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_selected_load_saved_view(_key: &str, view_id: Option<&str>) {
    let _ = view_id;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoadSeverity {
    Late,
    AtRisk,
    MissingCarrier,
    MissingDocuments,
    TrackingGap,
    BillingHold,
    StloadsSyncFailure,
}

impl LoadSeverity {
    fn class_name(self) -> &'static str {
        match self {
            Self::Late => "loads-severity-late",
            Self::AtRisk => "loads-severity-at-risk",
            Self::MissingCarrier => "loads-severity-missing-carrier",
            Self::MissingDocuments => "loads-severity-missing-documents",
            Self::TrackingGap => "loads-severity-tracking-gap",
            Self::BillingHold => "loads-severity-billing-hold",
            Self::StloadsSyncFailure => "loads-severity-stloads-sync-failure",
        }
    }
}

fn load_row_class(load: &LoadRecord) -> String {
    let mut classes = vec!["loads-row".to_string()];
    classes.extend(
        load_severities(load)
            .into_iter()
            .map(|severity| severity.class_name().to_string()),
    );
    classes.join(" ")
}

fn load_severities(load: &LoadRecord) -> Vec<LoadSeverity> {
    let mut severities = Vec::new();

    if text_has_any(Some(&load.status), &["late", "missed", "past due"]) {
        severities.push(LoadSeverity::Late);
    }

    if text_has_any(Some(&load.status), &["risk", "watch", "exception"]) {
        severities.push(LoadSeverity::AtRisk);
    }

    if missing_text(load.carrier.as_deref()) && !is_terminal_load_status(&load.status) {
        severities.push(LoadSeverity::MissingCarrier);
    }

    if text_has_any(
        load.documents.as_deref(),
        &["missing", "needed", "required", "hold"],
    ) {
        severities.push(LoadSeverity::MissingDocuments);
    }

    if text_has_any(
        load.tracking.as_deref(),
        &["gap", "stale", "missing", "needed", "offline"],
    ) {
        severities.push(LoadSeverity::TrackingGap);
    }

    if text_has_any(Some(&load.status), &["billing hold"])
        || text_has_any(load.rate.as_deref(), &["hold", "review"])
        || text_has_any(load.margin.as_deref(), &["hold", "review", "negative"])
    {
        severities.push(LoadSeverity::BillingHold);
    }

    if text_has_any(
        load.stloads_state.as_deref(),
        &["fail", "error", "rejected", "sync failed"],
    ) {
        severities.push(LoadSeverity::StloadsSyncFailure);
    }

    severities
}

fn text_has_any(value: Option<&str>, needles: &[&str]) -> bool {
    let Some(value) = value else {
        return false;
    };
    let value = value.trim().to_ascii_lowercase();
    !value.is_empty() && needles.iter().any(|needle| value.contains(needle))
}

fn missing_text(value: Option<&str>) -> bool {
    value
        .map(str::trim)
        .map(|value| value.is_empty() || value == "-")
        .unwrap_or(true)
}

fn is_terminal_load_status(status: &str) -> bool {
    text_has_any(
        Some(status),
        &["delivered", "closed", "cancelled", "canceled", "void"],
    )
}

fn load_cell(load: &LoadRecord, column: LoadColumn) -> View {
    match column.id {
        "load" => view! { <a href=format!("/loads/{}", load.id)>{load.load_number.clone()}</a> }
            .into_view(),
        "status" => text_cell(&load.status),
        "customer" => text_cell(&preferred_value(
            load.customer.as_deref(),
            load.customer_id.as_deref(),
        )),
        "origin" => text_cell(&preferred_value(
            load.origin.as_deref(),
            load.origin_location_id.as_deref(),
        )),
        "destination" => text_cell(&preferred_value(
            load.destination.as_deref(),
            load.destination_location_id.as_deref(),
        )),
        "pickup" => text_cell(
            &load
                .pickup_at
                .as_deref()
                .map(compact_timestamp)
                .unwrap_or_else(empty_cell),
        ),
        "delivery" => text_cell(
            &load
                .delivery_at
                .as_deref()
                .map(compact_timestamp)
                .unwrap_or_else(empty_cell),
        ),
        "carrier" => text_cell(&load.carrier.as_deref().unwrap_or("-")),
        "driver" => text_cell(&load.driver_contact.as_deref().unwrap_or("-")),
        "rate" => text_cell(&load.rate.as_deref().unwrap_or("-")),
        "margin" => text_cell(&load.margin.as_deref().unwrap_or("-")),
        "documents" => text_cell(&load.documents.as_deref().unwrap_or("-")),
        "tracking" => text_cell(&load.tracking.as_deref().unwrap_or("-")),
        "stloads" => text_cell(&load.stloads_state.as_deref().unwrap_or("-")),
        "updated" => text_cell(&compact_timestamp(&load.updated_at)),
        "owner" => text_cell(&load.owner.as_deref().unwrap_or("-")),
        _ => text_cell("-"),
    }
}

fn text_cell(value: &str) -> View {
    view! { <span>{value.to_string()}</span> }.into_view()
}

fn preferred_value(primary: Option<&str>, fallback: Option<&str>) -> String {
    primary
        .filter(|value| !value.trim().is_empty())
        .or(fallback)
        .unwrap_or("-")
        .to_string()
}

fn empty_cell() -> String {
    "-".to_string()
}

fn compact_timestamp(value: &str) -> String {
    value
        .split_once('T')
        .map(|(date, time)| format!("{} {}", date, time.chars().take(5).collect::<String>()))
        .unwrap_or_else(|| value.to_string())
}

fn load_column_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());

    format!("sabertms-loads-columns-{user}")
}

fn load_density_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());

    format!("sabertms-loads-density-{user}")
}

fn load_sort_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());

    format!("sabertms-loads-sort-{user}")
}

#[cfg(target_arch = "wasm32")]
fn read_load_columns(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_load_columns(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_load_columns(key: &str, state: &LoadColumnState) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, &state.storage_value());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_load_columns(_key: &str, state: &LoadColumnState) {
    let _ = state.storage_value();
}

#[cfg(target_arch = "wasm32")]
fn read_load_density(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_load_density(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_load_density(key: &str, density: LoadDensity) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, density.storage_value());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_load_density(_key: &str, density: LoadDensity) {
    let _ = density.storage_value();
}

#[cfg(target_arch = "wasm32")]
fn read_load_sort(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
        .map(|value| normalize_load_sort(Some(&value)))
        .filter(|value| !value.is_empty())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_load_sort(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_load_sort(key: &str, sort: &str) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let sort = normalize_load_sort(Some(sort));
        if sort.is_empty() {
            let _ = storage.remove_item(key);
        } else {
            let _ = storage.set_item(key, &sort);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_load_sort(_key: &str, sort: &str) {
    let _ = normalize_load_sort(Some(sort));
}

#[component]
pub fn LoadDetailPage() -> impl IntoView {
    let params = use_params_map();
    let load_id = create_memo(move |_| {
        params
            .get()
            .get("load_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });

    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>{move || format!("Load {}", load_id.get())}</h1>
                </div>
                <button class="primary-action" type="button">"Push to STLoads"</button>
            </header>

            <nav class="detail-subnav" aria-label="Load sections">
                <a class="active" href="#">"Overview"</a>
                <a href="#">"Stops"</a>
                <a href="#">"Rates"</a>
                <a href="#">"Documents"</a>
                <a href="#">"Loadboard"</a>
                <a href="#">"Events"</a>
            </nav>

            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>"Load Workspace"</h2>
                    <div class="grid-tools">
                        <button type="button">"Refresh"</button>
                        <button type="button">"Audit"</button>
                    </div>
                </div>
                <div class="detail-placeholder">
                    <p class="eyebrow">"Record"</p>
                    <h2>{move || load_id.get()}</h2>
                    <p>"Search results now land on a stable load detail route. The next pass can bind this screen to the load profile API."</p>
                </div>
            </section>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_loads_shell_uses_backend_route_and_dense_scroll_table() {
        assert_eq!(LOADS_DATA_ROUTE, "/api/loadboard/loads");
        assert!(LOADS_TABLE_CLASSES.contains(&"loads-table-scroll"));
        assert!(LOADS_TABLE_CLASSES.contains(&"dense-loads-table"));
    }

    #[test]
    fn loads_table_column_set_matches_production_contract_and_permissions() {
        let labels: Vec<&str> = visible_load_columns(&["search.loads".to_string()])
            .into_iter()
            .map(|column| column.label)
            .collect();

        assert_eq!(
            labels,
            vec![
                "Load",
                "Status",
                "Customer",
                "Origin",
                "Destination",
                "Pickup",
                "Delivery",
                "Carrier",
                "Driver",
                "Docs",
                "Track",
                "Board",
                "Updated",
                "Owner",
            ]
        );

        let accounting_labels: Vec<&str> =
            visible_load_columns(&["search.loads".to_string(), "search.accounting".to_string()])
                .into_iter()
                .map(|column| column.label)
                .collect();

        assert!(accounting_labels.contains(&"Rate"));
        assert!(accounting_labels.contains(&"Margin"));
    }

    #[test]
    fn load_column_state_keeps_required_identity_columns_visible() {
        let state = LoadColumnState::from_storage("customer,origin");
        let labels: Vec<&str> = state
            .visible_columns_for_permissions(&["search.loads".to_string()])
            .into_iter()
            .map(|column| column.label)
            .collect();

        assert_eq!(labels, vec!["Load", "Status", "Customer", "Origin"]);
    }

    #[test]
    fn load_column_state_persists_and_restores_supported_columns() {
        let mut state = LoadColumnState::default();
        state.toggle("carrier");
        state.toggle("driver");
        state.toggle("unknown");

        assert!(!state.is_visible("carrier"));
        assert!(!state.is_visible("driver"));
        assert!(state.is_visible("load"));

        let restored = LoadColumnState::from_storage(&state.storage_value());
        assert!(!restored.is_visible("carrier"));
        assert!(!restored.is_visible("driver"));
        assert!(restored.is_visible("load"));
    }

    #[test]
    fn load_column_storage_key_is_user_scoped() {
        assert_eq!(
            load_column_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms-loads-columns-operator@sabertechlogistics.com"
        );
        assert_eq!(
            load_column_storage_key(None),
            "sabertms-loads-columns-workspace"
        );
    }

    #[test]
    fn load_density_normalizes_storage_values() {
        assert_eq!(
            LoadDensity::from_storage(Some("compact")),
            LoadDensity::Compact
        );
        assert_eq!(
            LoadDensity::from_storage(Some("expanded")),
            LoadDensity::Expanded
        );
        assert_eq!(
            LoadDensity::from_storage(Some("bad")),
            LoadDensity::Standard
        );
        assert_eq!(LoadDensity::from_storage(None), LoadDensity::Standard);
    }

    #[test]
    fn load_density_classes_are_stable() {
        assert_eq!(LoadDensity::Compact.class_name(), "loads-density-compact");
        assert_eq!(LoadDensity::Standard.class_name(), "loads-density-standard");
        assert_eq!(LoadDensity::Expanded.class_name(), "loads-density-expanded");
    }

    #[test]
    fn load_density_storage_key_is_user_scoped() {
        assert_eq!(
            load_density_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms-loads-density-operator@sabertechlogistics.com"
        );
        assert_eq!(
            load_density_storage_key(None),
            "sabertms-loads-density-workspace"
        );
    }

    #[test]
    fn load_severity_mapping_marks_required_operational_risks() {
        let mut load = test_load_record();
        load.status = "Late delivery".to_string();
        load.carrier = None;
        load.documents = Some("Missing POD".to_string());
        load.tracking = Some("Tracking gap".to_string());
        load.margin = Some("Billing hold".to_string());
        load.stloads_state = Some("Sync failed".to_string());

        let severities = load_severities(&load);

        assert!(severities.contains(&LoadSeverity::Late));
        assert!(severities.contains(&LoadSeverity::MissingCarrier));
        assert!(severities.contains(&LoadSeverity::MissingDocuments));
        assert!(severities.contains(&LoadSeverity::TrackingGap));
        assert!(severities.contains(&LoadSeverity::BillingHold));
        assert!(severities.contains(&LoadSeverity::StloadsSyncFailure));
    }

    #[test]
    fn load_row_class_combines_stable_severity_classes() {
        let mut load = test_load_record();
        load.status = "At risk".to_string();
        load.carrier = Some("Blue Line Transport".to_string());

        assert_eq!(load_row_class(&load), "loads-row loads-severity-at-risk");
    }

    #[test]
    fn delivered_load_without_carrier_is_not_marked_missing_carrier() {
        let mut load = test_load_record();
        load.status = "Delivered".to_string();
        load.carrier = None;

        assert!(!load_severities(&load).contains(&LoadSeverity::MissingCarrier));
    }

    #[test]
    fn loads_command_bar_defines_required_operator_controls() {
        let controls: Vec<&str> = LOADS_COMMAND_CONTROLS
            .iter()
            .map(|control| control.id)
            .collect();

        assert_eq!(
            controls,
            vec![
                "q",
                "status",
                "date_range",
                "customer",
                "carrier",
                "refresh",
                "export",
                "new_load",
            ]
        );
    }

    #[test]
    fn loads_command_bar_permissions_disable_unavailable_actions() {
        let read_only = loads_command_permissions(&["search.loads".to_string()]);
        assert!(read_only.can_filter);
        assert!(read_only.can_refresh);
        assert!(!read_only.can_export);
        assert!(read_only.can_create_load);

        let export_only = loads_command_permissions(&["search.export".to_string()]);
        assert!(!export_only.can_filter);
        assert!(!export_only.can_refresh);
        assert!(export_only.can_export);
        assert!(!export_only.can_create_load);
    }

    #[test]
    fn loads_export_url_keeps_filters_in_query_string() {
        let filters = LoadCommandFilters {
            query: "SBR 1001".to_string(),
            status: "covered".to_string(),
            date_range: "today".to_string(),
            customer: "Acme".to_string(),
            carrier: "Blue Line".to_string(),
            ..Default::default()
        };

        assert_eq!(
            loads_export_url(&filters),
            "/api/loadboard/loads/export?q=SBR%201001&status=covered&date_range=today&customer=Acme&carrier=Blue%20Line"
        );
    }

    #[test]
    fn loads_data_url_keeps_search_filters_in_query_string() {
        let filters = LoadCommandFilters {
            query: "REF 42".to_string(),
            status: "covered".to_string(),
            date_range: "this_week".to_string(),
            customer: "Acme".to_string(),
            carrier: "Blue Line".to_string(),
            ..Default::default()
        };

        assert_eq!(
            loads_data_url(&filters),
            "/api/loadboard/loads?q=REF%2042&status=covered&date_range=this_week&customer=Acme&carrier=Blue%20Line"
        );
        assert_eq!(
            loads_search_url(&filters),
            "/loads?q=REF%2042&status=covered&date_range=this_week&customer=Acme&carrier=Blue%20Line"
        );
    }

    #[test]
    fn load_search_policy_blocks_broad_empty_queries() {
        assert!(!should_request_loads(&LoadCommandFilters::default()));

        let mut short_query = LoadCommandFilters::default();
        short_query.query = "A".to_string();
        assert!(!should_request_loads(&short_query));

        short_query.status = "covered".to_string();
        assert!(should_request_loads(&short_query));

        let mut reference_query = LoadCommandFilters::default();
        reference_query.query = "REF42".to_string();
        assert!(should_request_loads(&reference_query));
    }

    #[test]
    fn load_filters_round_trip_url_query_state() {
        let filters = load_filters_from_query_string(
            "q=SBR%201001&status=covered&date_range=today&customer=Acme&carrier=Blue%20Line",
        );

        assert_eq!(filters.query, "SBR 1001");
        assert_eq!(filters.status, "covered");
        assert_eq!(filters.date_range, "today");
        assert_eq!(filters.customer, "Acme");
        assert_eq!(filters.carrier, "Blue Line");
    }

    #[test]
    fn builtin_load_saved_filters_cover_required_views() {
        let labels: Vec<String> = builtin_load_saved_filters()
            .into_iter()
            .map(|view| view.label)
            .collect();

        assert_eq!(
            labels,
            vec![
                "Active",
                "Uncovered",
                "Covered",
                "In Transit",
                "Delivered",
                "Exceptions",
                "Needs Docs",
                "Needs Billing",
                "STLoads Posted",
            ]
        );
    }

    #[test]
    fn load_saved_filter_apply_uses_existing_load_url_contract() {
        let view = builtin_load_saved_filters()
            .into_iter()
            .find(|view| view.id == "needs-docs")
            .expect("needs-docs view");

        assert_eq!(loads_search_url(&view.filters), "/loads?q=missing%20docs");
    }

    #[test]
    fn load_custom_saved_views_serialize_and_restore_current_filters() {
        let filters = LoadCommandFilters {
            query: "REF 42".to_string(),
            status: "covered".to_string(),
            date_range: "today".to_string(),
            customer: "Acme".to_string(),
            carrier: "Blue Line".to_string(),
            ..Default::default()
        };
        let custom = custom_load_saved_view("Ops Watch", &filters);
        let encoded = encode_custom_load_saved_views(&[custom.clone()]);
        let restored = decode_custom_load_saved_views(&encoded);

        assert_eq!(restored, vec![custom]);
    }

    #[test]
    fn load_saved_view_storage_keys_are_user_scoped() {
        assert_eq!(
            load_saved_views_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms-loads-saved-views-operator@sabertechlogistics.com"
        );
        assert_eq!(
            load_selected_view_storage_key(None),
            "sabertms-loads-selected-view-workspace"
        );
    }

    #[test]
    fn advanced_load_filters_round_trip_url_and_data_routes() {
        let filters = LoadCommandFilters {
            query: "SBR".to_string(),
            status: "covered".to_string(),
            date_range: "custom".to_string(),
            customer: "Acme".to_string(),
            carrier: "Blue Line".to_string(),
            sort: String::new(),
            owner: "ops@saber.test".to_string(),
            origin: "Dallas".to_string(),
            destination: "Atlanta".to_string(),
            pickup_from: "2026-05-24".to_string(),
            pickup_to: "2026-05-25".to_string(),
            delivery_from: "2026-05-26".to_string(),
            delivery_to: "2026-05-27".to_string(),
            document_state: "missing".to_string(),
            tracking_state: "stale".to_string(),
            accounting_state: "hold".to_string(),
            stloads_state: "posted".to_string(),
        };

        assert_eq!(
            loads_search_url(&filters),
            "/loads?q=SBR&status=covered&date_range=custom&customer=Acme&carrier=Blue%20Line&owner=ops%40saber.test&origin=Dallas&destination=Atlanta&pickup_from=2026-05-24&pickup_to=2026-05-25&delivery_from=2026-05-26&delivery_to=2026-05-27&document_state=missing&tracking_state=stale&accounting_state=hold&stloads_state=posted"
        );
        assert_eq!(
            load_filters_from_query_string(&loads_search_url(&filters).replace("/loads?", "")),
            filters
        );
    }

    #[test]
    fn advanced_load_filter_chips_are_removable_and_terse() {
        let mut filters = LoadCommandFilters {
            owner: "ops@saber.test".to_string(),
            origin: "Dallas".to_string(),
            accounting_state: "hold".to_string(),
            ..Default::default()
        };
        let chips = active_load_filter_chips(&filters, &["search.accounting".to_string()]);

        assert_eq!(
            chips.iter().map(|chip| chip.label).collect::<Vec<_>>(),
            vec!["Owner", "Origin", "Acct"]
        );

        clear_load_filter(&mut filters, "origin");
        assert_eq!(filters.origin, "");
        assert_eq!(filters.owner, "ops@saber.test");
    }

    #[test]
    fn advanced_load_filters_hide_accounting_without_permission() {
        let filters = LoadCommandFilters {
            accounting_state: "hold".to_string(),
            tracking_state: "stale".to_string(),
            ..Default::default()
        };

        assert_eq!(
            active_load_filter_chips(&filters, &["search.loads".to_string()])
                .into_iter()
                .map(|chip| chip.id)
                .collect::<Vec<_>>(),
            vec!["tracking_state"]
        );
    }

    #[test]
    fn load_sort_round_trips_url_data_export_and_saved_view_state() {
        let filters = LoadCommandFilters {
            query: "SBR".to_string(),
            sort: "pickup_asc".to_string(),
            ..Default::default()
        };

        assert_eq!(loads_search_url(&filters), "/loads?q=SBR&sort=pickup_asc");
        assert_eq!(
            loads_data_url(&filters),
            "/api/loadboard/loads?q=SBR&sort=pickup_asc"
        );
        assert_eq!(
            loads_export_url(&filters),
            "/api/loadboard/loads/export?q=SBR&sort=pickup_asc"
        );
        assert_eq!(
            load_filters_from_query_string("q=SBR&sort=pickup_asc"),
            filters
        );

        let custom = custom_load_saved_view("Pickup", &filters);
        let restored = decode_custom_load_saved_views(&encode_custom_load_saved_views(&[custom]));

        assert_eq!(restored[0].filters.sort, "pickup_asc");
    }

    #[test]
    fn load_sort_options_cover_production_columns_and_storage_key_is_user_scoped() {
        let sort_ids = LOADS_SORT_OPTIONS
            .iter()
            .map(|(value, _)| *value)
            .collect::<Vec<_>>();

        for required in [
            "load_asc",
            "load_desc",
            "status_asc",
            "status_desc",
            "customer_asc",
            "customer_desc",
            "pickup_asc",
            "pickup_desc",
            "delivery_asc",
            "delivery_desc",
            "carrier_asc",
            "carrier_desc",
            "rate_asc",
            "rate_desc",
            "margin_asc",
            "margin_desc",
            "updated_asc",
            "updated_desc",
            "owner_asc",
            "owner_desc",
            "stloads_asc",
            "stloads_desc",
        ] {
            assert!(sort_ids.contains(&required), "missing sort {required}");
        }

        assert_eq!(
            load_sort_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms-loads-sort-operator@sabertechlogistics.com"
        );
        assert_eq!(normalize_load_sort(Some("bad")), "updated_desc");
    }

    fn test_load_record() -> LoadRecord {
        LoadRecord {
            id: "load-1".to_string(),
            load_number: "SBR-1001".to_string(),
            status: "Covered".to_string(),
            customer_id: Some("customer-1".to_string()),
            customer: Some("Saber Customer".to_string()),
            origin_location_id: Some("origin-1".to_string()),
            origin: Some("Dallas, TX".to_string()),
            destination_location_id: Some("destination-1".to_string()),
            destination: Some("Atlanta, GA".to_string()),
            pickup_at: Some("2026-05-24T08:00:00Z".to_string()),
            delivery_at: Some("2026-05-25T12:00:00Z".to_string()),
            carrier: Some("Blue Line Transport".to_string()),
            driver_contact: Some("driver".to_string()),
            rate: Some("$1,800".to_string()),
            margin: Some("$350".to_string()),
            documents: Some("Ready".to_string()),
            tracking: Some("Current".to_string()),
            stloads_state: Some("Internal".to_string()),
            owner: Some("ops@saber.test".to_string()),
            updated_at: "2026-05-24T09:00:00Z".to_string(),
        }
    }
}
