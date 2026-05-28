use gloo_net::http::Request;
use gloo_timers::callback::Timeout;
use leptos::*;
use leptos_router::{use_navigate, use_query_map};
use serde::{Deserialize, Serialize};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

const TRACKING_LOADS_ROUTE: &str =
    "/api/loadboard/loads?archive_scope=all&sort=updated_desc&limit=50";
const TRACKING_SESSION_ROUTE: &str = "/api/auth/session";
const TRACKING_COLUMNS: usize = 20;
const TRACKING_DEFAULT_VIEW: &str = "active";
const TRACKING_CUSTOM_VIEW_LIMIT: usize = 12;
const TRACKING_SEARCH_DEBOUNCE_MS: u32 = 350;

const TRACKING_BUILT_IN_VIEWS: &[TrackingSavedView] = &[
    TrackingSavedView {
        id: "active",
        label: "Active Tracking",
        query: "archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "needs_update",
        label: "Needs Update",
        query: "tracking_state=missing&archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "late_pickup",
        label: "Late Pickup Risk",
        query: "tracking_state=late_pickup&archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "late_delivery",
        label: "Late Delivery Risk",
        query: "tracking_state=late_delivery&archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "no_gps",
        label: "No GPS",
        query: "tracking_state=no_gps&archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "check_call_due",
        label: "Check Call Due",
        query: "tracking_state=check_call&archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "in_transit",
        label: "In Transit",
        query: "status=in_transit&archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "delivered_today",
        label: "Delivered Today",
        query: "status=delivered&date_range=today&archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "customer_escalations",
        label: "Customer Escalations",
        query: "tracking_state=customer&archive_scope=all&sort=updated_desc&limit=50",
    },
    TrackingSavedView {
        id: "stloads_visibility",
        label: "STLoads Visibility Issues",
        query: "stloads_state=failed&archive_scope=all&sort=updated_desc&limit=50",
    },
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct TrackingSavedView {
    id: &'static str,
    label: &'static str,
    query: &'static str,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct TrackingCustomView {
    id: String,
    label: String,
    base_view_id: String,
}

#[derive(Clone, Debug, Deserialize)]
struct TrackingSessionResponse {
    user: Option<TrackingSessionUser>,
}

#[derive(Clone, Debug, Deserialize)]
struct TrackingSessionUser {
    email: String,
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingLoadListResponse {
    loads: Vec<TrackingLoadRecord>,
    next_cursor: Option<usize>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingLoadRecord {
    id: String,
    load_number: String,
    status: String,
    customer: Option<String>,
    origin: Option<String>,
    destination: Option<String>,
    pickup_at: Option<String>,
    delivery_at: Option<String>,
    carrier: Option<String>,
    driver_contact: Option<String>,
    tracking: Option<String>,
    exception_state: Option<String>,
    owner: Option<String>,
    updated_at: String,
    #[serde(default)]
    stloads_state: Option<String>,
    #[serde(default)]
    current_location: Option<String>,
    #[serde(default)]
    current_location_city: Option<String>,
    #[serde(default)]
    current_location_state: Option<String>,
    #[serde(default)]
    current_location_latitude: Option<String>,
    #[serde(default)]
    current_location_longitude: Option<String>,
    #[serde(default)]
    current_location_source: Option<String>,
    #[serde(default)]
    current_location_at: Option<String>,
    #[serde(default)]
    current_location_freshness: Option<String>,
    #[serde(default)]
    current_location_confidence: Option<String>,
    #[serde(default)]
    location_service_state: Option<String>,
    #[serde(default)]
    eta: Option<String>,
    #[serde(default)]
    eta_confidence: Option<String>,
    #[serde(default)]
    next_check_call_due: Option<String>,
    #[serde(default)]
    gps_status: Option<String>,
    #[serde(default)]
    temperature_status: Option<String>,
    #[serde(default)]
    last_updated_by: Option<String>,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    equipment_requirements: Option<String>,
    #[serde(default)]
    route_timeline: Vec<TrackingTimelineEvent>,
    #[serde(default)]
    appointment_state: Option<String>,
    #[serde(default)]
    appointment_timezone: Option<String>,
    #[serde(default)]
    pickup_window_start: Option<String>,
    #[serde(default)]
    pickup_window_end: Option<String>,
    #[serde(default)]
    delivery_window_start: Option<String>,
    #[serde(default)]
    delivery_window_end: Option<String>,
    #[serde(default)]
    pickup_arrival_status: Option<String>,
    #[serde(default)]
    pickup_departure_status: Option<String>,
    #[serde(default)]
    delivery_arrival_status: Option<String>,
    #[serde(default)]
    delivery_departure_status: Option<String>,
    #[serde(default)]
    appointment_risk: Option<String>,
    #[serde(default)]
    missed_appointment_reason: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingTimelineEvent {
    label: String,
    timestamp: String,
    #[serde(default)]
    actor: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    stop_sequence: Option<u32>,
    #[serde(default)]
    location: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct TrackingTableState {
    loads: Vec<TrackingLoadRecord>,
    next_cursor: Option<usize>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct TrackingCommandFilters {
    query: String,
    status: String,
    date_range: String,
    customer: String,
    carrier: String,
    driver: String,
    owner: String,
    mode: String,
    pickup_window: String,
    delivery_window: String,
    last_update_age: String,
    eta_risk: String,
    gps_status: String,
    exception: String,
    temperature_state: String,
    stloads_state: String,
    sort: String,
    limit: String,
    cursor: String,
    selected_id: String,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct TrackingCommandPermissions {
    can_filter: bool,
    can_export: bool,
    can_create: bool,
    can_view_contact: bool,
    can_view_precise_location: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TrackingFilterChip {
    key: &'static str,
    label: &'static str,
    value: String,
}

#[component]
pub fn TrackingPage() -> impl IntoView {
    let query_map = use_query_map();
    let navigate = use_navigate();
    let refresh_key = create_rw_signal(0_u64);
    let selected_view_key = create_rw_signal(tracking_selected_view_storage_key(None));
    let custom_views_key = create_rw_signal(tracking_custom_views_storage_key(None));
    let initial_query = query_map.get_untracked().to_query_string();
    let selected_view = create_rw_signal(
        tracking_view_from_query_string(&initial_query).unwrap_or_else(|| {
            tracking_normalized_view_id(
                read_tracking_selected_view(&selected_view_key.get_untracked()).as_deref(),
            )
        }),
    );
    let custom_views = create_rw_signal(read_tracking_custom_views(
        &custom_views_key.get_untracked(),
    ));
    let permissions = create_rw_signal(Vec::<String>::new());
    let command_filters = create_rw_signal(tracking_filters_from_query_string(&initial_query));
    let custom_view_name = create_rw_signal(String::new());
    let navigation_token = create_rw_signal(0_u64);
    let tracking_state = create_resource(
        move || {
            (
                refresh_key.get(),
                selected_view.get(),
                custom_views.get(),
                command_filters.get(),
            )
        },
        |(_, view_id, custom_views, filters)| async move {
            load_tracking_table(&view_id, &custom_views, &filters).await
        },
    );

    create_effect(move |_| {
        let query = query_map.get().to_query_string();
        let next_filters = tracking_filters_from_query_string(&query);
        if command_filters.get_untracked() != next_filters {
            command_filters.set(next_filters);
        }
        if let Some(next_view) = tracking_view_from_query_string(&query) {
            if selected_view.get_untracked() != next_view {
                selected_view.set(next_view);
            }
        }
    });

    {
        let navigate = navigate.clone();
        create_effect(move |_| {
            let Some(Ok(state)) = tracking_state.get() else {
                return;
            };
            let filters = command_filters.get();
            if filters.selected_id.is_empty()
                || tracking_selected_load(&state.loads, &filters.selected_id).is_some()
            {
                return;
            }

            let mut next = filters;
            next.selected_id.clear();
            command_filters.set(next.clone());
            navigate(
                &tracking_page_url(&selected_view.get_untracked(), &next),
                Default::default(),
            );
        });
    }

    let schedule_tracking_navigation = {
        let navigate = navigate.clone();
        move |view_id: String, filters: TrackingCommandFilters| {
            let token = navigation_token.get_untracked().saturating_add(1);
            navigation_token.set(token);
            let url = tracking_page_url(&view_id, &filters);
            let navigate = navigate.clone();
            Timeout::new(TRACKING_SEARCH_DEBOUNCE_MS, move || {
                if navigation_token.get_untracked() == token {
                    navigate(&url, Default::default());
                }
            })
            .forget();
        }
    };

    spawn_local(async move {
        let Ok(response) = Request::get(TRACKING_SESSION_ROUTE).send().await else {
            return;
        };
        let Ok(session) = response.json::<TrackingSessionResponse>().await else {
            return;
        };
        let user_email = session.user.as_ref().map(|user| user.email.as_str());
        let user_selected_key = tracking_selected_view_storage_key(user_email);
        let user_custom_key = tracking_custom_views_storage_key(user_email);
        let stored_selected = read_tracking_selected_view(&user_selected_key);
        let stored_custom = read_tracking_custom_views(&user_custom_key);

        let _ = selected_view_key.try_set(user_selected_key);
        let _ = custom_views_key.try_set(user_custom_key);
        if let Some(user) = session.user {
            permissions.set(user.permissions);
        }
        if tracking_view_from_query_string(&query_map.get_untracked().to_query_string()).is_none() {
            let _ = selected_view.try_set(tracking_normalized_view_id(stored_selected.as_deref()));
        }
        let _ = custom_views.try_set(stored_custom);
    });

    view! {
        <section class="feature-page tracking-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"Tracking"</h1>
                </div>
                <div class="tracking-header-actions">
                    <button
                        type="button"
                        class="secondary-action"
                        on:click=move |_| refresh_key.update(|key| *key = key.saturating_add(1))
                    >
                        "Refresh"
                    </button>
                </div>
            </header>

            <section class="tracking-layout">
                <section class="tracking-work-area" aria-label="Tracking work area">
                    <div class="tracking-panel-header">
                        <div>
                            <p class="eyebrow">"Load Tracking"</p>
                            <h2>"Tracking Console"</h2>
                        </div>
                        <div class="tracking-panel-status">
                            {move || match tracking_state.get() {
                                Some(Ok(state)) if state.next_cursor.is_some() => "More available".to_string(),
                                Some(Ok(_)) => "Current page".to_string(),
                                Some(Err(_)) => "Unavailable".to_string(),
                                None => "Loading".to_string(),
                            }}
                        </div>
                    </div>

                    <div class="tracking-command-bar" aria-label="Tracking command bar">
                        <input
                            type="search"
                            aria-label="Tracking search"
                            placeholder="Load, carrier, customer, location"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().query
                            on:input={
                                let schedule_tracking_navigation = schedule_tracking_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.query = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    schedule_tracking_navigation(selected_view.get_untracked(), next);
                                }
                            }
                        />
                        <select
                            aria-label="Tracking status"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().status
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.status = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"Status"</option>
                            <option value="entered">"Entered"</option>
                            <option value="covered">"Covered"</option>
                            <option value="dispatched">"Dispatched"</option>
                            <option value="in_transit">"In Transit"</option>
                            <option value="delivered">"Delivered"</option>
                            <option value="closed">"Closed"</option>
                        </select>
                        <select
                            aria-label="Tracking date range"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().date_range
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.date_range = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"Date"</option>
                            <option value="today">"Today"</option>
                            <option value="tomorrow">"Tomorrow"</option>
                            <option value="this_week">"This Week"</option>
                            <option value="next_week">"Next Week"</option>
                        </select>
                        <input
                            type="search"
                            aria-label="Customer"
                            placeholder="Customer"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().customer
                            on:input={
                                let schedule_tracking_navigation = schedule_tracking_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.customer = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    schedule_tracking_navigation(selected_view.get_untracked(), next);
                                }
                            }
                        />
                        <input
                            type="search"
                            aria-label="Carrier"
                            placeholder="Carrier"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().carrier
                            on:input={
                                let schedule_tracking_navigation = schedule_tracking_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.carrier = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    schedule_tracking_navigation(selected_view.get_untracked(), next);
                                }
                            }
                        />
                        <input
                            type="search"
                            aria-label="Driver"
                            placeholder="Driver"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().driver
                            on:input={
                                let schedule_tracking_navigation = schedule_tracking_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.driver = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    schedule_tracking_navigation(selected_view.get_untracked(), next);
                                }
                            }
                        />
                        <input
                            type="search"
                            aria-label="Owner"
                            placeholder="Owner"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().owner
                            on:input={
                                let schedule_tracking_navigation = schedule_tracking_navigation.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.owner = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    schedule_tracking_navigation(selected_view.get_untracked(), next);
                                }
                            }
                        />
                        <select
                            aria-label="Mode"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().mode
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.mode = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"Mode"</option>
                            <option value="truckload">"Truckload"</option>
                            <option value="ltl">"LTL"</option>
                            <option value="intermodal">"Intermodal"</option>
                            <option value="drayage">"Drayage"</option>
                        </select>
                        <select
                            aria-label="Pickup window"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().pickup_window
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.pickup_window = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"Pickup"</option>
                            <option value="today">"Today"</option>
                            <option value="tomorrow">"Tomorrow"</option>
                            <option value="this_week">"This Week"</option>
                            <option value="past_due">"Past Due"</option>
                        </select>
                        <select
                            aria-label="Delivery window"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().delivery_window
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.delivery_window = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"Delivery"</option>
                            <option value="today">"Today"</option>
                            <option value="tomorrow">"Tomorrow"</option>
                            <option value="this_week">"This Week"</option>
                            <option value="past_due">"Past Due"</option>
                        </select>
                        <select
                            aria-label="Last update age"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().last_update_age
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.last_update_age = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"Updated"</option>
                            <option value="stale_2h">"Stale 2h"</option>
                            <option value="stale_4h">"Stale 4h"</option>
                            <option value="stale_8h">"Stale 8h"</option>
                        </select>
                        <select
                            aria-label="ETA risk"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().eta_risk
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.eta_risk = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"ETA"</option>
                            <option value="late_pickup">"Late Pickup"</option>
                            <option value="late_delivery">"Late Delivery"</option>
                            <option value="low_confidence">"Low Confidence"</option>
                        </select>
                        <select
                            aria-label="GPS status"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().gps_status
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.gps_status = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"GPS"</option>
                            <option value="active">"Active"</option>
                            <option value="missing">"Missing"</option>
                            <option value="stale">"Stale"</option>
                            <option value="failed">"Failed"</option>
                        </select>
                        <select
                            aria-label="Exception"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().exception
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.exception = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"Exception"</option>
                            <option value="open">"Open"</option>
                            <option value="escalated">"Escalated"</option>
                            <option value="late_risk">"Late Risk"</option>
                            <option value="stale">"Stale"</option>
                        </select>
                        <select
                            aria-label="Temperature state"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().temperature_state
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.temperature_state = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"Temp"</option>
                            <option value="ok">"OK"</option>
                            <option value="watch">"Watch"</option>
                            <option value="exception">"Exception"</option>
                        </select>
                        <select
                            aria-label="STLoads visibility"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || command_filters.get().stloads_state
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.stloads_state = event_target_value(&event);
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="">"STLoads"</option>
                            <option value="posted">"Posted"</option>
                            <option value="queued">"Queued"</option>
                            <option value="failed">"Failed"</option>
                            <option value="withdrawn">"Withdrawn"</option>
                        </select>
                        <select
                            aria-label="Sort tracking"
                            disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                            prop:value=move || tracking_sort_token(command_filters.get().sort.as_str())
                            on:change={
                                let navigate = navigate.clone();
                                move |event| {
                                    let mut next = command_filters.get_untracked();
                                    next.sort = tracking_sort_token(&event_target_value(&event));
                                    command_filters.set(next.clone());
                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                }
                            }
                        >
                            <option value="updated_desc">"Updated newest"</option>
                            <option value="updated_asc">"Updated oldest"</option>
                            <option value="load_asc">"Load A-Z"</option>
                            <option value="load_desc">"Load Z-A"</option>
                            <option value="status_asc">"Status A-Z"</option>
                            <option value="status_desc">"Status Z-A"</option>
                            <option value="pickup_asc">"Pickup earliest"</option>
                            <option value="pickup_desc">"Pickup latest"</option>
                            <option value="delivery_asc">"Delivery earliest"</option>
                            <option value="delivery_desc">"Delivery latest"</option>
                            <option value="eta_asc">"ETA earliest"</option>
                            <option value="eta_desc">"ETA latest"</option>
                            <option value="eta_confidence_asc">"ETA confidence low"</option>
                            <option value="eta_confidence_desc">"ETA confidence high"</option>
                            <option value="next_check_call_asc">"Next call soonest"</option>
                            <option value="next_check_call_desc">"Next call latest"</option>
                            <option value="gps_status_asc">"GPS A-Z"</option>
                            <option value="gps_status_desc">"GPS Z-A"</option>
                            <option value="exception_asc">"Exception A-Z"</option>
                            <option value="exception_desc">"Exception Z-A"</option>
                            <option value="customer_asc">"Customer A-Z"</option>
                            <option value="customer_desc">"Customer Z-A"</option>
                            <option value="carrier_asc">"Carrier A-Z"</option>
                            <option value="carrier_desc">"Carrier Z-A"</option>
                            <option value="owner_asc">"Owner A-Z"</option>
                            <option value="owner_desc">"Owner Z-A"</option>
                        </select>
                        <button
                            type="button"
                            class="secondary-action"
                            on:click=move |_| refresh_key.update(|key| *key = key.saturating_add(1))
                        >
                            "Refresh"
                        </button>
                        <a
                            class="tracking-command-link"
                            class:disabled-action=move || !tracking_command_permissions(&permissions.get()).can_export
                            aria-disabled=move || (!tracking_command_permissions(&permissions.get()).can_export).to_string()
                            href=move || {
                                if tracking_command_permissions(&permissions.get()).can_export {
                                    tracking_export_route(&selected_view.get(), &custom_views.get(), &command_filters.get())
                                } else {
                                    "#".to_string()
                                }
                            }
                        >
                            "Export"
                        </a>
                        <a
                            class="tracking-command-link tracking-command-primary"
                            class:disabled-action=move || !tracking_command_permissions(&permissions.get()).can_create
                            aria-disabled=move || (!tracking_command_permissions(&permissions.get()).can_create).to_string()
                            href=move || {
                                if tracking_command_permissions(&permissions.get()).can_create {
                                    "/tasks?type=tracking_check".to_string()
                                } else {
                                    "#".to_string()
                                }
                            }
                        >
                            "Create Task"
                        </a>
                    </div>

                    <div class="tracking-filter-chip-row" aria-label="Active tracking filters">
                        {{
                        let chip_navigate = navigate.clone();
                        move || {
                            let chips = tracking_active_filter_chips(&command_filters.get());
                            if chips.is_empty() {
                                view! { <span class="tracking-filter-empty">"No filters"</span> }.into_view()
                            } else {
                                let navigate = chip_navigate.clone();
                                chips.into_iter().map(move |chip| {
                                    let chip_key = chip.key;
                                    let chip_label = chip.label;
                                    let chip_value = chip.value;
                                    let navigate = navigate.clone();
                                    view! {
                                        <button
                                            type="button"
                                            class="tracking-filter-chip"
                                            title="Clear filter"
                                            on:click=move |_| {
                                                let mut next = command_filters.get_untracked();
                                                tracking_clear_filter(&mut next, chip_key);
                                                command_filters.set(next.clone());
                                                navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                            }
                                        >
                                            <span>{chip_label}</span>
                                            <strong>{chip_value}</strong>
                                        </button>
                                    }
                                }).collect_view().into_view()
                            }
                        }
                        }}
                    </div>

                    <div class="tracking-saved-views" aria-label="Tracking saved views">
                        {TRACKING_BUILT_IN_VIEWS.iter().map(|saved_view| {
                            let view_id = saved_view.id.to_string();
                            let active_view_id = view_id.clone();
                            let click_view_id = view_id.clone();
                            let view_label = saved_view.label;
                            let navigate = navigate.clone();
                            view! {
                                <button
                                    type="button"
                                    class:active=move || selected_view.get() == active_view_id
                                    on:click=move |_| {
                                        selected_view.set(click_view_id.clone());
                                        write_tracking_selected_view(&selected_view_key.get_untracked(), &click_view_id);
                                        navigate(&tracking_page_url(&click_view_id, &command_filters.get_untracked()), Default::default());
                                    }
                                >
                                    {view_label}
                                </button>
                            }
                        }).collect_view()}
                        {{
                        let custom_view_navigate = navigate.clone();
                        move || custom_views.get().into_iter().map(|saved_view| {
                            let view_id = saved_view.id.clone();
                            let active_view_id = view_id.clone();
                            let click_view_id = view_id.clone();
                            let label = saved_view.label.clone();
                            let navigate = custom_view_navigate.clone();
                            view! {
                                <button
                                    type="button"
                                    class:active=move || selected_view.get() == active_view_id
                                    on:click=move |_| {
                                        selected_view.set(click_view_id.clone());
                                        write_tracking_selected_view(&selected_view_key.get_untracked(), &click_view_id);
                                        navigate(&tracking_page_url(&click_view_id, &command_filters.get_untracked()), Default::default());
                                    }
                                >
                                    {label.clone()}
                                </button>
                            }
                        }).collect_view()
                        }}
                        <label class="tracking-save-view">
                            <span>"Save view"</span>
                            <input
                                aria-label="Custom tracking view name"
                                prop:value=move || custom_view_name.get()
                                on:input=move |event| custom_view_name.set(event_target_value(&event))
                            />
                        </label>
                        <button
                            type="button"
                            class="tracking-save-view-button"
                            on:click=move |_| {
                                let label = custom_view_name.get_untracked();
                                let Some(next) = tracking_custom_view_from_label(&label, &selected_view.get_untracked()) else {
                                    return;
                                };
                                custom_views.update(|views| upsert_tracking_custom_view(views, next));
                                write_tracking_custom_views(&custom_views_key.get_untracked(), &custom_views.get_untracked());
                                custom_view_name.set(String::new());
                            }
                        >
                            "Save"
                        </button>
                    </div>

                    <div class="tracking-table-scroll">
                        <table class="tracking-table">
                            <thead>
                                <tr>
                                    <th>"Load"</th>
                                    <th>"Status"</th>
                                    <th>"Customer"</th>
                                    <th>"Carrier"</th>
                                    <th>"Driver"</th>
                                    <th>"Origin"</th>
                                    <th>"Destination"</th>
                                    <th>"Pickup"</th>
                                    <th>"Delivery"</th>
                                    <th>"Location"</th>
                                    <th>"Last Update"</th>
                                    <th>"ETA"</th>
                                    <th>"Confidence"</th>
                                    <th>"Next Call"</th>
                                    <th>"GPS"</th>
                                    <th>"Exception"</th>
                                    <th>"Temp"</th>
                                    <th>"Tracking"</th>
                                    <th>"Owner"</th>
                                    <th>"Updated By"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {{
                                let table_navigate = navigate.clone();
                                move || match tracking_state.get() {
                                    None => view! {
                                        <tr>
                                            <td colspan=TRACKING_COLUMNS.to_string() class="tracking-state-row">"Loading"</td>
                                        </tr>
                                    }.into_view(),
                                    Some(Err(message)) => view! {
                                        <tr>
                                            <td colspan=TRACKING_COLUMNS.to_string() class="tracking-state-row tracking-error-row">{message}</td>
                                        </tr>
                                    }.into_view(),
                                    Some(Ok(state)) if state.loads.is_empty() => view! {
                                        <tr>
                                            <td colspan=TRACKING_COLUMNS.to_string() class="tracking-state-row">"No records"</td>
                                        </tr>
                                    }.into_view(),
                                    Some(Ok(state)) => {
                                        let loads = state.loads;
                                        let selected_id = command_filters.get().selected_id;
                                        let table_navigate_for_rows = table_navigate.clone();
                                        loads.clone().into_iter().map(move |load| {
                                            let is_selected = load.id == selected_id;
                                            let row_loads = loads.clone();
                                            let row_id = load.id.clone();
                                            let select_id = row_id.clone();
                                            let key_id = row_id.clone();
                                            let clear_id = row_id.clone();
                                            let navigate = table_navigate_for_rows.clone();
                                            let key_navigate = navigate.clone();
                                            let clear_navigate = navigate.clone();
                                            tracking_row(
                                                load,
                                                is_selected,
                                                move || {
                                                    let mut next = command_filters.get_untracked();
                                                    next.selected_id = select_id.clone();
                                                    command_filters.set(next.clone());
                                                    navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                                },
                                                move || {
                                                    let mut next = command_filters.get_untracked();
                                                    if next.selected_id == clear_id {
                                                        next.selected_id.clear();
                                                        command_filters.set(next.clone());
                                                        clear_navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                                    }
                                                },
                                                move |direction| {
                                                    let Some(next_id) = tracking_adjacent_selection_id(&row_loads, &key_id, direction) else {
                                                        return;
                                                    };
                                                    let mut next = command_filters.get_untracked();
                                                    next.selected_id = next_id;
                                                    command_filters.set(next.clone());
                                                    key_navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                                },
                                            )
                                        }).collect_view().into_view()
                                    },
                                }
                                }}
                            </tbody>
                        </table>
                    </div>
                    <div class="tracking-pager" aria-label="Tracking pagination">
                        <div>
                            {move || tracking_page_summary(&command_filters.get(), tracking_state.get().and_then(Result::ok))}
                        </div>
                        <div class="tracking-pager-controls">
                            <select
                                aria-label="Rows per page"
                                disabled=move || !tracking_command_permissions(&permissions.get()).can_filter
                                prop:value=move || tracking_limit_token(&command_filters.get().limit)
                                on:change={
                                    let navigate = navigate.clone();
                                    move |event| {
                                        let mut next = command_filters.get_untracked();
                                        next.limit = tracking_limit_token(&event_target_value(&event));
                                        next.cursor.clear();
                                        command_filters.set(next.clone());
                                        navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                    }
                                }
                            >
                                <option value="25">"25"</option>
                                <option value="50">"50"</option>
                                <option value="75">"75"</option>
                                <option value="100">"100"</option>
                            </select>
                            <button
                                type="button"
                                class="secondary-action"
                                disabled=move || !tracking_has_previous_page(&command_filters.get())
                                on:click={
                                    let navigate = navigate.clone();
                                    move |_| {
                                        let mut next = command_filters.get_untracked();
                                        next.cursor = tracking_previous_cursor(&next);
                                        command_filters.set(next.clone());
                                        navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                    }
                                }
                            >
                                "Previous"
                            </button>
                            <button
                                type="button"
                                class="secondary-action"
                                disabled=move || tracking_state.get().and_then(Result::ok).and_then(|state| state.next_cursor).is_none()
                                on:click={
                                    let navigate = navigate.clone();
                                    move |_| {
                                        let Some(state) = tracking_state.get().and_then(Result::ok) else {
                                            return;
                                        };
                                        let Some(next_cursor) = state.next_cursor else {
                                            return;
                                        };
                                        let mut next = command_filters.get_untracked();
                                        next.cursor = next_cursor.to_string();
                                        command_filters.set(next.clone());
                                        navigate(&tracking_page_url(&selected_view.get_untracked(), &next), Default::default());
                                    }
                                }
                            >
                                "Next"
                            </button>
                        </div>
                    </div>
                </section>

                <aside class="tracking-inspector" aria-label="Tracking inspector">
                    {move || {
                        let selected = tracking_state
                            .get()
                            .and_then(Result::ok)
                            .and_then(|state| tracking_selected_load(&state.loads, &command_filters.get().selected_id));
                        match selected {
                            Some(load) => tracking_inspector(load, tracking_command_permissions(&permissions.get())).into_view(),
                            None => view! {
                                <div class="inspector-header">
                                    <p class="eyebrow">"Inspector"</p>
                                    <h2>"No selection"</h2>
                                </div>
                                <p class="tracking-inspector-empty">"Select a tracking record."</p>
                            }.into_view(),
                        }
                    }}
                </aside>
            </section>
        </section>
    }
}

fn tracking_row(
    load: TrackingLoadRecord,
    is_selected: bool,
    on_select: impl Fn() + 'static,
    on_clear: impl Fn() + 'static,
    on_move: impl Fn(i32) + 'static,
) -> impl IntoView {
    let detail_href = format!("/loads/{}", urlencoding::encode(&load.id));
    let row_class = tracking_row_class(&load);
    let on_select = Rc::new(on_select);
    let on_clear = Rc::new(on_clear);
    let on_move = Rc::new(on_move);
    view! {
        <tr
            class=row_class
            class:tracking-row-selected=is_selected
            tabindex="0"
            aria-selected=is_selected.to_string()
            on:click={
                let on_select = on_select.clone();
                move |_| on_select()
            }
            on:keydown={
                let on_select = on_select.clone();
                let on_clear = on_clear.clone();
                let on_move = on_move.clone();
                move |event| {
                let key = event.key();
                if !tracking_keyboard_shortcut_allowed(&key, event_target_is_editable(&event)) {
                    return;
                }
                match key.as_str() {
                    "ArrowDown" => {
                        event.prevent_default();
                        on_move(1);
                    }
                    "ArrowUp" => {
                        event.prevent_default();
                        on_move(-1);
                    }
                    "Enter" => {
                        event.prevent_default();
                        on_select();
                    }
                    "Escape" => {
                        event.prevent_default();
                        on_clear();
                    }
                    _ => {}
                }
            }
            }
        >
            <td class="tracking-load-cell" data-label="Load">
                <a href=detail_href>{load.load_number}</a>
            </td>
            <td data-label="Status">{operator_text(Some(&load.status))}</td>
            <td data-label="Customer">{operator_text(load.customer.as_deref())}</td>
            <td data-label="Carrier">{operator_text(load.carrier.as_deref())}</td>
            <td data-label="Driver">{operator_text(load.driver_contact.as_deref())}</td>
            <td data-label="Origin">{operator_text(load.origin.as_deref())}</td>
            <td data-label="Destination">{operator_text(load.destination.as_deref())}</td>
            <td data-label="Pickup">{format_optional_timestamp(load.pickup_at.as_deref())}</td>
            <td data-label="Delivery">{format_optional_timestamp(load.delivery_at.as_deref())}</td>
            <td data-label="Location">{operator_text(load.current_location.as_deref())}</td>
            <td data-label="Last Update">{format_short_timestamp(&load.updated_at)}</td>
            <td data-label="ETA">{format_optional_timestamp(load.eta.as_deref())}</td>
            <td data-label="Confidence">{operator_text(load.eta_confidence.as_deref())}</td>
            <td data-label="Next Call">{format_optional_timestamp(load.next_check_call_due.as_deref())}</td>
            <td data-label="GPS">{operator_text(load.gps_status.as_deref())}</td>
            <td data-label="Exception">{operator_text(load.exception_state.as_deref())}</td>
            <td data-label="Temp">{operator_text(load.temperature_status.as_deref())}</td>
            <td data-label="Tracking">{tracking_state_label(load.tracking.as_deref())}</td>
            <td data-label="Owner">{operator_text(load.owner.as_deref())}</td>
            <td data-label="Updated By">{operator_text(load.last_updated_by.as_deref())}</td>
        </tr>
    }
}

fn tracking_inspector(
    load: TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> impl IntoView {
    let load_route = format!("/loads/{}", urlencoding::encode(&load.id));
    let task_route = format!(
        "/tasks?related_type=load&related={}",
        urlencoding::encode(&load.id)
    );
    let document_route = format!("/documents?load_id={}", urlencoding::encode(&load.id));
    let summary_rows = tracking_inspector_summary_rows(&load, permissions);
    let appointment_rows = tracking_appointment_detail_rows(&load);
    let current_location_rows = tracking_current_location_rows(&load, permissions);
    let timeline_rows = tracking_inspector_timeline_rows(&load);
    let action_links = tracking_inspector_action_links(&load);

    view! {
        <div class="inspector-header">
            <p class="eyebrow">"Inspector"</p>
            <h2>{load.load_number.clone()}</h2>
        </div>

        <section class="tracking-inspector-section">
            <h3>"Summary"</h3>
            <dl class="tracking-inspector-details">
                {summary_rows.into_iter().map(|row| view! {
                    <dt>{row.0}</dt>
                    <dd>{row.1}</dd>
                }).collect_view()}
            </dl>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Appointments"</h3>
            <dl class="tracking-inspector-details">
                {appointment_rows.into_iter().map(|row| view! {
                    <dt>{row.0}</dt>
                    <dd>{row.1}</dd>
                }).collect_view()}
            </dl>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Current Tracking"</h3>
            <dl class="tracking-inspector-details">
                {current_location_rows.into_iter().map(|row| view! {
                    <dt>{row.0}</dt>
                    <dd>{row.1}</dd>
                }).collect_view()}
                <dt>"ETA"</dt>
                <dd>{format_optional_timestamp(load.eta.as_deref())}</dd>
                <dt>"Confidence"</dt>
                <dd>{operator_text(load.eta_confidence.as_deref())}</dd>
                <dt>"GPS"</dt>
                <dd>{operator_text(load.gps_status.as_deref())}</dd>
                <dt>"Next Call"</dt>
                <dd>{format_optional_timestamp(load.next_check_call_due.as_deref())}</dd>
                <dt>"Tracking"</dt>
                <dd>{tracking_state_label(load.tracking.as_deref())}</dd>
                <dt>"Exception"</dt>
                <dd>{operator_text(load.exception_state.as_deref())}</dd>
                <dt>"Temp"</dt>
                <dd>{operator_text(load.temperature_status.as_deref())}</dd>
            </dl>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Route Timeline"</h3>
            <div class="tracking-inspector-list">
                {if timeline_rows.is_empty() {
                    view! { <p class="tracking-inspector-empty">"No timeline records returned."</p> }.into_view()
                } else {
                    timeline_rows.into_iter().map(|row| view! {
                        <div class="tracking-inspector-list-row">
                            <span>{row.0}</span>
                            <strong>{row.1}</strong>
                        </div>
                    }).collect_view().into_view()
                }}
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Related Work"</h3>
            <div class="tracking-inspector-actions">
                <a href=load_route>"Load details"</a>
                <a href=task_route>"Related tasks"</a>
                <a href=document_route>"Documents"</a>
            </div>
        </section>

        <section class="tracking-inspector-section">
            <h3>"Actions"</h3>
            <div class="tracking-inspector-actions">
                {action_links.into_iter().map(|link| view! {
                    <a href=link.1>{link.0}</a>
                }).collect_view()}
            </div>
        </section>
    }
}

async fn load_tracking_table(
    selected_view: &str,
    custom_views: &[TrackingCustomView],
    filters: &TrackingCommandFilters,
) -> Result<TrackingTableState, String> {
    let route = tracking_view_data_route(selected_view, custom_views, filters);
    let response = Request::get(&route)
        .send()
        .await
        .map_err(|_| "Tracking unavailable".to_string())?;

    if response.status() == 401 {
        return Err("Sign in required".to_string());
    }

    if response.status() == 403 {
        return Err("Permission required".to_string());
    }

    if response.status() == 503 {
        return Err("Database unavailable".to_string());
    }

    if !response.ok() {
        return Err("Tracking unavailable".to_string());
    }

    let response = response
        .json::<TrackingLoadListResponse>()
        .await
        .map_err(|_| "Tracking unavailable".to_string())?;

    Ok(TrackingTableState {
        loads: response.loads,
        next_cursor: response.next_cursor,
    })
}

fn operator_text(value: Option<&str>) -> String {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("-")
        .to_string()
}

fn tracking_lane(origin: Option<&str>, destination: Option<&str>) -> String {
    let origin = operator_text(origin);
    let destination = operator_text(destination);

    if origin == "-" && destination == "-" {
        "-".to_string()
    } else {
        format!("{origin} -> {destination}")
    }
}

fn tracking_view_route(selected_view: &str, custom_views: &[TrackingCustomView]) -> String {
    tracking_view_data_route(
        selected_view,
        custom_views,
        &TrackingCommandFilters::default(),
    )
}

fn tracking_view_data_route(
    selected_view: &str,
    custom_views: &[TrackingCustomView],
    filters: &TrackingCommandFilters,
) -> String {
    let selected_view = tracking_normalized_view_id(Some(selected_view));
    let built_in_id = tracking_view_base_id(&selected_view, custom_views);
    let query = TRACKING_BUILT_IN_VIEWS
        .iter()
        .find(|view| view.id == built_in_id)
        .map(|view| view.query)
        .unwrap_or(TRACKING_BUILT_IN_VIEWS[0].query);
    let mut pairs = query_pairs_from_string(query);

    upsert_query_pair(
        &mut pairs,
        "q",
        &tracking_backend_search_value(&filters.query),
    );
    upsert_query_pair(&mut pairs, "status", &filters.status);
    upsert_query_pair(&mut pairs, "date_range", &filters.date_range);
    upsert_query_pair(&mut pairs, "customer", &filters.customer);
    upsert_query_pair(&mut pairs, "carrier", &filters.carrier);
    upsert_query_pair(&mut pairs, "owner", &filters.owner);
    upsert_query_pair(&mut pairs, "stloads_state", &filters.stloads_state);
    if let Some(tracking_state) = tracking_state_filter(filters) {
        upsert_query_pair(&mut pairs, "tracking_state", &tracking_state);
    }
    upsert_query_pair(&mut pairs, "sort", &tracking_sort_token(&filters.sort));
    upsert_query_pair(&mut pairs, "limit", &tracking_limit_token(&filters.limit));
    upsert_query_pair(
        &mut pairs,
        "cursor",
        &tracking_cursor_token(&filters.cursor),
    );

    format!("/api/loadboard/loads?{}", serialize_query_pairs(&pairs))
}

fn tracking_export_route(
    selected_view: &str,
    custom_views: &[TrackingCustomView],
    filters: &TrackingCommandFilters,
) -> String {
    tracking_view_data_route(selected_view, custom_views, filters).replacen(
        "/api/loadboard/loads?",
        "/api/loadboard/loads/export?",
        1,
    )
}

fn tracking_backend_search_value(value: &str) -> String {
    let value = value.trim();
    if value.chars().count() >= 2 {
        value.to_string()
    } else {
        String::new()
    }
}

fn tracking_view_base_id(selected_view: &str, custom_views: &[TrackingCustomView]) -> String {
    if TRACKING_BUILT_IN_VIEWS
        .iter()
        .any(|view| view.id == selected_view)
    {
        return selected_view.to_string();
    }

    custom_views
        .iter()
        .find(|view| view.id == selected_view)
        .map(|view| tracking_normalized_view_id(Some(&view.base_view_id)))
        .unwrap_or_else(|| TRACKING_DEFAULT_VIEW.to_string())
}

fn tracking_normalized_view_id(value: Option<&str>) -> String {
    let value = value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(TRACKING_DEFAULT_VIEW);

    let known =
        TRACKING_BUILT_IN_VIEWS.iter().any(|view| view.id == value) || value.starts_with("custom_");

    if known {
        value.to_string()
    } else {
        TRACKING_DEFAULT_VIEW.to_string()
    }
}

fn tracking_custom_view_from_label(label: &str, selected_view: &str) -> Option<TrackingCustomView> {
    let label = label.trim();
    if label.is_empty() {
        return None;
    }

    let label = label.chars().take(40).collect::<String>();
    let slug = label
        .chars()
        .filter_map(|character| {
            if character.is_ascii_alphanumeric() {
                Some(character.to_ascii_lowercase())
            } else if character.is_whitespace() || matches!(character, '-' | '_') {
                Some('_')
            } else {
                None
            }
        })
        .collect::<String>()
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_");

    if slug.is_empty() {
        return None;
    }

    Some(TrackingCustomView {
        id: format!("custom_{slug}"),
        label,
        base_view_id: tracking_normalized_view_id(Some(selected_view)),
    })
}

fn tracking_filters_from_query_string(query: &str) -> TrackingCommandFilters {
    TrackingCommandFilters {
        query: query_value(query, "q"),
        status: query_value(query, "status"),
        date_range: query_value(query, "date_range"),
        customer: query_value(query, "customer"),
        carrier: query_value(query, "carrier"),
        driver: query_value(query, "driver"),
        owner: query_value(query, "owner"),
        mode: query_value(query, "mode"),
        pickup_window: query_value(query, "pickup_window"),
        delivery_window: query_value(query, "delivery_window"),
        last_update_age: query_value(query, "last_update_age"),
        eta_risk: query_value(query, "eta_risk"),
        gps_status: query_value(query, "gps_status"),
        exception: query_value(query, "exception"),
        temperature_state: query_value(query, "temperature_state"),
        stloads_state: query_value(query, "stloads_state"),
        sort: tracking_sort_token(&query_value(query, "sort")),
        limit: tracking_limit_token(&query_value(query, "limit")),
        cursor: tracking_cursor_token(&query_value(query, "cursor")),
        selected_id: query_value(query, "selected_id"),
    }
}

fn tracking_view_from_query_string(query: &str) -> Option<String> {
    let value = query_value(query, "view");
    (!value.is_empty()).then(|| tracking_normalized_view_id(Some(&value)))
}

fn tracking_page_url(selected_view: &str, filters: &TrackingCommandFilters) -> String {
    let mut pairs = Vec::<(String, String)>::new();
    let view = tracking_normalized_view_id(Some(selected_view));
    if view != TRACKING_DEFAULT_VIEW {
        pairs.push(("view".to_string(), view));
    }
    upsert_query_pair(&mut pairs, "q", &filters.query);
    upsert_query_pair(&mut pairs, "status", &filters.status);
    upsert_query_pair(&mut pairs, "date_range", &filters.date_range);
    upsert_query_pair(&mut pairs, "customer", &filters.customer);
    upsert_query_pair(&mut pairs, "carrier", &filters.carrier);
    upsert_query_pair(&mut pairs, "driver", &filters.driver);
    upsert_query_pair(&mut pairs, "owner", &filters.owner);
    upsert_query_pair(&mut pairs, "mode", &filters.mode);
    upsert_query_pair(&mut pairs, "pickup_window", &filters.pickup_window);
    upsert_query_pair(&mut pairs, "delivery_window", &filters.delivery_window);
    upsert_query_pair(&mut pairs, "last_update_age", &filters.last_update_age);
    upsert_query_pair(&mut pairs, "eta_risk", &filters.eta_risk);
    upsert_query_pair(&mut pairs, "gps_status", &filters.gps_status);
    upsert_query_pair(&mut pairs, "exception", &filters.exception);
    upsert_query_pair(&mut pairs, "temperature_state", &filters.temperature_state);
    upsert_query_pair(&mut pairs, "stloads_state", &filters.stloads_state);
    if tracking_sort_token(&filters.sort) != "updated_desc" {
        upsert_query_pair(&mut pairs, "sort", &tracking_sort_token(&filters.sort));
    }
    if tracking_limit_token(&filters.limit) != "50" {
        upsert_query_pair(&mut pairs, "limit", &tracking_limit_token(&filters.limit));
    }
    upsert_query_pair(
        &mut pairs,
        "cursor",
        &tracking_cursor_token(&filters.cursor),
    );
    upsert_query_pair(&mut pairs, "selected_id", &filters.selected_id);

    if pairs.is_empty() {
        "/tracking".to_string()
    } else {
        format!("/tracking?{}", serialize_query_pairs(&pairs))
    }
}

fn tracking_limit_token(value: &str) -> String {
    match value.trim().parse::<usize>().unwrap_or(50).clamp(1, 100) {
        1..=25 => "25",
        26..=50 => "50",
        51..=75 => "75",
        _ => "100",
    }
    .to_string()
}

fn tracking_cursor_token(value: &str) -> String {
    let cursor = value.trim().parse::<usize>().unwrap_or(0).min(5000);
    if cursor == 0 {
        String::new()
    } else {
        cursor.to_string()
    }
}

fn tracking_cursor_value(filters: &TrackingCommandFilters) -> usize {
    filters
        .cursor
        .trim()
        .parse::<usize>()
        .unwrap_or(0)
        .min(5000)
}

fn tracking_limit_value(filters: &TrackingCommandFilters) -> usize {
    tracking_limit_token(&filters.limit)
        .parse::<usize>()
        .unwrap_or(50)
}

fn tracking_has_previous_page(filters: &TrackingCommandFilters) -> bool {
    tracking_cursor_value(filters) > 0
}

fn tracking_previous_cursor(filters: &TrackingCommandFilters) -> String {
    tracking_cursor_value(filters)
        .saturating_sub(tracking_limit_value(filters))
        .to_string()
}

fn tracking_page_summary(
    filters: &TrackingCommandFilters,
    state: Option<TrackingTableState>,
) -> String {
    let cursor = tracking_cursor_value(filters);
    let limit = tracking_limit_value(filters);
    match state {
        Some(state) => {
            let start = if state.loads.is_empty() {
                0
            } else {
                cursor + 1
            };
            let end = cursor + state.loads.len();
            let suffix = if state.next_cursor.is_some() {
                "more available"
            } else {
                "end"
            };
            format!("{start}-{end} of {suffix} | {limit} rows")
        }
        None => format!("Loading | {limit} rows"),
    }
}

fn tracking_sort_token(value: &str) -> String {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "load_asc" => "load_asc",
        "load_desc" => "load_desc",
        "status_asc" => "status_asc",
        "status_desc" => "status_desc",
        "pickup_asc" => "pickup_asc",
        "pickup_desc" => "pickup_desc",
        "delivery_asc" => "delivery_asc",
        "delivery_desc" => "delivery_desc",
        "updated_asc" => "updated_asc",
        "updated_desc" => "updated_desc",
        "eta_asc" => "eta_asc",
        "eta_desc" => "eta_desc",
        "eta_confidence_asc" => "eta_confidence_asc",
        "eta_confidence_desc" => "eta_confidence_desc",
        "next_check_call_asc" => "next_check_call_asc",
        "next_check_call_desc" => "next_check_call_desc",
        "gps_status_asc" => "gps_status_asc",
        "gps_status_desc" => "gps_status_desc",
        "exception_asc" => "exception_asc",
        "exception_desc" => "exception_desc",
        "customer_asc" => "customer_asc",
        "customer_desc" => "customer_desc",
        "carrier_asc" => "carrier_asc",
        "carrier_desc" => "carrier_desc",
        "owner_asc" => "owner_asc",
        "owner_desc" => "owner_desc",
        _ => "updated_desc",
    }
    .to_string()
}

fn tracking_state_filter(filters: &TrackingCommandFilters) -> Option<String> {
    [
        filters.gps_status.as_str(),
        filters.eta_risk.as_str(),
        filters.exception.as_str(),
        filters.last_update_age.as_str(),
    ]
    .into_iter()
    .find_map(|value| match value {
        "missing" => Some("no_gps".to_string()),
        "late_pickup" => Some("late_pickup".to_string()),
        "late_delivery" => Some("late_delivery".to_string()),
        "low_confidence" => Some("eta_risk".to_string()),
        "open" | "escalated" | "late_risk" => Some(value.to_string()),
        "stale" | "stale_2h" | "stale_4h" | "stale_8h" => Some("stale".to_string()),
        _ => None,
    })
}

fn tracking_active_filter_chips(filters: &TrackingCommandFilters) -> Vec<TrackingFilterChip> {
    let mut chips = Vec::new();
    push_tracking_filter_chip(&mut chips, "q", "Search", &filters.query);
    push_tracking_filter_chip(&mut chips, "status", "Status", &filters.status);
    push_tracking_filter_chip(&mut chips, "date_range", "Date", &filters.date_range);
    push_tracking_filter_chip(&mut chips, "customer", "Customer", &filters.customer);
    push_tracking_filter_chip(&mut chips, "carrier", "Carrier", &filters.carrier);
    push_tracking_filter_chip(&mut chips, "driver", "Driver", &filters.driver);
    push_tracking_filter_chip(&mut chips, "owner", "Owner", &filters.owner);
    push_tracking_filter_chip(&mut chips, "mode", "Mode", &filters.mode);
    push_tracking_filter_chip(
        &mut chips,
        "pickup_window",
        "Pickup",
        &filters.pickup_window,
    );
    push_tracking_filter_chip(
        &mut chips,
        "delivery_window",
        "Delivery",
        &filters.delivery_window,
    );
    push_tracking_filter_chip(
        &mut chips,
        "last_update_age",
        "Updated",
        &filters.last_update_age,
    );
    push_tracking_filter_chip(&mut chips, "eta_risk", "ETA", &filters.eta_risk);
    push_tracking_filter_chip(&mut chips, "gps_status", "GPS", &filters.gps_status);
    push_tracking_filter_chip(&mut chips, "exception", "Exception", &filters.exception);
    push_tracking_filter_chip(
        &mut chips,
        "temperature_state",
        "Temp",
        &filters.temperature_state,
    );
    push_tracking_filter_chip(
        &mut chips,
        "stloads_state",
        "STLoads",
        &filters.stloads_state,
    );
    if tracking_sort_token(&filters.sort) != "updated_desc" {
        push_tracking_filter_chip(
            &mut chips,
            "sort",
            "Sort",
            &tracking_sort_token(&filters.sort),
        );
    }
    chips
}

fn push_tracking_filter_chip(
    chips: &mut Vec<TrackingFilterChip>,
    key: &'static str,
    label: &'static str,
    value: &str,
) {
    let value = value.trim();
    if !value.is_empty() {
        chips.push(TrackingFilterChip {
            key,
            label,
            value: tracking_filter_value_label(value),
        });
    }
}

fn tracking_filter_value_label(value: &str) -> String {
    value
        .split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn tracking_clear_filter(filters: &mut TrackingCommandFilters, key: &str) {
    match key {
        "q" => filters.query.clear(),
        "status" => filters.status.clear(),
        "date_range" => filters.date_range.clear(),
        "customer" => filters.customer.clear(),
        "carrier" => filters.carrier.clear(),
        "driver" => filters.driver.clear(),
        "owner" => filters.owner.clear(),
        "mode" => filters.mode.clear(),
        "pickup_window" => filters.pickup_window.clear(),
        "delivery_window" => filters.delivery_window.clear(),
        "last_update_age" => filters.last_update_age.clear(),
        "eta_risk" => filters.eta_risk.clear(),
        "gps_status" => filters.gps_status.clear(),
        "exception" => filters.exception.clear(),
        "temperature_state" => filters.temperature_state.clear(),
        "stloads_state" => filters.stloads_state.clear(),
        "sort" => filters.sort.clear(),
        _ => {}
    }
}

fn query_pairs_from_string(query: &str) -> Vec<(String, String)> {
    let query = query.trim().trim_start_matches('?');
    if query.is_empty() {
        return Vec::new();
    }

    query
        .split('&')
        .filter_map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            let key = decode_query_value(key);
            if key.is_empty() {
                None
            } else {
                Some((key, decode_query_value(value)))
            }
        })
        .collect()
}

fn query_value(query: &str, key: &str) -> String {
    query_pairs_from_string(query)
        .into_iter()
        .find(|(candidate, _)| candidate == key)
        .map(|(_, value)| value)
        .unwrap_or_default()
}

fn upsert_query_pair(pairs: &mut Vec<(String, String)>, key: &str, value: &str) {
    let value = value.trim();
    if let Some((_, existing_value)) = pairs.iter_mut().find(|(candidate, _)| candidate == key) {
        if value.is_empty() {
            pairs.retain(|(candidate, _)| candidate != key);
        } else {
            *existing_value = value.to_string();
        }
    } else if !value.is_empty() {
        pairs.push((key.to_string(), value.to_string()));
    }
}

fn serialize_query_pairs(pairs: &[(String, String)]) -> String {
    pairs
        .iter()
        .map(|(key, value)| {
            format!(
                "{}={}",
                urlencoding::encode(key),
                urlencoding::encode(value)
            )
        })
        .collect::<Vec<_>>()
        .join("&")
}

fn decode_query_value(value: &str) -> String {
    urlencoding::decode(value)
        .map(|value| value.into_owned())
        .unwrap_or_else(|_| value.to_string())
}

fn tracking_command_permissions(permissions: &[String]) -> TrackingCommandPermissions {
    TrackingCommandPermissions {
        can_filter: has_tracking_permission(permissions, "loads.read")
            || has_tracking_permission(permissions, "search.loads")
            || has_tracking_permission(permissions, "search.read")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin"),
        can_export: has_tracking_permission(permissions, "loads.export")
            || has_tracking_permission(permissions, "search.export")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin"),
        can_create: has_tracking_permission(permissions, "tasks.create")
            || has_tracking_permission(permissions, "tasks.admin")
            || has_tracking_permission(permissions, "search.admin"),
        can_view_contact: has_tracking_permission(permissions, "loads.contact")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin"),
        can_view_precise_location: has_tracking_permission(permissions, "loads.location.precise")
            || has_tracking_permission(permissions, "loads.admin")
            || has_tracking_permission(permissions, "search.admin"),
    }
}

fn has_tracking_permission(permissions: &[String], permission: &str) -> bool {
    permissions.iter().any(|candidate| candidate == permission)
}

fn upsert_tracking_custom_view(views: &mut Vec<TrackingCustomView>, next: TrackingCustomView) {
    views.retain(|view| view.id != next.id);
    views.insert(0, next);
    views.truncate(TRACKING_CUSTOM_VIEW_LIMIT);
}

fn tracking_storage_user(user_email: Option<&str>) -> String {
    user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string())
}

fn tracking_selected_view_storage_key(user_email: Option<&str>) -> String {
    format!(
        "sabertms.tracking.selected-view.{}",
        tracking_storage_user(user_email)
    )
}

fn tracking_custom_views_storage_key(user_email: Option<&str>) -> String {
    format!(
        "sabertms.tracking.custom-views.{}",
        tracking_storage_user(user_email)
    )
}

#[cfg(target_arch = "wasm32")]
fn read_tracking_selected_view(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_tracking_selected_view(_key: &str) -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_tracking_selected_view(key: &str, view_id: &str) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, view_id);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_tracking_selected_view(_key: &str, _view_id: &str) {}

#[cfg(target_arch = "wasm32")]
fn read_tracking_custom_views(key: &str) -> Vec<TrackingCustomView> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
        .and_then(|value| serde_json::from_str::<Vec<TrackingCustomView>>(&value).ok())
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn read_tracking_custom_views(_key: &str) -> Vec<TrackingCustomView> {
    Vec::new()
}

#[cfg(target_arch = "wasm32")]
fn write_tracking_custom_views(key: &str, views: &[TrackingCustomView]) {
    let Ok(value) = serde_json::to_string(views) else {
        return;
    };
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, &value);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_tracking_custom_views(_key: &str, _views: &[TrackingCustomView]) {}

fn tracking_state_label(value: Option<&str>) -> String {
    let value = operator_text(value);
    match value.to_ascii_lowercase().replace(['_', '-'], " ").as_str() {
        "missing" => "Missing".to_string(),
        "stale" => "Stale".to_string(),
        "current" => "Current".to_string(),
        "tracking gap" => "Tracking gap".to_string(),
        _ => value,
    }
}

fn tracking_selected_load(
    loads: &[TrackingLoadRecord],
    selected_id: &str,
) -> Option<TrackingLoadRecord> {
    let selected_id = selected_id.trim();
    if selected_id.is_empty() {
        return None;
    }

    loads.iter().find(|load| load.id == selected_id).cloned()
}

fn tracking_inspector_timeline_rows(load: &TrackingLoadRecord) -> Vec<(String, String)> {
    if !load.route_timeline.is_empty() {
        let mut timeline = load.route_timeline.clone();
        timeline.sort_by(|left, right| {
            left.timestamp
                .cmp(&right.timestamp)
                .then_with(|| left.stop_sequence.cmp(&right.stop_sequence))
                .then_with(|| left.label.cmp(&right.label))
        });

        return timeline
            .into_iter()
            .filter_map(tracking_timeline_event_row)
            .collect();
    }

    let rows = [
        (
            "Pickup",
            format_optional_timestamp(load.pickup_at.as_deref()),
        ),
        ("Current", operator_text(load.current_location.as_deref())),
        ("ETA", format_optional_timestamp(load.eta.as_deref())),
        (
            "Delivery",
            format_optional_timestamp(load.delivery_at.as_deref()),
        ),
        ("Last update", format_short_timestamp(&load.updated_at)),
    ];

    rows.into_iter()
        .filter(|(_, value)| value != "-")
        .map(|(label, value)| (label.to_string(), value))
        .collect()
}

fn tracking_timeline_event_row(event: TrackingTimelineEvent) -> Option<(String, String)> {
    let timestamp = format_optional_timestamp(Some(&event.timestamp));
    if timestamp == "-" {
        return None;
    }

    let label = operator_text(Some(&event.label));
    if label == "-" {
        return None;
    }

    let label = event
        .stop_sequence
        .map(|stop| format!("Stop {stop} - {label}"))
        .unwrap_or(label);
    let detail = [
        Some(timestamp),
        normalized_timeline_detail(event.location.as_deref()),
        normalized_timeline_detail(event.actor.as_deref()),
        normalized_timeline_detail(event.source.as_deref()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" | ");

    Some((label, detail))
}

fn normalized_timeline_detail(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn tracking_appointment_detail_rows(load: &TrackingLoadRecord) -> Vec<(String, String)> {
    vec![
        (
            "Pickup window".to_string(),
            tracking_appointment_window(
                load.pickup_window_start
                    .as_deref()
                    .or(load.pickup_at.as_deref()),
                load.pickup_window_end.as_deref(),
                load.appointment_timezone.as_deref(),
            ),
        ),
        (
            "Delivery window".to_string(),
            tracking_appointment_window(
                load.delivery_window_start
                    .as_deref()
                    .or(load.delivery_at.as_deref()),
                load.delivery_window_end.as_deref(),
                load.appointment_timezone.as_deref(),
            ),
        ),
        (
            "Appointment".to_string(),
            operator_text(load.appointment_state.as_deref()),
        ),
        (
            "Pickup arrival".to_string(),
            operator_text(load.pickup_arrival_status.as_deref()),
        ),
        (
            "Pickup departure".to_string(),
            operator_text(load.pickup_departure_status.as_deref()),
        ),
        (
            "Delivery arrival".to_string(),
            operator_text(load.delivery_arrival_status.as_deref()),
        ),
        (
            "Delivery departure".to_string(),
            operator_text(load.delivery_departure_status.as_deref()),
        ),
        (
            "Risk".to_string(),
            operator_text(load.appointment_risk.as_deref()),
        ),
        (
            "Missed reason".to_string(),
            operator_text(load.missed_appointment_reason.as_deref()),
        ),
    ]
    .into_iter()
    .map(|(label, value)| {
        if matches!(label.as_str(), "Pickup window" | "Delivery window") && value == "-" {
            (label, "Missing".to_string())
        } else {
            (label, value)
        }
    })
    .collect()
}

fn tracking_appointment_window(
    start: Option<&str>,
    end: Option<&str>,
    timezone: Option<&str>,
) -> String {
    let start = format_optional_timestamp(start);
    if start == "-" {
        return "-".to_string();
    }

    let timezone = normalized_timeline_detail(timezone);
    let end = format_optional_timestamp(end);
    let mut value = if end == "-" {
        start
    } else {
        format!("{start} to {end}")
    };

    if let Some(timezone) = timezone {
        value.push(' ');
        value.push_str(&timezone);
    }

    value
}

fn tracking_current_location_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<(String, String)> {
    vec![
        ("Location".to_string(), tracking_location_display(load)),
        (
            "Coordinates".to_string(),
            tracking_coordinates_display(load, permissions),
        ),
        (
            "Source".to_string(),
            operator_text(load.current_location_source.as_deref()),
        ),
        (
            "Timestamp".to_string(),
            format_optional_timestamp(load.current_location_at.as_deref()),
        ),
        (
            "Freshness".to_string(),
            tracking_location_signal(load.current_location_freshness.as_deref()),
        ),
        (
            "Confidence".to_string(),
            tracking_location_signal(load.current_location_confidence.as_deref()),
        ),
        (
            "Service".to_string(),
            tracking_location_signal(load.location_service_state.as_deref()),
        ),
    ]
}

fn tracking_location_display(load: &TrackingLoadRecord) -> String {
    let city_state = match (
        normalized_timeline_detail(load.current_location_city.as_deref()),
        normalized_timeline_detail(load.current_location_state.as_deref()),
    ) {
        (Some(city), Some(state)) => Some(format!("{city}, {state}")),
        (Some(city), None) => Some(city),
        (None, Some(state)) => Some(state),
        (None, None) => None,
    };

    city_state
        .or_else(|| normalized_timeline_detail(load.current_location.as_deref()))
        .unwrap_or_else(|| "Missing".to_string())
}

fn tracking_coordinates_display(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> String {
    let latitude = normalized_timeline_detail(load.current_location_latitude.as_deref());
    let longitude = normalized_timeline_detail(load.current_location_longitude.as_deref());

    match (latitude, longitude) {
        (Some(latitude), Some(longitude)) if permissions.can_view_precise_location => {
            format!("{latitude}, {longitude}")
        }
        (Some(_), Some(_)) => "Restricted".to_string(),
        _ => "-".to_string(),
    }
}

fn tracking_location_signal(value: Option<&str>) -> String {
    let value = operator_text(value);
    if value == "-" {
        return value;
    }

    let mut chars = value.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
        None => value,
    }
}

fn tracking_inspector_summary_rows(
    load: &TrackingLoadRecord,
    permissions: TrackingCommandPermissions,
) -> Vec<(String, String)> {
    vec![
        (
            "Load".to_string(),
            tracking_required_text(Some(&load.load_number)),
        ),
        (
            "Status".to_string(),
            tracking_required_text(Some(&load.status)),
        ),
        (
            "Customer".to_string(),
            tracking_required_text(load.customer.as_deref()),
        ),
        (
            "Carrier".to_string(),
            operator_text(load.carrier.as_deref()),
        ),
        (
            "Driver".to_string(),
            if permissions.can_view_contact {
                operator_text(load.driver_contact.as_deref())
            } else {
                "Restricted".to_string()
            },
        ),
        ("Owner".to_string(), operator_text(load.owner.as_deref())),
        (
            "Origin".to_string(),
            tracking_required_text(load.origin.as_deref()),
        ),
        (
            "Destination".to_string(),
            tracking_required_text(load.destination.as_deref()),
        ),
        (
            "Mode".to_string(),
            load.mode
                .as_deref()
                .map(|value| operator_text(Some(value)))
                .unwrap_or_else(|| "Not returned".to_string()),
        ),
        (
            "Equipment".to_string(),
            tracking_required_text(load.equipment_requirements.as_deref()),
        ),
        (
            "Pickup".to_string(),
            tracking_required_timestamp(load.pickup_at.as_deref()),
        ),
        (
            "Delivery".to_string(),
            tracking_required_timestamp(load.delivery_at.as_deref()),
        ),
        (
            "Updated".to_string(),
            format_short_timestamp(&load.updated_at),
        ),
    ]
}

fn tracking_required_text(value: Option<&str>) -> String {
    let text = operator_text(value);
    if text == "-" {
        "Missing".to_string()
    } else {
        text
    }
}

fn tracking_required_timestamp(value: Option<&str>) -> String {
    let text = format_optional_timestamp(value);
    if text == "-" {
        "Missing".to_string()
    } else {
        text
    }
}

fn tracking_inspector_action_links(load: &TrackingLoadRecord) -> Vec<(String, String)> {
    let encoded_id = urlencoding::encode(&load.id);
    vec![
        (
            "Create task".to_string(),
            format!("/tasks?type=tracking_check&related_type=load&related={encoded_id}"),
        ),
        (
            "Open timeline".to_string(),
            format!("/loads/{encoded_id}?section=events&category=tracking"),
        ),
        (
            "Customer update history".to_string(),
            format!("/loads/{encoded_id}?section=events&category=customer_update"),
        ),
        (
            "Audit trail".to_string(),
            format!("/loads/{encoded_id}?section=events&category=audit"),
        ),
    ]
}

fn tracking_adjacent_selection_id(
    loads: &[TrackingLoadRecord],
    current_id: &str,
    direction: i32,
) -> Option<String> {
    if loads.is_empty() {
        return None;
    }

    let current_index = loads
        .iter()
        .position(|load| load.id == current_id)
        .unwrap_or(0);
    let next_index = if direction < 0 {
        current_index.saturating_sub(1)
    } else {
        (current_index + 1).min(loads.len().saturating_sub(1))
    };

    loads.get(next_index).map(|load| load.id.clone())
}

fn tracking_keyboard_shortcut_allowed(key: &str, editing: bool) -> bool {
    match key {
        "ArrowDown" | "ArrowUp" | "Enter" | "Escape" => !editing,
        _ => false,
    }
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

fn tracking_row_class(load: &TrackingLoadRecord) -> String {
    let severity = tracking_row_severity(load);
    if severity.is_empty() {
        "tracking-row".to_string()
    } else {
        format!("tracking-row tracking-row-{severity}")
    }
}

fn tracking_row_severity(load: &TrackingLoadRecord) -> &'static str {
    let values = [
        load.tracking.as_deref(),
        load.exception_state.as_deref(),
        load.gps_status.as_deref(),
        load.temperature_status.as_deref(),
        load.stloads_state.as_deref(),
        load.eta_confidence.as_deref(),
    ]
    .into_iter()
    .flatten()
    .map(tracking_severity_token)
    .collect::<Vec<_>>()
    .join(" ");

    if values.contains("temperature exception") || values.contains("temperature critical") {
        "temperature"
    } else if values.contains("stloads failed")
        || values.contains("sync failed")
        || values.contains("loadboard failed")
    {
        "stloads"
    } else if values.contains("late pickup") || values.contains("late delivery") {
        "late-risk"
    } else if values.contains("route deviation") {
        "route"
    } else if values.contains("customer escalation") || values.contains("escalated") {
        "customer"
    } else if values.contains("detention") {
        "detention"
    } else if values.contains("no gps")
        || values.contains("gps missing")
        || values.contains("gps failed")
        || values == "missing"
    {
        "gps"
    } else if values.contains("check call due") || values.contains("checkcall due") {
        "check-call"
    } else if values.contains("stale")
        || values.contains("tracking gap")
        || values.contains("missing tracking")
    {
        "stale"
    } else {
        ""
    }
}

fn tracking_severity_token(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .replace(['_', '-'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn format_optional_timestamp(value: Option<&str>) -> String {
    value
        .map(format_short_timestamp)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn format_short_timestamp(value: &str) -> String {
    let value = value.trim();
    if value.len() >= 16 {
        value[..16].replace('T', " ")
    } else if value.is_empty() {
        "-".to_string()
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracking_lane_uses_plain_operator_text() {
        assert_eq!(
            tracking_lane(Some("Dallas, TX"), Some("Tulsa, OK")),
            "Dallas, TX -> Tulsa, OK"
        );
        assert_eq!(tracking_lane(None, None), "-");
    }

    #[test]
    fn tracking_table_column_count_matches_rendered_headers() {
        assert_eq!(TRACKING_COLUMNS, 20);
    }

    #[test]
    fn tracking_state_labels_are_operator_facing() {
        assert_eq!(tracking_state_label(Some("missing")), "Missing");
        assert_eq!(tracking_state_label(Some("tracking_gap")), "Tracking gap");
        assert_eq!(tracking_state_label(None), "-");
    }

    #[test]
    fn tracking_row_severity_class_maps_operational_risks() {
        let mut load = tracking_test_load();

        load.tracking = Some("late_delivery".to_string());
        assert_eq!(
            tracking_row_class(&load),
            "tracking-row tracking-row-late-risk"
        );

        load = tracking_test_load();
        load.gps_status = Some("missing".to_string());
        assert_eq!(tracking_row_class(&load), "tracking-row tracking-row-gps");

        load = tracking_test_load();
        load.tracking = Some("check_call_due".to_string());
        assert_eq!(
            tracking_row_class(&load),
            "tracking-row tracking-row-check-call"
        );

        load = tracking_test_load();
        load.exception_state = Some("customer_escalation".to_string());
        assert_eq!(
            tracking_row_class(&load),
            "tracking-row tracking-row-customer"
        );

        load = tracking_test_load();
        load.tracking = Some("route_deviation".to_string());
        assert_eq!(tracking_row_class(&load), "tracking-row tracking-row-route");

        load = tracking_test_load();
        load.tracking = Some("detention_risk".to_string());
        assert_eq!(
            tracking_row_class(&load),
            "tracking-row tracking-row-detention"
        );

        load = tracking_test_load();
        load.temperature_status = Some("temperature_exception".to_string());
        assert_eq!(
            tracking_row_class(&load),
            "tracking-row tracking-row-temperature"
        );

        load = tracking_test_load();
        load.stloads_state = Some("sync_failed".to_string());
        assert_eq!(
            tracking_row_class(&load),
            "tracking-row tracking-row-stloads"
        );

        load = tracking_test_load();
        load.tracking = Some("stale".to_string());
        assert_eq!(tracking_row_class(&load), "tracking-row tracking-row-stale");
    }

    #[test]
    fn tracking_selection_model_finds_clears_and_moves_within_page() {
        let loads = vec![
            tracking_test_load_with_id("load-1"),
            tracking_test_load_with_id("load-2"),
            tracking_test_load_with_id("load-3"),
        ];

        assert_eq!(
            tracking_selected_load(&loads, "load-2").map(|load| load.id),
            Some("load-2".to_string())
        );
        assert!(tracking_selected_load(&loads, "missing-load").is_none());
        assert_eq!(
            tracking_adjacent_selection_id(&loads, "load-2", 1),
            Some("load-3".to_string())
        );
        assert_eq!(
            tracking_adjacent_selection_id(&loads, "load-2", -1),
            Some("load-1".to_string())
        );
        assert_eq!(
            tracking_adjacent_selection_id(&loads, "load-3", 1),
            Some("load-3".to_string())
        );
        assert_eq!(
            tracking_adjacent_selection_id(&loads, "missing-load", -1),
            Some("load-1".to_string())
        );
        assert!(tracking_keyboard_shortcut_allowed("Enter", false));
        assert!(tracking_keyboard_shortcut_allowed("Escape", false));
        assert!(!tracking_keyboard_shortcut_allowed("Enter", true));
        assert!(!tracking_keyboard_shortcut_allowed("ArrowDown", true));
        assert!(!tracking_keyboard_shortcut_allowed("A", false));
    }

    #[test]
    fn tracking_inspector_uses_selected_load_without_placeholder_history() {
        let mut load = tracking_test_load_with_id("load-77");
        load.pickup_at = Some("2026-05-27T08:00:00Z".to_string());
        load.current_location = Some("Dallas, TX".to_string());
        load.eta = Some("2026-05-27T17:30:00Z".to_string());
        load.delivery_at = Some("2026-05-27T18:00:00Z".to_string());

        let rows = tracking_inspector_timeline_rows(&load);
        assert_eq!(
            rows.iter().map(|row| row.0.as_str()).collect::<Vec<_>>(),
            vec!["Pickup", "Current", "ETA", "Delivery", "Last update"]
        );
        assert!(!rows.iter().any(|(_, value)| value == "-"));

        let empty = tracking_test_load_with_id("load-empty");
        let empty_rows = tracking_inspector_timeline_rows(&empty);
        assert_eq!(
            empty_rows
                .iter()
                .map(|row| row.0.as_str())
                .collect::<Vec<_>>(),
            vec!["Last update"]
        );
    }

    #[test]
    fn tracking_route_timeline_sorts_backend_events_and_shows_context() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-99",
            "load_number": "SAB-99",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "route_timeline": [
                {
                    "label": "Delivery arrived",
                    "timestamp": "2026-05-27T17:00:00Z",
                    "actor": "dispatcher@saber.test",
                    "source": "manual",
                    "stop_sequence": 2,
                    "location": "Tulsa, OK"
                },
                {
                    "label": "Pickup departed",
                    "timestamp": "2026-05-27T09:00:00Z",
                    "actor": "gps-provider",
                    "source": "gps",
                    "stop_sequence": 1,
                    "location": "Dallas, TX"
                },
                {
                    "label": "Pickup arrived",
                    "timestamp": "2026-05-27T08:00:00Z",
                    "actor": "carrier",
                    "source": "check call",
                    "stop_sequence": 1,
                    "location": "Dallas, TX"
                }
            ]
        }))
        .expect("tracking load with backend timeline");

        let rows = tracking_inspector_timeline_rows(&load);

        assert_eq!(
            rows.iter().map(|row| row.0.as_str()).collect::<Vec<_>>(),
            vec![
                "Stop 1 - Pickup arrived",
                "Stop 1 - Pickup departed",
                "Stop 2 - Delivery arrived"
            ]
        );
        assert_eq!(
            rows.iter().map(|row| row.1.as_str()).collect::<Vec<_>>(),
            vec![
                "2026-05-27 08:00 | Dallas, TX | carrier | check call",
                "2026-05-27 09:00 | Dallas, TX | gps-provider | gps",
                "2026-05-27 17:00 | Tulsa, OK | dispatcher@saber.test | manual"
            ]
        );
    }

    #[test]
    fn tracking_appointment_detail_rows_show_timezone_status_risk_and_missed_reason() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-100",
            "load_number": "SAB-100",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "pickup_at": "2026-05-27T08:00:00-05:00",
            "delivery_at": "2026-05-28T17:00:00-05:00",
            "appointment_timezone": "America/Chicago",
            "appointment_state": "Scheduled",
            "pickup_window_start": "2026-05-27T08:00:00-05:00",
            "pickup_window_end": "2026-05-27T10:00:00-05:00",
            "delivery_window_start": "2026-05-28T17:00:00-05:00",
            "delivery_window_end": "2026-05-28T19:00:00-05:00",
            "pickup_arrival_status": "On site",
            "pickup_departure_status": "Departed",
            "delivery_arrival_status": "At risk",
            "delivery_departure_status": "Pending",
            "appointment_risk": "Delivery may miss window",
            "missed_appointment_reason": "Facility delay"
        }))
        .expect("tracking load with appointment details");

        let rows = tracking_appointment_detail_rows(&load);

        assert_eq!(
            rows,
            vec![
                (
                    "Pickup window".to_string(),
                    "2026-05-27 08:00 to 2026-05-27 10:00 America/Chicago".to_string()
                ),
                (
                    "Delivery window".to_string(),
                    "2026-05-28 17:00 to 2026-05-28 19:00 America/Chicago".to_string()
                ),
                ("Appointment".to_string(), "Scheduled".to_string()),
                ("Pickup arrival".to_string(), "On site".to_string()),
                ("Pickup departure".to_string(), "Departed".to_string()),
                ("Delivery arrival".to_string(), "At risk".to_string()),
                ("Delivery departure".to_string(), "Pending".to_string()),
                ("Risk".to_string(), "Delivery may miss window".to_string()),
                ("Missed reason".to_string(), "Facility delay".to_string()),
            ]
        );

        let empty = tracking_test_load_with_id("load-empty");
        let empty_rows = tracking_appointment_detail_rows(&empty);
        assert!(empty_rows.contains(&("Pickup window".to_string(), "Missing".to_string())));
        assert!(empty_rows.contains(&("Delivery window".to_string(), "Missing".to_string())));
    }

    #[test]
    fn tracking_current_location_rows_show_freshness_and_gate_coordinates() {
        let load: TrackingLoadRecord = serde_json::from_value(serde_json::json!({
            "id": "load-101",
            "load_number": "SAB-101",
            "status": "in_transit",
            "updated_at": "2026-05-27T12:00:00Z",
            "current_location": "Dallas, TX",
            "current_location_city": "Dallas",
            "current_location_state": "TX",
            "current_location_latitude": "32.7767",
            "current_location_longitude": "-96.7970",
            "current_location_source": "ELD",
            "current_location_at": "2026-05-27T11:45:00Z",
            "current_location_freshness": "Fresh",
            "current_location_confidence": "High",
            "location_service_state": "Available"
        }))
        .expect("tracking load with current location");

        let restricted =
            tracking_current_location_rows(&load, TrackingCommandPermissions::default());
        assert!(restricted.contains(&("Location".to_string(), "Dallas, TX".to_string())));
        assert!(restricted.contains(&("Coordinates".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Source".to_string(), "ELD".to_string())));
        assert!(restricted.contains(&("Timestamp".to_string(), "2026-05-27 11:45".to_string())));
        assert!(restricted.contains(&("Freshness".to_string(), "Fresh".to_string())));
        assert!(restricted.contains(&("Confidence".to_string(), "High".to_string())));
        assert!(restricted.contains(&("Service".to_string(), "Available".to_string())));

        let allowed = tracking_current_location_rows(
            &load,
            TrackingCommandPermissions {
                can_view_precise_location: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(allowed.contains(&("Coordinates".to_string(), "32.7767, -96.7970".to_string())));

        let mut stale = tracking_test_load_with_id("load-stale");
        stale.current_location_freshness = Some("stale".to_string());
        stale.current_location_confidence = Some("low".to_string());
        stale.location_service_state = Some("provider unavailable".to_string());
        let stale_rows =
            tracking_current_location_rows(&stale, TrackingCommandPermissions::default());
        assert!(stale_rows.contains(&("Location".to_string(), "Missing".to_string())));
        assert!(stale_rows.contains(&("Freshness".to_string(), "Stale".to_string())));
        assert!(stale_rows.contains(&("Confidence".to_string(), "Low".to_string())));
        assert!(stale_rows.contains(&("Service".to_string(), "Provider unavailable".to_string())));
    }

    #[test]
    fn tracking_inspector_action_routes_stay_in_existing_surfaces() {
        let load = tracking_test_load_with_id("load 77");
        let links = tracking_inspector_action_links(&load);

        assert_eq!(
            links,
            vec![
                (
                    "Create task".to_string(),
                    "/tasks?type=tracking_check&related_type=load&related=load%2077".to_string(),
                ),
                (
                    "Open timeline".to_string(),
                    "/loads/load%2077?section=events&category=tracking".to_string(),
                ),
                (
                    "Customer update history".to_string(),
                    "/loads/load%2077?section=events&category=customer_update".to_string(),
                ),
                (
                    "Audit trail".to_string(),
                    "/loads/load%2077?section=events&category=audit".to_string(),
                ),
            ]
        );
    }

    #[test]
    fn tracking_inspector_summary_shows_required_missing_and_restricted_fields() {
        let mut load = tracking_test_load_with_id("load-88");
        load.status = "in_transit".to_string();
        load.customer = Some("Acme".to_string());
        load.origin = Some("Dallas, TX".to_string());
        load.destination = Some("Tulsa, OK".to_string());
        load.pickup_at = Some("2026-05-27T08:00:00Z".to_string());
        load.delivery_at = Some("2026-05-27T18:00:00Z".to_string());
        load.driver_contact = Some("Maria / 555-0100".to_string());
        load.mode = Some("Truckload".to_string());
        load.equipment_requirements = Some("53 ft van".to_string());

        let restricted =
            tracking_inspector_summary_rows(&load, TrackingCommandPermissions::default());
        assert!(restricted.contains(&("Driver".to_string(), "Restricted".to_string())));
        assert!(restricted.contains(&("Mode".to_string(), "Truckload".to_string())));
        assert!(restricted.contains(&("Equipment".to_string(), "53 ft van".to_string())));
        assert!(restricted.contains(&("Origin".to_string(), "Dallas, TX".to_string())));
        assert!(restricted.contains(&("Destination".to_string(), "Tulsa, OK".to_string())));

        let allowed = tracking_inspector_summary_rows(
            &load,
            TrackingCommandPermissions {
                can_view_contact: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(allowed.contains(&("Driver".to_string(), "Maria / 555-0100".to_string())));

        let empty = tracking_test_load_with_id("load-empty");
        let empty_rows = tracking_inspector_summary_rows(
            &empty,
            TrackingCommandPermissions {
                can_view_contact: true,
                ..TrackingCommandPermissions::default()
            },
        );
        assert!(empty_rows.contains(&("Customer".to_string(), "Missing".to_string())));
        assert!(empty_rows.contains(&("Origin".to_string(), "Missing".to_string())));
        assert!(empty_rows.contains(&("Destination".to_string(), "Missing".to_string())));
        assert!(empty_rows.contains(&("Mode".to_string(), "Not returned".to_string())));
        assert!(empty_rows.contains(&("Equipment".to_string(), "Missing".to_string())));
        assert!(empty_rows.contains(&("Pickup".to_string(), "Missing".to_string())));
        assert!(empty_rows.contains(&("Delivery".to_string(), "Missing".to_string())));
    }

    #[test]
    fn tracking_route_uses_real_load_backend() {
        assert_eq!(
            TRACKING_LOADS_ROUTE,
            "/api/loadboard/loads?archive_scope=all&sort=updated_desc&limit=50"
        );
    }

    #[test]
    fn tracking_saved_views_cover_required_operations() {
        let labels = TRACKING_BUILT_IN_VIEWS
            .iter()
            .map(|view| view.label)
            .collect::<Vec<_>>();

        for required in [
            "Active Tracking",
            "Needs Update",
            "Late Pickup Risk",
            "Late Delivery Risk",
            "No GPS",
            "Check Call Due",
            "In Transit",
            "Delivered Today",
            "Customer Escalations",
            "STLoads Visibility Issues",
        ] {
            assert!(labels.contains(&required), "missing {required}");
        }
    }

    #[test]
    fn tracking_view_routes_use_existing_load_endpoint() {
        assert_eq!(
            tracking_view_route("no_gps", &[]),
            "/api/loadboard/loads?tracking_state=no_gps&archive_scope=all&sort=updated_desc&limit=50"
        );
        assert_eq!(tracking_view_route("unknown", &[]), TRACKING_LOADS_ROUTE);
    }

    #[test]
    fn tracking_command_filters_preserve_url_state() {
        let filters = TrackingCommandFilters {
            query: "SBR".to_string(),
            status: "covered".to_string(),
            date_range: "today".to_string(),
            customer: "Acme".to_string(),
            carrier: "Blue Line".to_string(),
            driver: "Maria".to_string(),
            owner: "ops@saber.test".to_string(),
            mode: "truckload".to_string(),
            pickup_window: "today".to_string(),
            delivery_window: "tomorrow".to_string(),
            last_update_age: "stale_4h".to_string(),
            eta_risk: "late_delivery".to_string(),
            gps_status: "missing".to_string(),
            exception: "open".to_string(),
            temperature_state: "watch".to_string(),
            stloads_state: "failed".to_string(),
            sort: "eta_desc".to_string(),
            limit: "75".to_string(),
            cursor: "150".to_string(),
            selected_id: "load-123".to_string(),
        };

        assert_eq!(
            tracking_page_url("no_gps", &filters),
            "/tracking?view=no_gps&q=SBR&status=covered&date_range=today&customer=Acme&carrier=Blue%20Line&driver=Maria&owner=ops%40saber.test&mode=truckload&pickup_window=today&delivery_window=tomorrow&last_update_age=stale_4h&eta_risk=late_delivery&gps_status=missing&exception=open&temperature_state=watch&stloads_state=failed&sort=eta_desc&limit=75&cursor=150&selected_id=load-123"
        );
        assert_eq!(
            tracking_filters_from_query_string(
                "q=SBR&driver=Maria&mode=truckload&gps_status=missing&stloads_state=failed"
            )
            .gps_status,
            "missing"
        );
        assert_eq!(
            tracking_filters_from_query_string("sort=bad desc; drop table").sort,
            "updated_desc"
        );
    }

    #[test]
    fn tracking_pagination_uses_bounded_url_state_and_existing_cursor_route() {
        let filters = TrackingCommandFilters {
            limit: "500".to_string(),
            cursor: "9999".to_string(),
            selected_id: "load-42".to_string(),
            ..TrackingCommandFilters::default()
        };

        assert_eq!(tracking_limit_token(&filters.limit), "100");
        assert_eq!(tracking_cursor_token(&filters.cursor), "5000");
        assert_eq!(tracking_previous_cursor(&filters), "4900");
        assert_eq!(
            tracking_page_url("active", &filters),
            "/tracking?limit=100&cursor=5000&selected_id=load-42"
        );
        assert_eq!(
            tracking_view_data_route("active", &[], &filters),
            "/api/loadboard/loads?archive_scope=all&sort=updated_desc&limit=100&cursor=5000"
        );
    }

    #[test]
    fn tracking_page_summary_keeps_layout_text_stable() {
        let filters = TrackingCommandFilters {
            limit: "25".to_string(),
            cursor: "25".to_string(),
            ..TrackingCommandFilters::default()
        };
        let state = TrackingTableState {
            loads: vec![TrackingLoadRecord {
                id: "1".to_string(),
                load_number: "L-1".to_string(),
                status: "covered".to_string(),
                customer: None,
                origin: None,
                destination: None,
                pickup_at: None,
                delivery_at: None,
                carrier: None,
                driver_contact: None,
                tracking: None,
                exception_state: None,
                owner: None,
                updated_at: "2026-05-27T12:00:00Z".to_string(),
                stloads_state: None,
                current_location: None,
                current_location_city: None,
                current_location_state: None,
                current_location_latitude: None,
                current_location_longitude: None,
                current_location_source: None,
                current_location_at: None,
                current_location_freshness: None,
                current_location_confidence: None,
                location_service_state: None,
                eta: None,
                eta_confidence: None,
                next_check_call_due: None,
                gps_status: None,
                temperature_status: None,
                last_updated_by: None,
                mode: None,
                equipment_requirements: None,
                route_timeline: Vec::new(),
                appointment_state: None,
                appointment_timezone: None,
                pickup_window_start: None,
                pickup_window_end: None,
                delivery_window_start: None,
                delivery_window_end: None,
                pickup_arrival_status: None,
                pickup_departure_status: None,
                delivery_arrival_status: None,
                delivery_departure_status: None,
                appointment_risk: None,
                missed_appointment_reason: None,
            }],
            next_cursor: Some(50),
        };

        assert_eq!(
            tracking_page_summary(&filters, Some(state)),
            "26-26 of more available | 25 rows"
        );
    }

    #[test]
    fn tracking_data_route_uses_supported_backend_filters() {
        let filters = TrackingCommandFilters {
            query: "SBR".to_string(),
            customer: "Acme".to_string(),
            carrier: "Blue Line".to_string(),
            driver: "Maria".to_string(),
            owner: "ops@saber.test".to_string(),
            mode: "truckload".to_string(),
            eta_risk: "late_delivery".to_string(),
            gps_status: "missing".to_string(),
            stloads_state: "failed".to_string(),
            sort: "next_check_call_asc".to_string(),
            ..TrackingCommandFilters::default()
        };

        assert_eq!(
            tracking_view_data_route("active", &[], &filters),
            "/api/loadboard/loads?archive_scope=all&sort=next_check_call_asc&limit=50&q=SBR&customer=Acme&carrier=Blue%20Line&owner=ops%40saber.test&stloads_state=failed&tracking_state=no_gps"
        );
    }

    #[test]
    fn tracking_active_filter_chips_clear_individual_filters() {
        let mut filters = TrackingCommandFilters {
            query: "SBR".to_string(),
            owner: "ops@saber.test".to_string(),
            gps_status: "missing".to_string(),
            temperature_state: "watch".to_string(),
            ..TrackingCommandFilters::default()
        };

        let chips = tracking_active_filter_chips(&filters);
        assert_eq!(
            chips.iter().map(|chip| chip.key).collect::<Vec<_>>(),
            vec!["q", "owner", "gps_status", "temperature_state"]
        );
        assert_eq!(chips[2].value, "Missing");

        tracking_clear_filter(&mut filters, "gps_status");
        assert!(filters.gps_status.is_empty());
        assert_eq!(
            tracking_page_url("active", &filters),
            "/tracking?q=SBR&owner=ops%40saber.test&temperature_state=watch"
        );
    }

    #[test]
    fn tracking_search_requires_two_characters_before_backend_query() {
        let broad = TrackingCommandFilters {
            query: "S".to_string(),
            ..TrackingCommandFilters::default()
        };
        let valid = TrackingCommandFilters {
            query: "SB".to_string(),
            ..TrackingCommandFilters::default()
        };

        assert_eq!(
            tracking_view_data_route("active", &[], &broad),
            TRACKING_LOADS_ROUTE
        );
        assert_eq!(
            tracking_view_data_route("active", &[], &valid),
            "/api/loadboard/loads?archive_scope=all&sort=updated_desc&limit=50&q=SB"
        );
    }

    #[test]
    fn tracking_command_permissions_gate_actions() {
        let none = tracking_command_permissions(&[]);
        assert!(!none.can_filter);
        assert!(!none.can_export);
        assert!(!none.can_create);
        assert!(!none.can_view_contact);
        assert!(!none.can_view_precise_location);

        let admin = tracking_command_permissions(&["search.admin".to_string()]);
        assert!(admin.can_filter);
        assert!(admin.can_export);
        assert!(admin.can_create);
        assert!(admin.can_view_contact);
        assert!(admin.can_view_precise_location);
    }

    #[test]
    fn tracking_custom_views_store_base_view_without_route_drift() {
        let custom =
            tracking_custom_view_from_label("Night Shift", "late_delivery").expect("custom view");
        assert_eq!(custom.id, "custom_night_shift");
        assert_eq!(custom.base_view_id, "late_delivery");

        let mut views = Vec::new();
        upsert_tracking_custom_view(&mut views, custom);
        assert_eq!(
            tracking_view_route("custom_night_shift", &views),
            "/api/loadboard/loads?tracking_state=late_delivery&archive_scope=all&sort=updated_desc&limit=50"
        );
    }

    #[test]
    fn tracking_storage_keys_are_user_scoped() {
        assert_eq!(
            tracking_selected_view_storage_key(Some("Ops@Saber.Test")),
            "sabertms.tracking.selected-view.ops@saber.test"
        );
        assert_eq!(
            tracking_custom_views_storage_key(None),
            "sabertms.tracking.custom-views.workspace"
        );
    }

    fn tracking_test_load() -> TrackingLoadRecord {
        tracking_test_load_with_id("1")
    }

    fn tracking_test_load_with_id(id: &str) -> TrackingLoadRecord {
        TrackingLoadRecord {
            id: id.to_string(),
            load_number: format!("L-{id}"),
            status: "covered".to_string(),
            customer: None,
            origin: None,
            destination: None,
            pickup_at: None,
            delivery_at: None,
            carrier: None,
            driver_contact: None,
            tracking: None,
            exception_state: None,
            owner: None,
            updated_at: "2026-05-27T12:00:00Z".to_string(),
            stloads_state: None,
            current_location: None,
            current_location_city: None,
            current_location_state: None,
            current_location_latitude: None,
            current_location_longitude: None,
            current_location_source: None,
            current_location_at: None,
            current_location_freshness: None,
            current_location_confidence: None,
            location_service_state: None,
            eta: None,
            eta_confidence: None,
            next_check_call_due: None,
            gps_status: None,
            temperature_status: None,
            last_updated_by: None,
            mode: None,
            equipment_requirements: None,
            route_timeline: Vec::new(),
            appointment_state: None,
            appointment_timezone: None,
            pickup_window_start: None,
            pickup_window_end: None,
            delivery_window_start: None,
            delivery_window_end: None,
            pickup_arrival_status: None,
            pickup_departure_status: None,
            delivery_arrival_status: None,
            delivery_departure_status: None,
            appointment_risk: None,
            missed_appointment_reason: None,
        }
    }
}
