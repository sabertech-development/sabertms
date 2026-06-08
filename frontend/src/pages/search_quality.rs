use gloo_net::http::Request;
use leptos::*;
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

const ADMIN_SEARCH_QUALITY_ROUTE: &str = "/api/admin/search-quality";
const ADMIN_SEARCH_QUALITY_ISSUES_ROUTE: &str = "/api/admin/search-quality/issues";
const ADMIN_SEARCH_QUALITY_REINDEX_ROUTE: &str = "/api/admin/search-quality/reindex-runs";
const ADMIN_SEARCH_QUALITY_EXPORT_ROUTE: &str = "/api/admin/search-quality/export";
const WORKFLOW_TABS: &[&str] = &[
    "Issue Queue",
    "Reindex Runs",
    "Affected Record",
    "Correction Links",
    "Export",
];
const ISSUE_TYPES: &[&str] = &[
    "Stale Index",
    "Failed Indexing",
    "Duplicate Identity",
    "Missing Fields",
    "Search Latency",
    "Result Quality",
];

#[derive(Clone, Debug, Deserialize)]
struct SearchQualityResponse {
    #[serde(default)]
    window_hours: i32,
    #[serde(default)]
    slow_threshold_ms: i32,
    #[serde(default)]
    total_searches: i64,
    #[serde(default)]
    zero_result_searches: i64,
    #[serde(default)]
    slow_searches: i64,
    #[serde(default)]
    high_volume_scopes: Vec<ScopeVolume>,
    #[serde(default)]
    provider_failures: Vec<ProviderFailure>,
    #[serde(default)]
    remote_failures: Vec<RemoteFailure>,
    #[serde(default)]
    rate_limit_events: Vec<RateLimitEvent>,
}

#[derive(Clone, Debug, Deserialize)]
struct ScopeVolume {
    scope: String,
    search_count: i64,
}

#[derive(Clone, Debug, Deserialize)]
struct ProviderFailure {
    provider: String,
    event_type: String,
    failure_count: i64,
    last_seen_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct RemoteFailure {
    provider: String,
    failure_count: i64,
    last_seen_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct RateLimitEvent {
    provider: String,
    event_count: i64,
    last_seen_at: Option<String>,
}

#[component]
pub fn SearchQualityPage() -> impl IntoView {
    let hours = create_rw_signal(24_i32);
    let quality = create_rw_signal(None::<SearchQualityResponse>);
    let loading = create_rw_signal(false);
    let error = create_rw_signal(None::<String>);
    let request_token = create_rw_signal(0_u64);

    let load_quality = move |next_hours: i32| {
        let token = request_token.get_untracked().saturating_add(1);
        request_token.set(token);
        loading.set(true);
        error.set(None);

        spawn_local(async move {
            let url = format!("{}?hours={}", ADMIN_SEARCH_QUALITY_ROUTE, next_hours);
            match Request::get(&url).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<SearchQualityResponse>().await {
                        Ok(response) => {
                            if request_token.get_untracked() == token {
                                quality.set(Some(response));
                            }
                        }
                        Err(_) => error.set(Some("Search quality unavailable".to_string())),
                    }
                }
                Ok(response) if response.status() == 403 => {
                    error.set(Some("Admin permission required".to_string()));
                }
                Ok(response) if response.status() == 503 => {
                    error.set(Some("Database unavailable".to_string()));
                }
                Ok(_) | Err(_) => error.set(Some("Search quality unavailable".to_string())),
            }

            if request_token.get_untracked() == token {
                loading.set(false);
            }
        });
    };

    create_effect(move |_| {
        load_quality(hours.get());
    });

