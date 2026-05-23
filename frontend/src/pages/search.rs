use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_query_map};
use serde::{Deserialize, Serialize};
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct SearchResult {
    id: String,
    title: String,
    result_type: SearchResultType,
    status: String,
    reference: String,
    updated: String,
    summary: String,
    href: String,
    source: SearchResultSource,
    activity: SearchActivity,
    score: Option<f32>,
    matched_fields: Option<Vec<MatchedField>>,
    actions: Option<Vec<SearchAction>>,
}

#[derive(Clone, Debug, Deserialize)]
struct SearchActivity {
    last_touched_at: String,
    last_update_source: SearchResultSource,
    counts: Vec<SearchActivityCount>,
}

#[derive(Clone, Debug, Deserialize)]
struct SearchActivityCount {
    label: String,
    value: usize,
}

#[derive(Clone, Debug, Deserialize)]
struct SearchResponse {
    results: Vec<SearchResult>,
    next_cursor: Option<String>,
}

#[derive(Clone, Debug)]
struct SearchParams {
    query: String,
    scope: String,
    status: String,
    date_from: String,
    date_to: String,
    limit: String,
    cursor: String,
    sort: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SearchEmptyState {
    title: String,
    detail: String,
    actions: Vec<SearchEmptyAction>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SearchEmptyAction {
    label: String,
    href: Option<String>,
    kind: EmptyActionKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EmptyActionKind {
    FocusSearch,
    Retry,
    Navigate,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum SearchResultType {
    Load,
    Event,
    Customer,
    Carrier,
    Location,
    Contact,
    Document,
    Message,
    Invoice,
    Task,
    LoadboardPost,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum SearchResultSource {
    SaberTms,
    Stloads,
    Merged,
}

impl SearchResultSource {
    fn label(self) -> &'static str {
        match self {
            Self::SaberTms => "Saber TMS",
            Self::Stloads => "STLoads",
            Self::Merged => "Merged",
        }
    }
}

impl SearchResultType {
    fn label(self) -> &'static str {
        match self {
            Self::Load => "Load",
            Self::Event => "Event",
            Self::Customer => "Customer",
            Self::Carrier => "Carrier",
            Self::Location => "Location",
            Self::Contact => "Contact",
            Self::Document => "Document",
            Self::Message => "Message",
            Self::Invoice => "Invoice",
            Self::Task => "Task",
            Self::LoadboardPost => "Loadboard",
        }
    }
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct MatchedField {
    label: String,
    value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct HighlightSegment {
    text: String,
    matched: bool,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct SearchAction {
    label: String,
    href: String,
    method: String,
    permission: Option<String>,
    kind: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavedSearchViewsResponse {
    views: Vec<SavedSearchView>,
}

#[derive(Clone, Debug, Deserialize)]
struct SavedSearchView {
    id: String,
    name: String,
    query: String,
    scope: String,
    filters: serde_json::Value,
    sort: String,
    pinned: bool,
    is_default: bool,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Serialize)]
struct SavedSearchViewRequest {
    name: String,
    query: String,
    scope: String,
    filters: serde_json::Value,
    sort: String,
    pinned: bool,
    is_default: bool,
}

#[derive(Clone, Debug, Deserialize)]
struct SearchAlertsResponse {
    alerts: Vec<SearchAlert>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct SearchAlert {
    id: String,
    name: String,
    query: String,
    scope: String,
    filters: serde_json::Value,
    enabled: bool,
    last_checked_at: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Debug, Serialize)]
struct SearchAlertRequest {
    name: String,
    query: String,
    scope: String,
    filters: serde_json::Value,
    enabled: bool,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct SearchAlertTestResponse {
    alert_id: String,
    matched_count: usize,
    checked_at: String,
}

#[derive(Clone, Debug, Deserialize)]
struct RecentSearchesResponse {
    searches: Vec<RecentSearch>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct RecentSearch {
    id: String,
    query: String,
    scope: String,
    filters: serde_json::Value,
    sort: String,
    last_used_at: String,
    created_at: String,
}

#[derive(Clone, Debug, Serialize)]
struct RecentSearchRequest {
    query: String,
    scope: String,
    filters: serde_json::Value,
    sort: String,
}

#[component]
pub fn SearchPage() -> impl IntoView {
    let navigate = use_navigate();
    let query_map = use_query_map();
    let query = create_rw_signal(String::new());
    let scope = create_rw_signal("all".to_string());
    let status_filter = create_rw_signal(String::new());
    let date_from = create_rw_signal(String::new());
    let date_to = create_rw_signal(String::new());
    let limit = create_rw_signal("50".to_string());
    let cursor = create_rw_signal(String::new());
    let sort = create_rw_signal("updated_desc".to_string());
    let next_cursor = create_rw_signal(None::<String>);
    let results = create_rw_signal(Vec::<SearchResult>::new());
    let selected = create_rw_signal(None::<SearchResult>);
    let selected_index = create_rw_signal(None::<usize>);
    let inspector_open = create_rw_signal(true);
    let saved_views_open = create_rw_signal(false);
    let saved_views = create_rw_signal(Vec::<SavedSearchView>::new());
    let saved_views_loading = create_rw_signal(false);
    let saved_views_error = create_rw_signal(None::<String>);
    let saved_view_name = create_rw_signal(String::new());
    let alerts_open = create_rw_signal(false);
    let search_alerts = create_rw_signal(Vec::<SearchAlert>::new());
    let alerts_loading = create_rw_signal(false);
    let alerts_error = create_rw_signal(None::<String>);
    let alert_name = create_rw_signal(String::new());
    let recent_open = create_rw_signal(false);
    let recent_searches = create_rw_signal(Vec::<RecentSearch>::new());
    let recent_loading = create_rw_signal(false);
    let recent_error = create_rw_signal(None::<String>);
    let search_input = create_node_ref::<html::Input>();
    let is_loading = create_rw_signal(false);
    let error = create_rw_signal(None::<String>);
    let auth_navigate = navigate.clone();
    let saved_views_auth_navigate = navigate.clone();
    let alerts_auth_navigate = navigate.clone();
    let recent_auth_navigate = navigate.clone();
    let keyboard_navigate = navigate.clone();

    let load_saved_views = Rc::new(move || {
        saved_views_loading.set(true);
        saved_views_error.set(None);
        let auth_navigate = saved_views_auth_navigate.clone();

        spawn_local(async move {
            match Request::get("/api/search/views").send().await {
                Ok(response) if response.ok() => {
                    match response.json::<SavedSearchViewsResponse>().await {
                        Ok(response) => saved_views.set(response.views),
                        Err(error) => {
                            let _ = error;
                            saved_views_error.set(Some("Saved views unavailable".to_string()));
                        }
                    }
                }
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        saved_views_error.set(Some("Saved views unavailable".to_string()));
                    }
                }
                Err(error) => {
                    let _ = error;
                    saved_views_error.set(Some("Saved views unavailable".to_string()));
                }
            }

            saved_views_loading.set(false);
        });
    });

    let load_search_alerts = Rc::new(move || {
        alerts_loading.set(true);
        alerts_error.set(None);
        let auth_navigate = alerts_auth_navigate.clone();

        spawn_local(async move {
            match Request::get("/api/search/alerts").send().await {
                Ok(response) if response.ok() => {
                    match response.json::<SearchAlertsResponse>().await {
                        Ok(response) => search_alerts.set(response.alerts),
                        Err(error) => {
                            let _ = error;
                            alerts_error.set(Some("Alerts unavailable".to_string()));
                        }
                    }
                }
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        alerts_error.set(Some("Alerts unavailable".to_string()));
                    }
                }
                Err(error) => {
                    let _ = error;
                    alerts_error.set(Some("Alerts unavailable".to_string()));
                }
            }

            alerts_loading.set(false);
        });
    });

    let load_recent_searches = Rc::new(move || {
        recent_loading.set(true);
        recent_error.set(None);
        let auth_navigate = recent_auth_navigate.clone();

        spawn_local(async move {
            match Request::get("/api/search/recent").send().await {
                Ok(response) if response.ok() => {
                    match response.json::<RecentSearchesResponse>().await {
                        Ok(response) => recent_searches.set(response.searches),
                        Err(_) => recent_error.set(Some("Recent searches unavailable".to_string())),
                    }
                }
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        recent_error.set(Some("Recent searches unavailable".to_string()));
                    }
                }
                Err(_) => recent_error.set(Some("Recent searches unavailable".to_string())),
            }

            recent_loading.set(false);
        });
    });

    load_recent_searches();

    let load_recent_after_search = load_recent_searches.clone();
    let default_apply_navigate = navigate.clone();
    let default_applied = create_rw_signal(false);
    create_effect(move |_| {
        if default_applied.get_untracked() {
            return;
        }

        let query_values = query_map.get();
        if !should_apply_default_view_query(&query_values.to_query_string()) {
            default_applied.set(true);
            return;
        }

        if saved_views_loading.get() {
            return;
        }

        let Some(default_view) = saved_views.get().into_iter().find(|view| view.is_default) else {
            return;
        };

        default_applied.set(true);
        default_apply_navigate(
            &search_url(&params_from_saved_view(&default_view)),
            Default::default(),
        );
    });

    load_saved_views();

    let execute_search = Rc::new(move |params: SearchParams| {
        let has_filter = !params.status.trim().is_empty()
            || !params.date_from.trim().is_empty()
            || !params.date_to.trim().is_empty();
        if params.query.trim().chars().count() < 2 && !has_filter {
            results.set(Vec::new());
            selected.set(None);
            selected_index.set(None);
            next_cursor.set(None);
            error.set(None);
            return;
        }

        is_loading.set(true);
        error.set(None);
        let auth_navigate = auth_navigate.clone();
        let recent_reload = load_recent_after_search.clone();

        spawn_local(async move {
            let url = search_api_url(&params);
            let should_record_recent = params.cursor.trim().is_empty();

            match Request::get(&url).send().await {
                Ok(response) if response.ok() => match response.json::<SearchResponse>().await {
                    Ok(search_response) => {
                        selected_index.set((!search_response.results.is_empty()).then_some(0));
                        selected.set(search_response.results.first().cloned());
                        next_cursor.set(search_response.next_cursor);
                        results.set(search_response.results);
                        if should_record_recent {
                            record_recent_search(params.clone(), recent_reload.clone());
                        }
                    }
                    Err(parse_error) => {
                        let _ = parse_error;
                        error.set(Some("Search unavailable".to_string()));
                    }
                },
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        error.set(Some(search_error_message(status)));
                    }
                    results.set(Vec::new());
                    selected.set(None);
                    selected_index.set(None);
                    next_cursor.set(None);
                }
                Err(request_error) => {
                    let _ = request_error;
                    error.set(Some("Search unavailable".to_string()));
                    results.set(Vec::new());
                    selected.set(None);
                    selected_index.set(None);
                    next_cursor.set(None);
                }
            }

            is_loading.set(false);
        });
    });

