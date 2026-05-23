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
    score: Option<f32>,
    matched_fields: Option<Vec<MatchedField>>,
    actions: Option<Vec<SearchAction>>,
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
    let search_input = create_node_ref::<html::Input>();
    let is_loading = create_rw_signal(false);
    let error = create_rw_signal(None::<String>);
    let auth_navigate = navigate.clone();
    let saved_views_auth_navigate = navigate.clone();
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

    load_saved_views();

    let execute_search = move |params: SearchParams| {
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

        spawn_local(async move {
            let url = search_api_url(&params);

            match Request::get(&url).send().await {
                Ok(response) if response.ok() => match response.json::<SearchResponse>().await {
                    Ok(search_response) => {
                        selected_index.set((!search_response.results.is_empty()).then_some(0));
                        selected.set(search_response.results.first().cloned());
                        next_cursor.set(search_response.next_cursor);
                        results.set(search_response.results);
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
                        let _ = status;
                        error.set(Some("Search unavailable".to_string()));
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
    };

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

        execute_search(SearchParams {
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

            <form class="search-console" on:submit=on_submit>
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
                        <h2 aria-live="polite">{move || format!("{} results", results.get().len())}</h2>
                        <div class="grid-tools">
                            <span class="filter-count">
                                {move || format!("{} filters", active_filter_count(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)))}
                            </span>
                            <button
                                type="button"
                                aria-expanded=move || inspector_open.get().to_string()
                                on:click=move |_| inspector_open.update(|open| *open = !*open)
                            >
                                {move || if inspector_open.get() { "Hide Inspector" } else { "Show Inspector" }}
                            </button>
                            <button
                                type="button"
                                aria-expanded=move || saved_views_open.get().to_string()
                                on:click=move |_| {
                                    saved_views_open.update(|open| *open = !*open);
                                    if saved_views_open.get_untracked() {
                                        load_saved_views_for_toggle();
                                    }
                                }
                            >
                                "Saved Views"
                            </button>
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
                    {move || error.get().map(|message| view! {
                        <div class="search-alert">{message}</div>
                    })}
                    <div class="table-wrap">
                        <table>
                            <thead>
                                <tr>
                                    <th>"Result"</th>
                                    <th>"Type"</th>
                                    <th>"Status"</th>
                                    <th>"Reference"</th>
                                    <th>"Updated"</th>
                                    <th>"Open"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    if is_loading.get() {
                                        view! { <tr><td colspan="6" class="empty-row">"Searching"</td></tr> }.into_view()
                                    } else if query.get().trim().chars().count() < 2 && active_filter_count(&current_params(query, scope, status_filter, date_from, date_to, limit, cursor, sort)) == 0 {
                                        view! { <tr><td colspan="6" class="empty-row">"No matching records"</td></tr> }.into_view()
                                    } else if results.get().is_empty() {
                                        view! { <tr><td colspan="6" class="empty-row">"No matching records"</td></tr> }.into_view()
                                    } else {
                                        results.get().into_iter().enumerate().map(|(index, result)| {
                                            let row_result = result.clone();
                                            let active_id = row_result.id.clone();
                                            view! {
                                                <tr class:active-row=move || selected.get().as_ref().map(|item| item.id.as_str()) == Some(active_id.as_str())>
                                                    <td data-label="Result">
                                                        <button class="link-button" type="button" on:click=move |_| {
                                                            selected_index.set(Some(index));
                                                            selected.set(Some(result.clone()));
                                                        }>
                                                            {row_result.title.clone()}
                                                        </button>
                                                    </td>
                                                    <td data-label="Type">{row_result.result_type.label()}</td>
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

                <aside class="inspector">
                    <div class="inspector-header">
                        <p class="eyebrow">"Inspector"</p>
                        <h2>{move || selected.get().map(|item| item.title).unwrap_or_else(|| "No selection".into())}</h2>
                    </div>
                    <dl class="inspector-list">
                        <div><dt>"Type"</dt><dd>{move || selected.get().map(|item| item.result_type.label().to_string()).unwrap_or_else(|| "-".into())}</dd></div>
                        <div><dt>"Status"</dt><dd>{move || selected.get().map(|item| item.status).unwrap_or_else(|| "-".into())}</dd></div>
                        <div><dt>"Reference"</dt><dd>{move || selected.get().map(|item| item.reference).unwrap_or_else(|| "-".into())}</dd></div>
                        <div><dt>"Updated"</dt><dd>{move || selected.get().map(|item| compact_date(&item.updated)).unwrap_or_else(|| "-".into())}</dd></div>
                        <div><dt>"Summary"</dt><dd>{move || selected.get().map(|item| item.summary).unwrap_or_else(|| "-".into())}</dd></div>
                    </dl>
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

                <aside class="saved-views-panel" class:open=move || saved_views_open.get()>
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
                                    let update_reload = load_saved_views.clone();
                                    let delete_reload = load_saved_views.clone();
                                    let apply_view = view_record.clone();
                                    let rename_view = view_record.clone();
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
                                                    let name = saved_view_name.get_untracked();
                                                    let request = saved_view_request_for_view(&rename_view, name);
                                                    let view_id = rename_view.id.clone();
                                                    let update_reload = update_reload.clone();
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
            </section>
        </section>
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

fn push_param(pairs: &mut Vec<String>, key: &str, value: &str) {
    if !value.is_empty() {
        pairs.push(format!("{}={}", key, urlencoding::encode(value)));
    }
}

fn saved_view_request(name: String, params: &SearchParams) -> SavedSearchViewRequest {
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
    }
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

    if timestamp.is_empty() {
        format!("{scope} | {query}")
    } else {
        format!("{scope} | {query} | {timestamp}")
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
            created_at: String::new(),
            updated_at: String::new(),
        };

        assert_eq!(
            search_url(&params_from_saved_view(&view)),
            "/search?q=SBR&scope=loads&status=entered&date_from=2026-05-01&limit=25&sort=status"
        );
    }
}