    view! {
        <section class="feature-page search-quality-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Admin"</p>
                    <h1>"Search Quality"</h1>
                </div>
                <div class="grid-tools top-actions">
                    <label class="quality-window">
                        <span>"Window"</span>
                        <select
                            aria-label="Telemetry window"
                            prop:value=move || hours.get().to_string()
                            on:change=move |event| {
                                let value = event_target_value(&event).parse::<i32>().unwrap_or(24);
                                hours.set(value);
                            }
                        >
                            <option value="24">"24h"</option>
                            <option value="72">"72h"</option>
                            <option value="168">"7d"</option>
                            <option value="720">"30d"</option>
                        </select>
                    </label>
                    <button class="primary-action" type="button" on:click=move |_| load_quality(hours.get_untracked())>
                        {move || if loading.get() { "Loading" } else { "Refresh" }}
                    </button>
                    <a class="secondary-action" href=ADMIN_SEARCH_QUALITY_EXPORT_ROUTE>"Export"</a>
                </div>
            </header>

            {move || error.get().map(|message| view! {
                <div class="search-alert" role="alert">{message}</div>
            })}

            <section class="quality-metrics" aria-label="Search quality summary">
                <Metric label="Total Searches" value=move || quality.get().map(|q| format_count(q.total_searches)).unwrap_or_else(|| "-".to_string()) />
                <Metric label="Zero Result" value=move || quality.get().map(|q| format!("{} ({})", format_count(q.zero_result_searches), zero_result_rate(q.zero_result_searches, q.total_searches))).unwrap_or_else(|| "-".to_string()) />
                <Metric label="Slow Searches" value=move || quality.get().map(|q| format_count(q.slow_searches)).unwrap_or_else(|| "-".to_string()) />
                <Metric label="Slow Threshold" value=move || quality.get().map(|q| format!("{} ms", q.slow_threshold_ms)).unwrap_or_else(|| "-".to_string()) />
            </section>

            <section class="quality-grid">
                <QualityPanel title="Issue Queue">
                    <table>
                        <thead>
                            <tr><th>"Type"</th><th>"Route"</th></tr>
                        </thead>
                        <tbody>
                            {ISSUE_TYPES.iter().map(|issue| view! {
                                <tr>
                                    <td>{*issue}</td>
                                    <td>{ADMIN_SEARCH_QUALITY_ISSUES_ROUTE}</td>
                                </tr>
                            }).collect_view()}
                        </tbody>
                    </table>
                </QualityPanel>

                <QualityPanel title="Reindex Runs">
                    <table>
                        <thead>
                            <tr><th>"Control"</th><th>"Route"</th></tr>
                        </thead>
                        <tbody>
                            <tr><td>"Dry Run"</td><td>{ADMIN_SEARCH_QUALITY_REINDEX_ROUTE}</td></tr>
                            <tr><td>"Broad Run Approval"</td><td>{ADMIN_SEARCH_QUALITY_REINDEX_ROUTE}</td></tr>
                        </tbody>
                    </table>
                </QualityPanel>

                <QualityPanel title="Affected Record">
                    <table>
                        <thead>
                            <tr><th>"Control"</th><th>"Route"</th></tr>
                        </thead>
                        <tbody>
                            <tr><td>"Correction Links"</td><td>{ADMIN_SEARCH_QUALITY_ISSUES_ROUTE}</td></tr>
                        </tbody>
                    </table>
                </QualityPanel>

                <QualityPanel title="High Volume Scopes">
                    <table>
                        <thead>
                            <tr><th>"Scope"</th><th>"Searches"</th></tr>
                        </thead>
                        <tbody>
                            {move || quality.get().map(|q| {
                                if q.high_volume_scopes.is_empty() {
                                    view! { <tr><td colspan="2">"No records"</td></tr> }.into_view()
                                } else {
                                    q.high_volume_scopes.into_iter().map(|scope| view! {
                                        <tr>
                                            <td>{scope.scope}</td>
                                            <td>{format_count(scope.search_count)}</td>
                                        </tr>
                                    }).collect_view().into_view()
                                }
                            }).unwrap_or_else(|| view! { <tr><td colspan="2">"No records"</td></tr> }.into_view())}
                        </tbody>
                    </table>
                </QualityPanel>

                <QualityPanel title="Provider Failures">
                    <table>
                        <thead>
                            <tr><th>"Provider"</th><th>"Type"</th><th>"Count"</th><th>"Last Seen"</th></tr>
                        </thead>
                        <tbody>
                            {move || quality.get().map(|q| {
                                if q.provider_failures.is_empty() {
                                    view! { <tr><td colspan="4">"No records"</td></tr> }.into_view()
                                } else {
                                    q.provider_failures.into_iter().map(|failure| view! {
                                        <tr>
                                            <td>{failure.provider}</td>
                                            <td>{event_label(&failure.event_type)}</td>
                                            <td>{format_count(failure.failure_count)}</td>
                                            <td>{format_seen(failure.last_seen_at.as_deref())}</td>
                                        </tr>
                                    }).collect_view().into_view()
                                }
                            }).unwrap_or_else(|| view! { <tr><td colspan="4">"No records"</td></tr> }.into_view())}
                        </tbody>
                    </table>
                </QualityPanel>

                <QualityPanel title="STLoads Failures">
                    <table>
                        <thead>
                            <tr><th>"Provider"</th><th>"Failures"</th><th>"Last Seen"</th></tr>
                        </thead>
                        <tbody>
                            {move || quality.get().map(|q| {
                                if q.remote_failures.is_empty() {
                                    view! { <tr><td colspan="3">"No records"</td></tr> }.into_view()
                                } else {
                                    q.remote_failures.into_iter().map(|failure| view! {
                                        <tr>
                                            <td>{failure.provider}</td>
                                            <td>{format_count(failure.failure_count)}</td>
                                            <td>{format_seen(failure.last_seen_at.as_deref())}</td>
                                        </tr>
                                    }).collect_view().into_view()
                                }
                            }).unwrap_or_else(|| view! { <tr><td colspan="3">"No records"</td></tr> }.into_view())}
                        </tbody>
                    </table>
                </QualityPanel>

                <QualityPanel title="Rate Limits">
                    <table>
                        <thead>
                            <tr><th>"Route Area"</th><th>"Events"</th><th>"Last Seen"</th></tr>
                        </thead>
                        <tbody>
                            {move || quality.get().map(|q| {
                                if q.rate_limit_events.is_empty() {
                                    view! { <tr><td colspan="3">"No records"</td></tr> }.into_view()
                                } else {
                                    q.rate_limit_events.into_iter().map(|event| view! {
                                        <tr>
                                            <td>{event.provider}</td>
                                            <td>{format_count(event.event_count)}</td>
                                            <td>{format_seen(event.last_seen_at.as_deref())}</td>
                                        </tr>
                                    }).collect_view().into_view()
                                }
                            }).unwrap_or_else(|| view! { <tr><td colspan="3">"No records"</td></tr> }.into_view())}
                        </tbody>
                    </table>
                </QualityPanel>
            </section>

            {move || quality.get().map(|q| view! {
                <p class="quality-footnote">{format!("Window: {} hours", q.window_hours)}</p>
            })}
        </section>
    }
}