    let execute_search_for_effect = execute_search.clone();
    create_effect(move |_| {
        let params = query_map.get();
        let next_query = params.get("q").cloned().unwrap_or_default();
        let next_scope = normalize_scope(params.get("scope").map(String::as_str));
        let next_status = params.get("status").cloned().unwrap_or_default();
        let next_date_from = params.get("date_from").cloned().unwrap_or_default();
        let next_date_to = params.get("date_to").cloned().unwrap_or_default();
        let next_limit = params
            .get("limit")
            .cloned()
            .unwrap_or_else(|| "50".to_string());
        let next_cursor = params.get("cursor").cloned().unwrap_or_default();
        let next_sort = normalize_sort(params.get("sort").map(String::as_str));

        if query.get_untracked() != next_query {
            query.set(next_query.clone());
        }

        if scope.get_untracked() != next_scope {
            scope.set(next_scope.clone());
        }

        status_filter.set(next_status.clone());
        date_from.set(next_date_from.clone());
        date_to.set(next_date_to.clone());
        limit.set(next_limit.clone());
        cursor.set(next_cursor.clone());
        sort.set(next_sort.clone());

        execute_search_for_effect(SearchParams {
            query: next_query,
            scope: next_scope,
            status: next_status,
            date_from: next_date_from,
            date_to: next_date_to,
            limit: next_limit,
            cursor: next_cursor,
            sort: next_sort,
        });
    });

