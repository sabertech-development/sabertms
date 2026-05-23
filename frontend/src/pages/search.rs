use gloo_net::http::Request;
use leptos::*;
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

#[derive(Clone, Debug, Deserialize)]
struct SearchResult {
    id: String,
    title: String,
    result_type: String,
    status: String,
    reference: String,
    updated: String,
    summary: String,
    href: String,
}

#[component]
pub fn SearchPage() -> impl IntoView {
    let query = create_rw_signal(String::new());
    let scope = create_rw_signal("all".to_string());
    let results = create_rw_signal(Vec::<SearchResult>::new());
    let selected = create_rw_signal(None::<SearchResult>);
    let is_loading = create_rw_signal(false);
    let error = create_rw_signal(None::<String>);

    let run_search = move || {
        let term = query.get_untracked().trim().to_string();
        let current_scope = scope.get_untracked();

        if term.chars().count() < 2 {
            results.set(Vec::new());
            selected.set(None);
            error.set(None);
            return;
        }

        is_loading.set(true);
        error.set(None);

        spawn_local(async move {
            let url = format!(
                "/api/search?q={}&scope={}",
                urlencoding::encode(&term),
                urlencoding::encode(&current_scope)
            );

            match Request::get(&url).send().await {
                Ok(response) if response.ok() => match response.json::<Vec<SearchResult>>().await {
                    Ok(next_results) => {
                        selected.set(next_results.first().cloned());
                        results.set(next_results);
                    }
                    Err(parse_error) => {
                        error.set(Some(format!(
                            "Search response could not be read: {parse_error}"
                        )));
                    }
                },
                Ok(response) => {
                    error.set(Some(format!("Search returned HTTP {}", response.status())));
                    results.set(Vec::new());
                    selected.set(None);
                }
                Err(request_error) => {
                    error.set(Some(format!("Search request failed: {request_error}")));
                    results.set(Vec::new());
                    selected.set(None);
                }
            }

            is_loading.set(false);
        });
    };

    let on_submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        run_search();
    };

    view! {
        <section class="feature-page search-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"Search"</h1>
                </div>
                <button class="primary-action" type="button" on:click=move |_| run_search()>
                    {move || if is_loading.get() { "Searching" } else { "Search" }}
                </button>
            </header>

            <form class="search-console" on:submit=on_submit>
                <label>
                    <span>"Query"</span>
                    <input
                        type="search"
                        placeholder="Load number, status, event, reference"
                        prop:value=move || query.get()
                        on:input=move |event| query.set(event_target_value(&event))
                    />
                </label>
                <label>
                    <span>"Scope"</span>
                    <select
                        prop:value=move || scope.get()
                        on:change=move |event| {
                            scope.set(event_target_value(&event));
                            if !query.get_untracked().trim().is_empty() {
                                run_search();
                            }
                        }
                    >
                        <option value="all">"All indexed records"</option>
                        <option value="loads">"Loads"</option>
                        <option value="events">"Events / audit"</option>
                    </select>
                </label>
            </form>

            <section class="feature-layout">
                <section class="work-area">
                    <nav class="queue-tabs" aria-label="Search scopes">
                        <button class:active=move || scope.get() == "all" on:click=move |_| { scope.set("all".into()); run_search(); }>"All"</button>
                        <button class:active=move || scope.get() == "loads" on:click=move |_| { scope.set("loads".into()); run_search(); }>"Loads"</button>
                        <button class:active=move || scope.get() == "events" on:click=move |_| { scope.set("events".into()); run_search(); }>"Events"</button>
                    </nav>
                    <div class="grid-header">
                        <h2>{move || format!("{} results", results.get().len())}</h2>
                        <div class="grid-tools">
                            <button type="button" on:click=move |_| {
                                query.set(String::new());
                                results.set(Vec::new());
                                selected.set(None);
                                error.set(None);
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
                                    } else if query.get().trim().chars().count() < 2 {
                                        view! { <tr><td colspan="6" class="empty-row">"Enter at least 2 characters"</td></tr> }.into_view()
                                    } else if results.get().is_empty() {
                                        view! { <tr><td colspan="6" class="empty-row">"No matching records"</td></tr> }.into_view()
                                    } else {
                                        results.get().into_iter().map(|result| {
                                            let row_result = result.clone();
                                            view! {
                                                <tr class:active-row=move || selected.get().as_ref().map(|item| item.id.as_str()) == Some(row_result.id.as_str())>
                                                    <td>
                                                        <button class="link-button" type="button" on:click=move |_| selected.set(Some(result.clone()))>
                                                            {row_result.title.clone()}
                                                        </button>
                                                    </td>
                                                    <td>{row_result.result_type.clone()}</td>
                                                    <td><span class="status-chip">{row_result.status.clone()}</span></td>
                                                    <td>{row_result.reference.clone()}</td>
                                                    <td>{compact_date(&row_result.updated)}</td>
                                                    <td><a class="table-link" href=row_result.href.clone()>"Open"</a></td>
                                                </tr>
                                            }
                                        }).collect_view().into_view()
                                    }
                                }}
                            </tbody>
                        </table>
                    </div>
                </section>

                <aside class="inspector">
                    <div class="inspector-header">
                        <p class="eyebrow">"Inspector"</p>
                        <h2>{move || selected.get().map(|item| item.title).unwrap_or_else(|| "No selection".into())}</h2>
                    </div>
                    <dl class="inspector-list">
                        <div><dt>"Type"</dt><dd>{move || selected.get().map(|item| item.result_type).unwrap_or_else(|| "-".into())}</dd></div>
                        <div><dt>"Status"</dt><dd>{move || selected.get().map(|item| item.status).unwrap_or_else(|| "-".into())}</dd></div>
                        <div><dt>"Reference"</dt><dd>{move || selected.get().map(|item| item.reference).unwrap_or_else(|| "-".into())}</dd></div>
                        <div><dt>"Updated"</dt><dd>{move || selected.get().map(|item| compact_date(&item.updated)).unwrap_or_else(|| "-".into())}</dd></div>
                        <div><dt>"Summary"</dt><dd>{move || selected.get().map(|item| item.summary).unwrap_or_else(|| "-".into())}</dd></div>
                    </dl>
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