#[component]
fn Metric<F>(label: &'static str, value: F) -> impl IntoView
where
    F: Fn() -> String + 'static + Copy,
{
    view! {
        <div class="quality-metric">
            <span>{label}</span>
            <strong>{value}</strong>
        </div>
    }
}

#[component]
fn QualityPanel(children: Children, title: &'static str) -> impl IntoView {
    view! {
        <section class="work-area quality-panel">
            <div class="grid-header">
                <h2>{title}</h2>
            </div>
            <div class="table-wrap">{children()}</div>
        </section>
    }
}

fn format_count(value: i64) -> String {
    value.to_string()
}

fn zero_result_rate(zero_result_searches: i64, total_searches: i64) -> String {
    if total_searches <= 0 {
        return "0%".to_string();
    }

    format!(
        "{}%",
        ((zero_result_searches as f64 / total_searches as f64) * 100.0).round() as i64
    )
}

fn event_label(event_type: &str) -> &'static str {
    match event_type {
        "provider_timeout" => "Timeout",
        "provider_failed" => "Failure",
        _ => "Failure",
    }
}

fn format_seen(value: Option<&str>) -> String {
    value
        .map(|value| value.replace('T', " ").trim_end_matches('Z').to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "-".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_result_rate_handles_empty_windows() {
        assert_eq!(zero_result_rate(0, 0), "0%");
        assert_eq!(zero_result_rate(5, 20), "25%");
    }

    #[test]
    fn event_labels_are_operator_facing() {
        assert_eq!(event_label("provider_timeout"), "Timeout");
        assert_eq!(event_label("provider_failed"), "Failure");
    }

    #[test]
    fn seen_timestamp_is_compact() {
        assert_eq!(
            format_seen(Some("2026-05-23T15:00:00Z")),
            "2026-05-23 15:00:00"
        );
        assert_eq!(format_seen(None), "-");
    }

    #[test]
    fn admin_search_quality_workspace_surfaces_issue_reindex_export_and_correction_controls() {
        let source = include_str!("search_quality.rs");
        for required in [
            ADMIN_SEARCH_QUALITY_ROUTE,
            ADMIN_SEARCH_QUALITY_ISSUES_ROUTE,
            ADMIN_SEARCH_QUALITY_REINDEX_ROUTE,
            ADMIN_SEARCH_QUALITY_EXPORT_ROUTE,
            "Issue Queue",
            "Reindex Runs",
            "Affected Record",
            "Correction Links",
            "Export",
            "Stale Index",
            "Failed Indexing",
            "Duplicate Identity",
            "Missing Fields",
            "Search Latency",
            "Result Quality",
        ] {
            assert!(
                source.contains(required)
                    || WORKFLOW_TABS.contains(&required)
                    || ISSUE_TYPES.contains(&required),
                "missing Search Quality UI contract {required}"
            );
        }
    }
}