    let submit_navigate = navigate.clone();
    let on_submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        cursor.set(String::new());
        submit_navigate(
            &search_url(&current_params(
                query,
                scope,
                status_filter,
                date_from,
                date_to,
                limit,
                cursor,
                sort,
            )),
            Default::default(),
        );
    };

    let button_navigate = navigate.clone();
    let select_navigate = navigate.clone();
    let all_navigate = navigate.clone();
    let loads_navigate = navigate.clone();
    let events_navigate = navigate.clone();
    let network_navigate = navigate.clone();
    let customers_navigate = navigate.clone();
    let carriers_navigate = navigate.clone();
    let locations_navigate = navigate.clone();
    let contacts_navigate = navigate.clone();
    let clear_navigate = navigate.clone();
    let load_more_base_navigate = navigate.clone();
    let saved_views_base_navigate = navigate.clone();
    let load_saved_views_for_toggle = load_saved_views.clone();
    let alerts_base_navigate = navigate.clone();
    let load_alerts_for_toggle = load_search_alerts.clone();
    let recent_base_navigate = navigate.clone();
    let load_recent_for_toggle = load_recent_searches.clone();
    let save_view_reload = load_saved_views.clone();
    let save_view = move |_| {
        let params = current_params(
            query,
            scope,
            status_filter,
            date_from,
            date_to,
            limit,
            cursor,
            sort,
        );
        let request = saved_view_request(saved_view_name.get_untracked(), &params);
        let save_view_reload = save_view_reload.clone();

        saved_views_loading.set(true);
        saved_views_error.set(None);
        spawn_local(async move {
            let body = serde_json::to_string(&request).unwrap_or_default();
            match Request::post("/api/search/views")
                .header("Content-Type", "application/json")
                .body(body)
                .expect("valid saved view request")
                .send()
                .await
            {
                Ok(response) if response.ok() => {
                    saved_view_name.set(String::new());
                    save_view_reload();
                }
                Ok(_) | Err(_) => {
                    saved_views_loading.set(false);
                    saved_views_error.set(Some("Save failed".to_string()));
                }
            }
        });
    };
    let save_alert_reload = load_search_alerts.clone();
    let save_alert = move |_| {
        let params = current_params(
            query,
            scope,
            status_filter,
            date_from,
            date_to,
            limit,
            cursor,
            sort,
        );
        let request = search_alert_request(alert_name.get_untracked(), true, &params);
        let save_alert_reload = save_alert_reload.clone();

        alerts_loading.set(true);
        alerts_error.set(None);
        spawn_local(async move {
            let body = serde_json::to_string(&request).unwrap_or_default();
            match Request::post("/api/search/alerts")
                .header("Content-Type", "application/json")
                .body(body)
                .expect("valid search alert request")
                .send()
                .await
            {
                Ok(response) if response.ok() => {
                    alert_name.set(String::new());
                    save_alert_reload();
                }
                Ok(_) | Err(_) => {
                    alerts_loading.set(false);
                    alerts_error.set(Some("Save failed".to_string()));
                }
            }
        });
    };

    view! {
        <section
            class="feature-page search-page"
            tabindex="0"
            on:keydown=move |event| {
                match event.key().as_str() {
                    "/" => {
                        event.prevent_default();
                        if let Some(input) = search_input.get() {
                            let _ = input.focus();
                        }
                    }
                    "Escape" => {
                        selected.set(None);
                        selected_index.set(None);
                    }
                    "ArrowDown" => {
                        event.prevent_default();
                        let next = next_selection(selected_index.get_untracked(), results.get_untracked().len(), 1);
                        selected_index.set(next);
                        selected.set(next.and_then(|index| results.get_untracked().get(index).cloned()));
                    }
                    "ArrowUp" => {
                        event.prevent_default();
                        let next = next_selection(selected_index.get_untracked(), results.get_untracked().len(), -1);
                        selected_index.set(next);
                        selected.set(next.and_then(|index| results.get_untracked().get(index).cloned()));
                    }
                    "Enter" => {
                        if let Some(item) = selected.get_untracked() {
                            keyboard_navigate(&item.href, Default::default());
                        }
                    }
                    _ => {}
                }
            }
        >
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"Search"</h1>
                </div>
                <button class="primary-action" type="button" on:click=move |_| {
                    cursor.set(String::new());
                    button_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                }>
                    {move || if is_loading.get() { "Searching" } else { "Search" }}
                </button>
            </header>

            <form class="search-console" aria-label="Search records" on:submit=on_submit>
                <label>
                    <span>"Query"</span>
                    <input
                        node_ref=search_input
                        type="search"
                        placeholder="Load, customer, carrier, location, contact"
                        prop:value=move || query.get()
                        on:input=move |event| query.set(event_target_value(&event))
                    />
                </label>
                <label>
                    <span>"Scope"</span>
                    <select
                        prop:value=move || scope.get()
                        on:change=move |event| {
                            scope.set(normalize_scope(Some(&event_target_value(&event))));
                            cursor.set(String::new());
                            select_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        }
                    >
                        <option value="all">"All indexed records"</option>
                        <option value="loads">"Loads"</option>
                        <option value="events">"Events / audit"</option>
                        <option value="network">"Network"</option>
                        <option value="customers">"Customers"</option>
                        <option value="carriers">"Carriers"</option>
                        <option value="locations">"Locations"</option>
                        <option value="contacts">"Contacts"</option>
                        <option value="documents">"Documents"</option>
                        <option value="messages">"Messages"</option>
                        <option value="invoices">"Invoices"</option>
                        <option value="tasks">"Tasks"</option>
                        <option value="loadboard">"Loadboard"</option>
                    </select>
                </label>
                <label>
                    <span>"Status"</span>
                    <input
                        type="search"
                        placeholder="Status"
                        prop:value=move || status_filter.get()
                        on:input=move |event| status_filter.set(event_target_value(&event))
                    />
                </label>
                <label>
                    <span>"From"</span>
                    <input type="date" prop:value=move || date_from.get() on:input=move |event| date_from.set(event_target_value(&event))/>
                </label>
                <label>
                    <span>"To"</span>
                    <input type="date" prop:value=move || date_to.get() on:input=move |event| date_to.set(event_target_value(&event))/>
                </label>
                <label>
                    <span>"Limit"</span>
                    <input type="number" min="1" max="100" prop:value=move || limit.get() on:input=move |event| limit.set(event_target_value(&event))/>
                </label>
                <label>
                    <span>"Sort"</span>
                    <select prop:value=move || sort.get() on:change=move |event| sort.set(normalize_sort(Some(&event_target_value(&event))))>
                        <option value="updated_desc">"Newest"</option>
                        <option value="updated_asc">"Oldest"</option>
                        <option value="relevance">"Relevance"</option>
                        <option value="status">"Status"</option>
                    </select>
                </label>
            </form>

            <section class="feature-layout" class:inspector-closed=move || !inspector_open.get()>
                <section class="work-area">
                    <nav class="queue-tabs" aria-label="Search scopes">
                        <button class:active=move || scope.get() == "all" on:click=move |_| {
                            scope.set("all".into());
                            cursor.set(String::new());
                            all_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        }>"All"</button>
                        <button class:active=move || scope.get() == "loads" on:click=move |_| {
                            scope.set("loads".into());
                            cursor.set(String::new());
                            loads_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        }>"Loads"</button>
                        <button class:active=move || scope.get() == "events" on:click=move |_| {
                            scope.set("events".into());
                            cursor.set(String::new());
                            events_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        }>"Events"</button>
                        <button class:active=move || scope.get() == "network" on:click=move |_| {
                            scope.set("network".into());
                            cursor.set(String::new());
                            network_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        }>"Network"</button>
                        <button class:active=move || scope.get() == "customers" on:click=move |_| {
                            scope.set("customers".into());
                            cursor.set(String::new());
                            customers_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        }>"Customers"</button>
                        <button class:active=move || scope.get() == "carriers" on:click=move |_| {
                            scope.set("carriers".into());
                            cursor.set(String::new());
                            carriers_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        }>"Carriers"</button>
                        <button class:active=move || scope.get() == "locations" on:click=move |_| {
                            scope.set("locations".into());
                            cursor.set(String::new());
                            locations_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        }>"Locations"</button>
                        <button class:active=move || scope.get() == "contacts" on:click=move |_| {
                            scope.set("contacts".into());
                            cursor.set(String::new());
                            contacts_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                        }>"Contacts"</button>
                    </nav>
                    <div class="grid-header">
                        <h2 aria-live="polite" aria-atomic="true">{move || format!("{} results", results.get().len())}</h2>
                        <div class="grid-tools">
                            <span class="filter-count">
                                {move || format!("{} filters", active_filter_count(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)))}
                            </span>
                            <button
                                type="button"
                                aria-expanded=move || aria_expanded(inspector_open.get())
                                aria-controls="search-inspector"
                                on:click=move |_| inspector_open.update(|open| *open = !*open)
                            >
                                {move || if inspector_open.get() { "Hide Inspector" } else { "Show Inspector" }}
                            </button>
                            <button
                                type="button"
                                aria-expanded=move || aria_expanded(saved_views_open.get())
                                aria-controls="saved-search-views"
                                on:click=move |_| {
                                    saved_views_open.update(|open| *open = !*open);
                                    if saved_views_open.get_untracked() {
                                        alerts_open.set(false);
                                        recent_open.set(false);
                                        load_saved_views_for_toggle();
                                    }
                                }
                            >
                                "Saved Views"
                            </button>
                            <button
                                type="button"
                                aria-expanded=move || aria_expanded(recent_open.get())
                                aria-controls="recent-searches-panel"
                                on:click=move |_| {
                                    recent_open.update(|open| *open = !*open);
                                    if recent_open.get_untracked() {
                                        saved_views_open.set(false);
                                        alerts_open.set(false);
                                        load_recent_for_toggle();
                                    }
                                }
                            >
                                "Recent"
                            </button>
                            <button
                                type="button"
                                aria-expanded=move || aria_expanded(alerts_open.get())
                                aria-controls="search-alerts-panel"
                                on:click=move |_| {
                                    alerts_open.update(|open| *open = !*open);
                                    if alerts_open.get_untracked() {
                                        saved_views_open.set(false);
                                        recent_open.set(false);
                                        load_alerts_for_toggle();
                                    }
                                }
                            >
                                "Alerts"
                            </button>
                            <a class="table-link" href=move || search_export_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort))>
                                "Export"
                            </a>
                            <button type="button" on:click=move |_| {
                                query.set(String::new());
                                status_filter.set(String::new());
                                date_from.set(String::new());
                                date_to.set(String::new());
                                cursor.set(String::new());
                                next_cursor.set(None);
                                results.set(Vec::new());
                                selected.set(None);
                                selected_index.set(None);
                                error.set(None);
                                clear_navigate("/search", Default::default());
                            }>"Clear"</button>
                        </div>
                    </div>
                    {move || error.get().filter(|_| !results.get().is_empty()).map(|message| view! {
                        <div class="search-alert">{message}</div>
                    })}
                    <div class="table-wrap">
                        <table>
                            <thead>
                                <tr>
                                    <th>"Result"</th>
                                    <th>"Type"</th>
                                    <th>"Source"</th>
                                    <th>"Status"</th>
                                    <th>"Reference"</th>
                                    <th>"Updated"</th>
                                    <th>"Open"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    let current = current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort);
                                    let empty_state = search_empty_state(
                                        &current,
                                        is_loading.get(),
                                        error.get().as_deref(),
                                        results.get().len(),
                                    );

                                    if let Some(state) = empty_state {
                                        let focus_search = search_input;
                                        let retry_search = execute_search.clone();
                                        let retry_params = current.clone();
                                        view! {
                                            <tr>
                                                <td colspan="7" class="empty-row">
                                                    <div class="search-empty-state">
                                                        <strong>{state.title}</strong>
                                                        <span>{state.detail}</span>
                                                        <div class="search-empty-actions">
                                                            {state.actions.into_iter().map(|action| {
                                                                match action.kind {
                                                                    EmptyActionKind::FocusSearch => view! {
                                                                        <button
                                                                            type="button"
                                                                            class="empty-action primary"
                                                                            on:click=move |_| {
                                                                                if let Some(input) = focus_search.get() {
                                                                                    let _ = input.focus();
                                                                                }
                                                                            }
                                                                        >
                                                                            {action.label}
                                                                        </button>
                                                                    }.into_view(),
                                                                    EmptyActionKind::Retry => {
                                                                        let retry = retry_search.clone();
                                                                        let params = retry_params.clone();
                                                                        view! {
                                                                            <button
                                                                                type="button"
                                                                                class="empty-action primary"
                                                                                on:click=move |_| retry(params.clone())
                                                                            >
                                                                                {action.label}
                                                                            </button>
                                                                        }.into_view()
                                                                    }
                                                                    EmptyActionKind::Navigate => view! {
                                                                        <a class="empty-action" href=action.href.unwrap_or_else(|| "/search".to_string())>
                                                                            {action.label}
                                                                        </a>
                                                                    }.into_view(),
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                    </div>
                                                </td>
                                            </tr>
                                        }.into_view()
                                    } else {
                                        results.get().into_iter().enumerate().map(|(index, result)| {
                                            let row_result = result.clone();
                                            let active_row_id = row_result.id.clone();
                                            let selected_row_id = row_result.id.clone();
                                            let focus_row_id = row_result.id.clone();
                                            let focus_result = result.clone();
                                            let click_result = result.clone();
                                            view! {
                                                <tr
                                                    class:active-row=move || selected.get().as_ref().map(|item| item.id.as_str()) == Some(active_row_id.as_str())
                                                    tabindex=move || result_row_tabindex(selected.get().as_ref().map(|item| item.id.as_str()) == Some(focus_row_id.as_str()))
                                                    aria-selected=move || aria_expanded(selected.get().as_ref().map(|item| item.id.as_str()) == Some(selected_row_id.as_str()))
                                                    on:focus=move |_| {
                                                        selected_index.set(Some(index));
                                                        selected.set(Some(focus_result.clone()));
                                                    }
                                                >
                                                    <td data-label="Result">
                                                        <button class="link-button" type="button" on:click=move |_| {
                                                            selected_index.set(Some(index));
                                                            selected.set(Some(click_result.clone()));
                                                        }>
                                                            <HighlightedText text=row_result.title.clone() term=query.get()/>
                                                        </button>
                                                        <div class="matched-preview">
                                                            {matched_field_preview(row_result.matched_fields.clone()).into_iter().take(2).map(|(label, value)| view! {
                                                                <span><b>{label}</b>{": "}<HighlightedText text=value term=query.get()/></span>
                                                            }).collect_view()}
                                                        </div>
                                                    </td>
                                                    <td data-label="Type">{row_result.result_type.label()}</td>
                                                    <td data-label="Source">{row_result.source.label()}</td>
                                                    <td data-label="Status"><span class="status-chip">{row_result.status.clone()}</span></td>
                                                    <td data-label="Reference">{row_result.reference.clone()}</td>
                                                    <td data-label="Updated">{compact_date(&row_result.updated)}</td>
                                                    <td data-label="Open"><a class="table-link" href=row_result.href.clone()>"Open"</a></td>
                                                </tr>
                                            }
                                        }).collect_view().into_view()
                                    }
                                }}
                            </tbody>
                        </table>
                    </div>
                    {move || next_cursor.get().map(|next| {
                        let load_more_navigate = load_more_base_navigate.clone();
                        view! {
                            <div class="grid-tools search-pagination">
                                <button type="button" on:click=move |_| {
                                    cursor.set(next.clone());
                                    load_more_navigate(&search_url(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)), Default::default());
                                }>"Next Page"</button>
                            </div>
                        }
                    })}
                </section>

                <aside
                    id="search-inspector"
                    class="inspector"
                    aria-label="Search result inspector"
                    aria-hidden=move || aria_hidden(inspector_open.get())
                >
                    <div class="inspector-header">
                        <p class="eyebrow">"Inspector"</p>
                        <h2>{move || selected.get().map(|item| item.title).unwrap_or_else(|| "No selection".into())}</h2>
                    </div>
                    <dl class="inspector-list">
                        <div><dt>"Type"</dt><dd>{move || selected.get().map(|item| item.result_type.label().to_string()).unwrap_or_else(|| "-".into())}</dd></div>
                        <div><dt>"Source"</dt><dd>{move || selected.get().map(|item| item.source.label().to_string()).unwrap_or_else(|| "-".into())}</dd></div>
                        <div><dt>"Status"</dt><dd>{move || selected.get().map(|item| item.status).unwrap_or_else(|| "-".into())}</dd></div>
                        <div><dt>"Reference"</dt><dd>{move || selected.get().map(|item| item.reference).unwrap_or_else(|| "-".into())}</dd></div>
                        <div><dt>"Updated"</dt><dd>{move || selected.get().map(|item| compact_date(&item.updated)).unwrap_or_else(|| "-".into())}</dd></div>
                        <div><dt>"Touched"</dt><dd>{move || selected.get().map(|item| compact_date(&item.activity.last_touched_at)).unwrap_or_else(|| "-".into())}</dd></div>
                        <div><dt>"Updated By"</dt><dd>{move || selected.get().map(|item| item.activity.last_update_source.label().to_string()).unwrap_or_else(|| "-".into())}</dd></div>
                        <div><dt>"Related"</dt><dd>{move || selected.get().map(|item| activity_counts_label(&item.activity)).unwrap_or_else(|| "-".into())}</dd></div>
                        <div><dt>"Summary"</dt><dd>{move || selected.get().map(|item| view! { <HighlightedText text=item.summary term=query.get()/> }.into_view()).unwrap_or_else(|| view! { "-" }.into_view())}</dd></div>
                    </dl>
                    {move || selected.get().and_then(|item| item.matched_fields).map(|fields| view! {
                        <section class="matched-fields">
                            {fields.into_iter().map(|field| view! {
                                <div>
                                    <strong>{field.label}</strong>
                                    <span><HighlightedText text=field.value term=query.get()/></span>
                                </div>
                            }).collect_view()}
                        </section>
                    })}
                    {move || selected.get().and_then(|item| item.actions).map(|actions| view! {
                        <div class="inspector-actions">
                            {actions.into_iter().map(|action| view! {
                                <a class=format!("inspector-action {}", action.kind) href=action.href>
                                    {action.label}
                                </a>
                            }).collect_view()}
                        </div>
                    })}
                </aside>

                <aside
                    id="saved-search-views"
                    class="saved-views-panel"
                    class:open=move || saved_views_open.get()
                    aria-label="Saved search views"
                    aria-hidden=move || aria_hidden(saved_views_open.get())
                >
                    <div class="inspector-header">
                        <p class="eyebrow">"Saved Views"</p>
                        <button type="button" on:click=move |_| saved_views_open.set(false)>"Hide"</button>
                    </div>
                    <div class="saved-view-form">
                        <input
                            type="text"
                            placeholder="View name"
                            prop:value=move || saved_view_name.get()
                            on:input=move |event| saved_view_name.set(event_target_value(&event))
                        />
                        <button type="button" class="primary-action" on:click=save_view>"Save View"</button>
                    </div>
                    {move || saved_views_error.get().map(|message| view! {
                        <div class="search-alert">{message}</div>
                    })}
                    <div class="saved-view-list">
                        {move || {
                            if saved_views_loading.get() && saved_views.get().is_empty() {
                                view! { <div class="preview-message">"Loading"</div> }.into_view()
                            } else if saved_views.get().is_empty() {
                                view! { <div class="preview-message">"No saved views"</div> }.into_view()
                            } else {
                                saved_views.get().into_iter().map(|view_record| {
                                    let apply_navigate = saved_views_base_navigate.clone();
                                    let rename_reload = load_saved_views.clone();
                                    let pin_reload = load_saved_views.clone();
                                    let default_reload = load_saved_views.clone();
                                    let delete_reload = load_saved_views.clone();
                                    let apply_view = view_record.clone();
                                    let rename_view = view_record.clone();
                                    let pin_view = view_record.clone();
                                    let default_view = view_record.clone();
                                    let delete_view = view_record.clone();
                                    view! {
                                        <article class="saved-view-item">
                                            <div>
                                                <strong>{view_record.name.clone()}</strong>
                                                <span>{saved_view_summary(&view_record)}</span>
                                            </div>
                                            <div class="saved-view-actions">
                                                <button type="button" on:click=move |_| {
                                                    apply_navigate(&search_url(&params_from_saved_view(&apply_view)), Default::default());
                                                    saved_views_open.set(false);
                                                }>"Apply View"</button>
                                                <button type="button" on:click=move |_| {
                                                    let request = saved_view_request_for_state(&pin_view, !pin_view.pinned, pin_view.is_default);
                                                    let view_id = pin_view.id.clone();
                                                    let update_reload = pin_reload.clone();
                                                    saved_views_loading.set(true);
                                                    saved_views_error.set(None);
                                                    spawn_local(async move {
                                                        let body = serde_json::to_string(&request).unwrap_or_default();
                                                        match Request::put(&format!("/api/search/views/{}", view_id))
                                                            .header("Content-Type", "application/json")
                                                            .body(body)
                                                            .expect("valid saved view request")
                                                            .send()
                                                            .await
                                                        {
                                                            Ok(response) if response.ok() => update_reload(),
                                                            Ok(_) | Err(_) => {
                                                                saved_views_loading.set(false);
                                                                saved_views_error.set(Some("Update failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>{if view_record.pinned { "Unpin" } else { "Pin" }}</button>
                                                <button type="button" on:click=move |_| {
                                                    let request = saved_view_request_for_state(&default_view, default_view.pinned, !default_view.is_default);
                                                    let view_id = default_view.id.clone();
                                                    let update_reload = default_reload.clone();
                                                    saved_views_loading.set(true);
                                                    saved_views_error.set(None);
                                                    spawn_local(async move {
                                                        let body = serde_json::to_string(&request).unwrap_or_default();
                                                        match Request::put(&format!("/api/search/views/{}", view_id))
                                                            .header("Content-Type", "application/json")
                                                            .body(body)
                                                            .expect("valid saved view request")
                                                            .send()
                                                            .await
                                                        {
                                                            Ok(response) if response.ok() => update_reload(),
                                                            Ok(_) | Err(_) => {
                                                                saved_views_loading.set(false);
                                                                saved_views_error.set(Some("Update failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>{if view_record.is_default { "Clear Default" } else { "Default" }}</button>
                                                <button type="button" on:click=move |_| {
                                                    let name = saved_view_name.get_untracked();
                                                    let request = saved_view_request_for_view(&rename_view, name);
                                                    let view_id = rename_view.id.clone();
                                                    let update_reload = rename_reload.clone();
                                                    saved_views_loading.set(true);
                                                    saved_views_error.set(None);
                                                    spawn_local(async move {
                                                        let body = serde_json::to_string(&request).unwrap_or_default();
                                                        match Request::put(&format!("/api/search/views/{}", view_id))
                                                            .header("Content-Type", "application/json")
                                                            .body(body)
                                                            .expect("valid saved view request")
                                                            .send()
                                                            .await
                                                        {
                                                            Ok(response) if response.ok() => {
                                                                saved_view_name.set(String::new());
                                                                update_reload();
                                                            }
                                                            Ok(_) | Err(_) => {
                                                                saved_views_loading.set(false);
                                                                saved_views_error.set(Some("Rename failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>"Rename View"</button>
                                                <button type="button" on:click=move |_| {
                                                    saved_views_loading.set(true);
                                                    saved_views_error.set(None);
                                                    let view_id = delete_view.id.clone();
                                                    let delete_reload = delete_reload.clone();
                                                    spawn_local(async move {
                                                        match Request::delete(&format!("/api/search/views/{}", view_id)).send().await {
                                                            Ok(response) if response.ok() || response.status() == 204 => delete_reload(),
                                                            Ok(_) | Err(_) => {
                                                                saved_views_loading.set(false);
                                                                saved_views_error.set(Some("Delete failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>"Delete View"</button>
                                            </div>
                                        </article>
                                    }
                                }).collect_view().into_view()
                            }
                        }}
                    </div>
                </aside>

                <aside
                    id="recent-searches-panel"
                    class="saved-views-panel"
                    class:open=move || recent_open.get()
                    aria-label="Recent searches"
                    aria-hidden=move || aria_hidden(recent_open.get())
                >
                    <div class="inspector-header">
                        <p class="eyebrow">"Recent"</p>
                        <button type="button" on:click=move |_| recent_open.set(false)>"Hide"</button>
                    </div>
                    {move || recent_error.get().map(|message| view! {
                        <div class="search-alert">{message}</div>
                    })}
                    <div class="saved-view-list">
                        {move || {
                            if recent_loading.get() && recent_searches.get().is_empty() {
                                view! { <div class="preview-message">"Loading"</div> }.into_view()
                            } else if recent_searches.get().is_empty() {
                                view! { <div class="preview-message">"No recent searches"</div> }.into_view()
                            } else {
                                recent_searches.get().into_iter().map(|recent| {
                                    let apply_navigate = recent_base_navigate.clone();
                                    let delete_reload = load_recent_searches.clone();
                                    let apply_recent = recent.clone();
                                    let delete_recent = recent.clone();
                                    view! {
                                        <article class="saved-view-item">
                                            <div>
                                                <strong>{recent_search_title(&recent)}</strong>
                                                <span>{recent_search_summary(&recent)}</span>
                                            </div>
                                            <div class="saved-view-actions">
                                                <button type="button" on:click=move |_| {
                                                    apply_navigate(&search_url(&params_from_recent_search(&apply_recent)), Default::default());
                                                    recent_open.set(false);
                                                }>"Run"</button>
                                                <button type="button" on:click=move |_| {
                                                    let recent_id = delete_recent.id.clone();
                                                    let delete_reload = delete_reload.clone();
                                                    recent_loading.set(true);
                                                    recent_error.set(None);
                                                    spawn_local(async move {
                                                        match Request::delete(&format!("/api/search/recent/{}", recent_id)).send().await {
                                                            Ok(response) if response.ok() || response.status() == 204 => delete_reload(),
                                                            Ok(_) | Err(_) => {
                                                                recent_loading.set(false);
                                                                recent_error.set(Some("Delete failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>"Delete"</button>
                                            </div>
                                        </article>
                                    }
                                }).collect_view().into_view()
                            }
                        }}
                    </div>
                </aside>

                <aside
                    id="search-alerts-panel"
                    class="saved-views-panel"
                    class:open=move || alerts_open.get()
                    aria-label="Search alerts"
                    aria-hidden=move || aria_hidden(alerts_open.get())
                >
                    <div class="inspector-header">
                        <p class="eyebrow">"Alerts"</p>
                        <button type="button" on:click=move |_| alerts_open.set(false)>"Hide"</button>
                    </div>
                    <div class="saved-view-form">
                        <input
                            type="text"
                            placeholder="Alert name"
                            prop:value=move || alert_name.get()
                            on:input=move |event| alert_name.set(event_target_value(&event))
                        />
                        <button type="button" class="primary-action" on:click=save_alert>"Create Alert"</button>
                    </div>
                    {move || alerts_error.get().map(|message| view! {
                        <div class="search-alert">{message}</div>
                    })}
                    <div class="saved-view-list">
                        {move || {
                            if alerts_loading.get() && search_alerts.get().is_empty() {
                                view! { <div class="preview-message">"Loading"</div> }.into_view()
                            } else if search_alerts.get().is_empty() {
                                view! { <div class="preview-message">"No alerts"</div> }.into_view()
                            } else {
                                search_alerts.get().into_iter().map(|alert_record| {
                                    let apply_navigate = alerts_base_navigate.clone();
                                    let update_reload = load_search_alerts.clone();
                                    let toggle_reload = load_search_alerts.clone();
                                    let delete_reload = load_search_alerts.clone();
                                    let test_reload = load_search_alerts.clone();
                                    let apply_alert = alert_record.clone();
                                    let rename_alert = alert_record.clone();
                                    let toggle_alert = alert_record.clone();
                                    let delete_alert = alert_record.clone();
                                    let test_alert_record = alert_record.clone();
                                    view! {
                                        <article class="saved-view-item">
                                            <div>
                                                <strong>{alert_record.name.clone()}</strong>
                                                <span>{search_alert_summary(&alert_record)}</span>
                                            </div>
                                            <div class="saved-view-actions">
                                                <button type="button" on:click=move |_| {
                                                    apply_navigate(&search_url(&params_from_search_alert(&apply_alert)), Default::default());
                                                    alerts_open.set(false);
                                                }>"Apply"</button>
                                                <button type="button" on:click=move |_| {
                                                    let request = search_alert_request_for_alert(
                                                        &toggle_alert,
                                                        String::new(),
                                                        !toggle_alert.enabled,
                                                    );
                                                    let alert_id = toggle_alert.id.clone();
                                                    let toggle_reload = toggle_reload.clone();
                                                    alerts_loading.set(true);
                                                    alerts_error.set(None);
                                                    spawn_local(async move {
                                                        let body = serde_json::to_string(&request).unwrap_or_default();
                                                        match Request::put(&format!("/api/search/alerts/{}", alert_id))
                                                            .header("Content-Type", "application/json")
                                                            .body(body)
                                                            .expect("valid search alert request")
                                                            .send()
                                                            .await
                                                        {
                                                            Ok(response) if response.ok() => toggle_reload(),
                                                            Ok(_) | Err(_) => {
                                                                alerts_loading.set(false);
                                                                alerts_error.set(Some("Update failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>{if alert_record.enabled { "Disable" } else { "Enable" }}</button>
                                                <button type="button" on:click=move |_| {
                                                    let name = alert_name.get_untracked();
                                                    let request = search_alert_request_for_alert(&rename_alert, name, rename_alert.enabled);
                                                    let alert_id = rename_alert.id.clone();
                                                    let update_reload = update_reload.clone();
                                                    alerts_loading.set(true);
                                                    alerts_error.set(None);
                                                    spawn_local(async move {
                                                        let body = serde_json::to_string(&request).unwrap_or_default();
                                                        match Request::put(&format!("/api/search/alerts/{}", alert_id))
                                                            .header("Content-Type", "application/json")
                                                            .body(body)
                                                            .expect("valid search alert request")
                                                            .send()
                                                            .await
                                                        {
                                                            Ok(response) if response.ok() => {
                                                                alert_name.set(String::new());
                                                                update_reload();
                                                            }
                                                            Ok(_) | Err(_) => {
                                                                alerts_loading.set(false);
                                                                alerts_error.set(Some("Rename failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>"Rename"</button>
                                                <button type="button" on:click=move |_| {
                                                    let alert_id = test_alert_record.id.clone();
                                                    let test_reload = test_reload.clone();
                                                    alerts_loading.set(true);
                                                    alerts_error.set(None);
                                                    spawn_local(async move {
                                                        match Request::post(&format!("/api/search/alerts/{}/test", alert_id)).send().await {
                                                            Ok(response) if response.ok() => {
                                                                match response.json::<SearchAlertTestResponse>().await {
                                                                    Ok(test_response) => {
                                                                        alerts_error.set(Some(format!("Test matched {} records", test_response.matched_count)));
                                                                        test_reload();
                                                                    }
                                                                    Err(_) => {
                                                                        alerts_loading.set(false);
                                                                        alerts_error.set(Some("Test failed".to_string()));
                                                                    }
                                                                }
                                                            }
                                                            Ok(_) | Err(_) => {
                                                                alerts_loading.set(false);
                                                                alerts_error.set(Some("Test failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>"Test"</button>
                                                <button type="button" on:click=move |_| {
                                                    let alert_id = delete_alert.id.clone();
                                                    let delete_reload = delete_reload.clone();
                                                    alerts_loading.set(true);
                                                    alerts_error.set(None);
                                                    spawn_local(async move {
                                                        match Request::delete(&format!("/api/search/alerts/{}", alert_id)).send().await {
                                                            Ok(response) if response.ok() || response.status() == 204 => delete_reload(),
                                                            Ok(_) | Err(_) => {
                                                                alerts_loading.set(false);
                                                                alerts_error.set(Some("Delete failed".to_string()));
                                                            }
                                                        }
                                                    });
                                                }>"Delete"</button>
                                            </div>
                                        </article>
                                    }
                                }).collect_view().into_view()
                            }
                        }}
                    </div>
                </aside>
            </section>
        </section>
    }
}

#[component]
fn HighlightedText(text: String, term: String) -> impl IntoView {
    view! {
        <span class="highlighted-text">
            {highlight_segments(&text, &term).into_iter().map(|segment| view! {
                <span class:match-hit=segment.matched>{segment.text}</span>
            }).collect_view()}
        </span>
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

fn matched_field_preview(fields: Option<Vec<MatchedField>>) -> Vec<(String, String)> {
    fields
        .unwrap_or_default()
        .into_iter()
        .filter(|field| !field.label.trim().is_empty() && !field.value.trim().is_empty())
        .map(|field| (field.label, field.value))
        .collect()
}

fn activity_counts_label(activity: &SearchActivity) -> String {
    let values = activity
        .counts
        .iter()
        .filter(|count| count.value > 0 && !count.label.trim().is_empty())
        .map(|count| format!("{} {}", count.value, count.label.trim()))
        .collect::<Vec<_>>();

    if values.is_empty() {
        "-".to_string()
    } else {
        values.join(" | ")
    }
}

fn result_row_tabindex(active: bool) -> &'static str {
    if active {
        "0"
    } else {
        "-1"
    }
}

fn aria_expanded(open: bool) -> &'static str {
    if open {
        "true"
    } else {
        "false"
    }
}

fn aria_hidden(open: bool) -> &'static str {
    if open {
        "false"
    } else {
        "true"
    }
}

fn highlight_segments(text: &str, term: &str) -> Vec<HighlightSegment> {
    let term = term.trim();
    if term.is_empty() {
        return vec![HighlightSegment {
            text: escape_text(text),
            matched: false,
        }];
    }

    let lower_text = text.to_ascii_lowercase();
    let lower_term = term.to_ascii_lowercase();
    let mut segments = Vec::new();
    let mut cursor = 0;

    while let Some(relative_match) = lower_text[cursor..].find(&lower_term) {
        let start = cursor + relative_match;
        let end = start + lower_term.len();

        if start > cursor {
            segments.push(HighlightSegment {
                text: escape_text(&text[cursor..start]),
                matched: false,
            });
        }

        segments.push(HighlightSegment {
            text: escape_text(&text[start..end]),
            matched: true,
        });
        cursor = end;
    }

    if cursor < text.len() {
        segments.push(HighlightSegment {
            text: escape_text(&text[cursor..]),
            matched: false,
        });
    }

    if segments.is_empty() {
        segments.push(HighlightSegment {
            text: escape_text(text),
            matched: false,
        });
    }

    segments
}

fn escape_text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn normalize_scope(raw: Option<&str>) -> String {
    match raw.unwrap_or_default().trim() {
        "loads" => "loads".to_string(),
        "events" => "events".to_string(),
        "network" => "network".to_string(),
        "customers" => "customers".to_string(),
        "carriers" => "carriers".to_string(),
        "locations" => "locations".to_string(),
        "contacts" | "contact-log" => "contacts".to_string(),
        "documents" => "documents".to_string(),
        "messages" => "messages".to_string(),
        "invoices" => "invoices".to_string(),
        "tasks" => "tasks".to_string(),
        "loadboard" | "load-boards" => "loadboard".to_string(),
        _ => "all".to_string(),
    }
}

fn normalize_sort(raw: Option<&str>) -> String {
    match raw.unwrap_or_default().trim() {
        "updated_asc" => "updated_asc".to_string(),
        "relevance" => "relevance".to_string(),
        "status" => "status".to_string(),
        _ => "updated_desc".to_string(),
    }
}

fn current_params(
    query: RwSignal<String>,
    scope: RwSignal<String>,
    status: RwSignal<String>,
    date_from: RwSignal<String>,
    date_to: RwSignal<String>,
    limit: RwSignal<String>,
    cursor: RwSignal<String>,
    sort: RwSignal<String>,
) -> SearchParams {
    SearchParams {
        query: query.get_untracked(),
        scope: scope.get_untracked(),
        status: status.get_untracked(),
        date_from: date_from.get_untracked(),
        date_to: date_to.get_untracked(),
        limit: limit.get_untracked(),
        cursor: cursor.get_untracked(),
        sort: sort.get_untracked(),
    }
}

fn search_api_url(params: &SearchParams) -> String {
    let path = search_url(params);
    path.replacen("/search", "/api/search", 1)
}

fn search_export_url(params: &SearchParams) -> String {
    let mut params = params.clone();
    params.cursor.clear();
    search_url(&params).replacen("/search", "/api/search/export", 1)
}

fn search_error_message(status: u16) -> String {
    if status == 429 {
        "Search temporarily limited".to_string()
    } else if status == 503 {
        "STLoads unavailable".to_string()
    } else {
        "Search unavailable".to_string()
    }
}

fn search_empty_state(
    params: &SearchParams,
    is_loading: bool,
    error: Option<&str>,
    result_count: usize,
) -> Option<SearchEmptyState> {
    if result_count > 0 {
        return None;
    }

    if is_loading {
        return Some(SearchEmptyState {
            title: "Searching".to_string(),
            detail: "Checking Saber TMS records.".to_string(),
            actions: Vec::new(),
        });
    }

    if let Some(error) = error {
        let is_remote = error.eq_ignore_ascii_case("STLoads unavailable")
            || normalize_scope(Some(&params.scope)) == "loadboard";
        return Some(SearchEmptyState {
            title: error.to_string(),
            detail: if is_remote {
                "Retry STLoads or broaden the scope.".to_string()
            } else {
                "Retry the search or clear filters.".to_string()
            },
            actions: vec![
                SearchEmptyAction {
                    label: "Retry".to_string(),
                    href: Some(search_url(params)),
                    kind: EmptyActionKind::Retry,
                },
                SearchEmptyAction {
                    label: if is_remote {
                        "Search All".to_string()
                    } else {
                        "Clear Filters".to_string()
                    },
                    href: Some(empty_state_clear_url(params, is_remote)),
                    kind: EmptyActionKind::Navigate,
                },
            ],
        });
    }

    if params.query.trim().chars().count() < 2 && active_filter_count(params) == 0 {
        return Some(SearchEmptyState {
            title: "Ready to search".to_string(),
            detail: "Enter a load, carrier, customer, or location.".to_string(),
            actions: vec![SearchEmptyAction {
                label: "Focus Search".to_string(),
                href: None,
                kind: EmptyActionKind::FocusSearch,
            }],
        });
    }

    if !params.query.trim().is_empty() && normalize_scope(Some(&params.scope)) == "loadboard" {
        return Some(SearchEmptyState {
            title: "No loadboard matches".to_string(),
            detail: "Broaden to All or clear filters.".to_string(),
            actions: vec![
                SearchEmptyAction {
                    label: "Search All".to_string(),
                    href: Some(empty_state_all_scope_url(params)),
                    kind: EmptyActionKind::Navigate,
                },
                SearchEmptyAction {
                    label: "Clear Filters".to_string(),
                    href: Some("/search".to_string()),
                    kind: EmptyActionKind::Navigate,
                },
            ],
        });
    }

    Some(SearchEmptyState {
        title: "No matching records".to_string(),
        detail: "Clear filters or broaden the scope.".to_string(),
        actions: vec![
            SearchEmptyAction {
                label: "Clear Filters".to_string(),
                href: Some("/search".to_string()),
                kind: EmptyActionKind::Navigate,
            },
            SearchEmptyAction {
                label: "Search All".to_string(),
                href: Some(empty_state_all_scope_url(params)),
                kind: EmptyActionKind::Navigate,
            },
        ],
    })
}

fn empty_state_clear_url(params: &SearchParams, force_all_scope: bool) -> String {
    if force_all_scope {
        empty_state_all_scope_url(params)
    } else {
        "/search".to_string()
    }
}

fn empty_state_all_scope_url(params: &SearchParams) -> String {
    let mut next = params.clone();
    next.scope = "all".to_string();
    next.cursor.clear();
    search_url(&next)
}

fn search_url(params: &SearchParams) -> String {
    let mut pairs = Vec::new();
    push_param(&mut pairs, "q", params.query.trim());
    let normalized_scope = normalize_scope(Some(&params.scope));
    if normalized_scope != "all" {
        push_param(&mut pairs, "scope", &normalized_scope);
    }
    push_param(&mut pairs, "status", params.status.trim());
    push_param(&mut pairs, "date_from", params.date_from.trim());
    push_param(&mut pairs, "date_to", params.date_to.trim());
    if params.limit.trim() != "50" {
        push_param(&mut pairs, "limit", params.limit.trim());
    }
    push_param(&mut pairs, "cursor", params.cursor.trim());
    let normalized_sort = normalize_sort(Some(&params.sort));
    if normalized_sort != "updated_desc" {
        push_param(&mut pairs, "sort", &normalized_sort);
    }

    if pairs.is_empty() {
        "/search".to_string()
    } else {
        format!("/search?{}", pairs.join("&"))
    }
}

fn should_apply_default_view_query(query_string: &str) -> bool {
    let query_string = query_string.trim().trim_start_matches('?');
    if query_string.is_empty() {
        return true;
    }

    !query_string.split('&').any(|pair| {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        matches!(
            key,
            "q" | "scope" | "status" | "date_from" | "date_to" | "limit" | "cursor" | "sort"
        ) && !value.trim().is_empty()
    })
}

fn push_param(pairs: &mut Vec<String>, key: &str, value: &str) {
    if !value.is_empty() {
        pairs.push(format!("{}={}", key, urlencoding::encode(value)));
    }
}

fn saved_view_request(name: String, params: &SearchParams) -> SavedSearchViewRequest {
    saved_view_request_with_state(name, params, false, false)
}

fn saved_view_request_with_state(
    name: String,
    params: &SearchParams,
    pinned: bool,
    is_default: bool,
) -> SavedSearchViewRequest {
    SavedSearchViewRequest {
        name: if name.trim().is_empty() {
            default_saved_view_name(params)
        } else {
            name.trim().to_string()
        },
        query: params.query.trim().to_string(),
        scope: normalize_scope(Some(&params.scope)),
        filters: filters_from_params(params),
        sort: normalize_sort(Some(&params.sort)),
        pinned,
        is_default,
    }
}

fn saved_view_request_for_view(
    view: &SavedSearchView,
    replacement_name: String,
) -> SavedSearchViewRequest {
    SavedSearchViewRequest {
        name: if replacement_name.trim().is_empty() {
            view.name.clone()
        } else {
            replacement_name.trim().to_string()
        },
        query: view.query.clone(),
        scope: normalize_scope(Some(&view.scope)),
        filters: view.filters.clone(),
        sort: normalize_sort(Some(&view.sort)),
        pinned: view.pinned,
        is_default: view.is_default,
    }
}

fn saved_view_request_for_state(
    view: &SavedSearchView,
    pinned: bool,
    is_default: bool,
) -> SavedSearchViewRequest {
    SavedSearchViewRequest {
        name: view.name.clone(),
        query: view.query.clone(),
        scope: normalize_scope(Some(&view.scope)),
        filters: view.filters.clone(),
        sort: normalize_sort(Some(&view.sort)),
        pinned,
        is_default,
    }
}

fn search_alert_request(name: String, enabled: bool, params: &SearchParams) -> SearchAlertRequest {
    SearchAlertRequest {
        name: if name.trim().is_empty() {
            default_alert_name(params)
        } else {
            name.trim().to_string()
        },
        query: params.query.trim().to_string(),
        scope: normalize_scope(Some(&params.scope)),
        filters: filters_from_params(params),
        enabled,
    }
}

fn search_alert_request_for_alert(
    alert: &SearchAlert,
    replacement_name: String,
    enabled: bool,
) -> SearchAlertRequest {
    SearchAlertRequest {
        name: if replacement_name.trim().is_empty() {
            alert.name.clone()
        } else {
            replacement_name.trim().to_string()
        },
        query: alert.query.clone(),
        scope: normalize_scope(Some(&alert.scope)),
        filters: alert.filters.clone(),
        enabled,
    }
}

fn recent_search_request(params: &SearchParams) -> RecentSearchRequest {
    RecentSearchRequest {
        query: params.query.trim().to_string(),
        scope: normalize_scope(Some(&params.scope)),
        filters: filters_from_params(params),
        sort: normalize_sort(Some(&params.sort)),
    }
}

fn record_recent_search<F>(params: SearchParams, reload: Rc<F>)
where
    F: Fn() + 'static,
{
    let request = recent_search_request(&params);

    spawn_local(async move {
        let body = serde_json::to_string(&request).unwrap_or_default();
        if let Ok(response) = Request::post("/api/search/recent")
            .header("Content-Type", "application/json")
            .body(body)
            .expect("valid recent search request")
            .send()
            .await
        {
            if response.ok() {
                reload();
            }
        }
    });
}

fn filters_from_params(params: &SearchParams) -> serde_json::Value {
    serde_json::json!({
        "status": params.status.trim(),
        "date_from": params.date_from.trim(),
        "date_to": params.date_to.trim(),
        "limit": params.limit.trim(),
    })
}

fn params_from_saved_view(view: &SavedSearchView) -> SearchParams {
    SearchParams {
        query: view.query.clone(),
        scope: normalize_scope(Some(&view.scope)),
        status: view
            .filters
            .get("status")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        date_from: view
            .filters
            .get("date_from")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        date_to: view
            .filters
            .get("date_to")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        limit: view
            .filters
            .get("limit")
            .and_then(serde_json::Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .unwrap_or("50")
            .to_string(),
        cursor: String::new(),
        sort: normalize_sort(Some(&view.sort)),
    }
}

fn params_from_search_alert(alert: &SearchAlert) -> SearchParams {
    SearchParams {
        query: alert.query.clone(),
        scope: normalize_scope(Some(&alert.scope)),
        status: alert
            .filters
            .get("status")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        date_from: alert
            .filters
            .get("date_from")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        date_to: alert
            .filters
            .get("date_to")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        limit: alert
            .filters
            .get("limit")
            .and_then(serde_json::Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .unwrap_or("50")
            .to_string(),
        cursor: String::new(),
        sort: "updated_desc".to_string(),
    }
}

fn params_from_recent_search(recent: &RecentSearch) -> SearchParams {
    SearchParams {
        query: recent.query.clone(),
        scope: normalize_scope(Some(&recent.scope)),
        status: recent
            .filters
            .get("status")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        date_from: recent
            .filters
            .get("date_from")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        date_to: recent
            .filters
            .get("date_to")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        limit: recent
            .filters
            .get("limit")
            .and_then(serde_json::Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .unwrap_or("50")
            .to_string(),
        cursor: String::new(),
        sort: normalize_sort(Some(&recent.sort)),
    }
}

fn saved_view_summary(view: &SavedSearchView) -> String {
    let scope = normalize_scope(Some(&view.scope));
    let query = if view.query.trim().is_empty() {
        "filters".to_string()
    } else {
        view.query.clone()
    };

    let timestamp = compact_date(if view.updated_at.is_empty() {
        &view.created_at
    } else {
        &view.updated_at
    });

    let prefix = saved_view_flags(view);
    if timestamp.is_empty() {
        format!("{prefix}{scope} | {query}")
    } else {
        format!("{prefix}{scope} | {query} | {timestamp}")
    }
}

fn saved_view_flags(view: &SavedSearchView) -> String {
    match (view.is_default, view.pinned) {
        (true, true) => "default | pinned | ".to_string(),
        (true, false) => "default | ".to_string(),
        (false, true) => "pinned | ".to_string(),
        (false, false) => String::new(),
    }
}

fn recent_search_title(recent: &RecentSearch) -> String {
    if recent.query.trim().is_empty() {
        format!("{} search", normalize_scope(Some(&recent.scope)))
    } else {
        recent.query.clone()
    }
}

fn recent_search_summary(recent: &RecentSearch) -> String {
    let scope = normalize_scope(Some(&recent.scope));
    let timestamp = compact_date(&recent.last_used_at);

    if timestamp.is_empty() {
        scope
    } else {
        format!("{scope} | {timestamp}")
    }
}

fn default_saved_view_name(params: &SearchParams) -> String {
    let scope = normalize_scope(Some(&params.scope));
    if params.query.trim().is_empty() {
        format!("{scope} search")
    } else {
        format!("{} | {}", scope, params.query.trim())
    }
}

fn search_alert_summary(alert: &SearchAlert) -> String {
    let scope = normalize_scope(Some(&alert.scope));
    let query = if alert.query.trim().is_empty() {
        "filters".to_string()
    } else {
        alert.query.clone()
    };
    let state = if alert.enabled { "enabled" } else { "disabled" };
    let checked = alert
        .last_checked_at
        .as_deref()
        .map(compact_date)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "not checked".to_string());

    format!("{scope} | {query} | {state} | {checked}")
}

fn default_alert_name(params: &SearchParams) -> String {
    let scope = normalize_scope(Some(&params.scope));
    if params.query.trim().is_empty() {
        format!("{scope} alert")
    } else {
        format!("{} | {}", scope, params.query.trim())
    }
}

fn active_filter_count(params: &SearchParams) -> usize {
    [
        !params.status.trim().is_empty(),
        !params.date_from.trim().is_empty(),
        !params.date_to.trim().is_empty(),
        normalize_scope(Some(&params.scope)) != "all",
        normalize_sort(Some(&params.sort)) != "updated_desc",
        params.limit.trim() != "50",
    ]
    .into_iter()
    .filter(|active| *active)
    .count()
}

fn next_selection(current: Option<usize>, len: usize, delta: isize) -> Option<usize> {
    if len == 0 {
        return None;
    }

    let current = current.unwrap_or(0) as isize;
    let max = (len - 1) as isize;
    Some((current + delta).clamp(0, max) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> SearchParams {
        SearchParams {
            query: "SBR".to_string(),
            scope: "all".to_string(),
            status: String::new(),
            date_from: String::new(),
            date_to: String::new(),
            limit: "50".to_string(),
            cursor: String::new(),
            sort: "updated_desc".to_string(),
        }
    }

    #[test]
    fn active_filter_count_ignores_defaults() {
        assert_eq!(active_filter_count(&params()), 0);
    }

    #[test]
    fn active_filter_count_tracks_non_default_filters() {
        let mut params = params();
        params.scope = "loads".to_string();
        params.status = "entered".to_string();
        params.sort = "status".to_string();

        assert_eq!(active_filter_count(&params), 3);
    }

    #[test]
    fn selection_movement_stays_inside_results() {
        assert_eq!(next_selection(None, 0, 1), None);
        assert_eq!(next_selection(None, 3, 1), Some(1));
        assert_eq!(next_selection(Some(2), 3, 1), Some(2));
        assert_eq!(next_selection(Some(0), 3, -1), Some(0));
    }

    #[test]
    fn saved_view_request_captures_current_filters() {
        let mut params = params();
        params.scope = "loads".to_string();
        params.status = "entered".to_string();
        params.date_from = "2026-05-01".to_string();
        params.limit = "25".to_string();

        let request = saved_view_request("  Hot Loads  ".to_string(), &params);

        assert_eq!(request.name, "Hot Loads");
        assert_eq!(request.scope, "loads");
        assert_eq!(request.filters["status"], "entered");
        assert_eq!(request.filters["date_from"], "2026-05-01");
        assert_eq!(request.filters["limit"], "25");
    }

    #[test]
    fn saved_view_apply_rebuilds_search_url_without_cursor() {
        let view = SavedSearchView {
            id: "view-1".to_string(),
            name: "Entered Loads".to_string(),
            query: "SBR".to_string(),
            scope: "loads".to_string(),
            filters: serde_json::json!({
                "status": "entered",
                "date_from": "2026-05-01",
                "date_to": "",
                "limit": "25"
            }),
            sort: "status".to_string(),
            pinned: false,
            is_default: false,
            created_at: String::new(),
            updated_at: String::new(),
        };

        assert_eq!(
            search_url(&params_from_saved_view(&view)),
            "/search?q=SBR&scope=loads&status=entered&date_from=2026-05-01&limit=25&sort=status"
        );
    }

    #[test]
    fn saved_view_request_captures_pin_and_default_state() {
        let params = params();
        let request = saved_view_request_with_state("Pinned".to_string(), &params, true, true);

        assert!(request.pinned);
        assert!(request.is_default);
    }

    #[test]
    fn should_apply_default_view_only_without_explicit_search_params() {
        assert!(should_apply_default_view_query(""));
        assert!(should_apply_default_view_query("?panel=saved"));
        assert!(!should_apply_default_view_query("?q=SBR"));
    }

    #[test]
    fn search_alert_request_captures_enabled_state_and_filters() {
        let mut params = params();
        params.scope = "loads".to_string();
        params.status = "entered".to_string();
        params.limit = "25".to_string();

        let request = search_alert_request("  Entered Loads  ".to_string(), false, &params);

        assert_eq!(request.name, "Entered Loads");
        assert_eq!(request.scope, "loads");
        assert_eq!(request.filters["status"], "entered");
        assert_eq!(request.filters["limit"], "25");
        assert!(!request.enabled);
    }

    #[test]
    fn search_alert_apply_rebuilds_search_url_without_cursor() {
        let alert = SearchAlert {
            id: "alert-1".to_string(),
            name: "Entered Loads".to_string(),
            query: "SBR".to_string(),
            scope: "loads".to_string(),
            filters: serde_json::json!({
                "status": "entered",
                "date_from": "2026-05-01",
                "date_to": "",
                "limit": "25"
            }),
            enabled: true,
            last_checked_at: None,
            created_at: String::new(),
            updated_at: String::new(),
        };

        assert_eq!(
            search_url(&params_from_search_alert(&alert)),
            "/search?q=SBR&scope=loads&status=entered&date_from=2026-05-01&limit=25"
        );
    }

    #[test]
    fn recent_search_apply_rebuilds_search_url_without_cursor() {
        let recent = RecentSearch {
            id: "recent-1".to_string(),
            query: "Dallas".to_string(),
            scope: "loads".to_string(),
            filters: serde_json::json!({
                "status": "open",
                "date_from": "",
                "date_to": "",
                "limit": "25"
            }),
            sort: "relevance".to_string(),
            last_used_at: "2026-05-23T01:00:00Z".to_string(),
            created_at: "2026-05-23T01:00:00Z".to_string(),
        };

        let params = params_from_recent_search(&recent);

        assert_eq!(params.cursor, "");
        assert_eq!(
            search_url(&params),
            "/search?q=Dallas&scope=loads&status=open&limit=25&sort=relevance"
        );
    }

    #[test]
    fn search_export_url_uses_current_filters_without_cursor() {
        let mut params = params();
        params.query = "SBR".to_string();
        params.scope = "loads".to_string();
        params.status = "entered".to_string();
        params.cursor = "100".to_string();

        assert_eq!(
            search_export_url(&params),
            "/api/search/export?q=SBR&scope=loads&status=entered"
        );
    }

    #[test]
    fn search_error_message_names_rate_limiting() {
        assert_eq!(search_error_message(429), "Search temporarily limited");
        assert_eq!(search_error_message(503), "STLoads unavailable");
        assert_eq!(search_error_message(500), "Search unavailable");
    }

    #[test]
    fn empty_state_guides_initial_search_without_demo_data() {
        let mut params = params();
        params.query.clear();

        let state = search_empty_state(&params, false, None, 0).unwrap();

        assert_eq!(state.title, "Ready to search");
        assert_eq!(
            state.detail,
            "Enter a load, carrier, customer, or location."
        );
        assert_eq!(state.actions[0].kind, EmptyActionKind::FocusSearch);
    }

    #[test]
    fn empty_state_offers_filter_clear_and_scope_broaden_for_no_results() {
        let mut params = params();
        params.scope = "loads".to_string();
        params.status = "entered".to_string();

        let state = search_empty_state(&params, false, None, 0).unwrap();

        assert_eq!(state.title, "No matching records");
        assert!(state
            .actions
            .iter()
            .any(|action| action.label == "Clear Filters"
                && action.href.as_deref() == Some("/search")));
        assert!(state
            .actions
            .iter()
            .any(|action| action.label == "Search All"
                && action.href.as_deref() == Some("/search?q=SBR&status=entered")));
    }

    #[test]
    fn empty_state_names_loadboard_remote_failure() {
        let mut params = params();
        params.scope = "loadboard".to_string();

        let state = search_empty_state(&params, false, Some("STLoads unavailable"), 0).unwrap();

        assert_eq!(state.title, "STLoads unavailable");
        assert_eq!(state.detail, "Retry STLoads or broaden the scope.");
        assert!(state
            .actions
            .iter()
            .any(|action| action.kind == EmptyActionKind::Retry));
        assert!(state
            .actions
            .iter()
            .any(|action| action.label == "Search All"
                && action.href.as_deref() == Some("/search?q=SBR")));
    }

    #[test]
    fn highlight_segments_escape_markup_and_mark_matches() {
        let segments = highlight_segments("<SBR>", "sbr");

        assert_eq!(segments.len(), 3);
        assert_eq!(segments[0].text, "&lt;");
        assert!(!segments[0].matched);
        assert_eq!(segments[1].text, "SBR");
        assert!(segments[1].matched);
        assert_eq!(segments[2].text, "&gt;");
    }

    #[test]
    fn matched_field_preview_uses_labeled_snippets() {
        let fields = vec![MatchedField {
            label: "Email".to_string(),
            value: "ops@example.test".to_string(),
        }];

        assert_eq!(
            matched_field_preview(Some(fields)),
            vec![("Email".to_string(), "ops@example.test".to_string())]
        );
        assert!(matched_field_preview(None).is_empty());
    }

    #[test]
    fn active_result_row_is_keyboard_focusable() {
        assert_eq!(result_row_tabindex(true), "0");
        assert_eq!(result_row_tabindex(false), "-1");
    }

    #[test]
    fn result_source_labels_are_operator_facing() {
        assert_eq!(SearchResultSource::SaberTms.label(), "Saber TMS");
        assert_eq!(SearchResultSource::Stloads.label(), "STLoads");
        assert_eq!(SearchResultSource::Merged.label(), "Merged");
    }

    #[test]
    fn activity_counts_label_stays_compact() {
        let activity = SearchActivity {
            last_touched_at: "2026-05-23T01:00:00Z".to_string(),
            last_update_source: SearchResultSource::SaberTms,
            counts: vec![
                SearchActivityCount {
                    label: "documents".to_string(),
                    value: 2,
                },
                SearchActivityCount {
                    label: "messages".to_string(),
                    value: 0,
                },
            ],
        };

        assert_eq!(activity_counts_label(&activity), "2 documents");
    }

    #[test]
    fn panel_state_attributes_track_expansion() {
        assert_eq!(aria_expanded(true), "true");
        assert_eq!(aria_expanded(false), "false");
        assert_eq!(aria_hidden(true), "false");
        assert_eq!(aria_hidden(false), "true");
    }
}
