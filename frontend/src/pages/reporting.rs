use gloo_net::http::Request;
use leptos::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use wasm_bindgen_futures::spawn_local;

const REPORTING_CATALOG_ROUTE: &str = "/api/finance/reports";
const REPORTING_CSRF_HEADER: &str = "x-sabertms-csrf";
const REPORTING_CSRF_TOKEN: &str = "finance.v1";
const REPORTING_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const REPORTING_ROUTE_CLASS: &str = "phase5-finance-admin-route";
const REPORTING_DEFAULT_FORMAT: &str = "csv";

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingCatalogResponse {
    #[serde(default)]
    reports: Vec<ReportingDefinition>,
    #[serde(default)]
    recent_runs: Vec<ReportingRun>,
    #[serde(default)]
    permissions: ReportingPermissions,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingDefinition {
    report_key: String,
    title: String,
    description: String,
    source_summary: String,
    restricted: bool,
    available: bool,
    #[serde(default)]
    required_filters: Vec<String>,
    #[serde(default)]
    supported_formats: Vec<String>,
    run_route: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingPermissions {
    #[serde(default)]
    can_run: bool,
    #[serde(default)]
    can_export: bool,
    #[serde(default)]
    can_view_restricted: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingRun {
    run_id: String,
    report_key: String,
    report_title: String,
    status: String,
    date_from: String,
    date_to: String,
    #[serde(default)]
    filters: Value,
    #[serde(default)]
    result_snapshot: Value,
    row_count: i64,
    redaction_state: String,
    #[serde(default)]
    export_formats: Vec<String>,
    export_ready: bool,
    error_code: Option<String>,
    created_at: String,
    completed_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingRunResponse {
    run: Option<ReportingRun>,
    #[serde(default)]
    replayed: bool,
}

#[derive(Clone, Debug, Serialize)]
struct ReportingRunRequest {
    date_from: String,
    date_to: String,
    filters: Option<Value>,
    format: Option<String>,
}

#[component]
pub fn ReportingPage() -> impl IntoView {
    let reports = create_rw_signal(Vec::<ReportingDefinition>::new());
    let recent_runs = create_rw_signal(Vec::<ReportingRun>::new());
    let selected_report_key = create_rw_signal(String::new());
    let selected_run = create_rw_signal(None::<ReportingRun>);
    let permissions = create_rw_signal(ReportingPermissions::default());
    let date_from = create_rw_signal(String::new());
    let date_to = create_rw_signal(String::new());
    let filters_json = create_rw_signal(String::new());
    let loading = create_rw_signal(true);
    let running = create_rw_signal(false);
    let feedback = create_rw_signal(None::<String>);
    let active_tab = create_rw_signal("Catalog");
    let refresh_nonce = create_rw_signal(0_u32);

    create_effect(move |_| {
        let _refresh = refresh_nonce.get();
        loading.set(true);
        feedback.set(None);

        spawn_local(async move {
            match Request::get(&reporting_catalog_route(true)).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<ReportingCatalogResponse>().await {
                        Ok(payload) => {
                            reports.set(payload.reports.clone());
                            recent_runs.set(payload.recent_runs.clone());
                            permissions.set(payload.permissions);
                            if selected_report_key.get_untracked().is_empty() {
                                if let Some(first) = payload.reports.iter().find(|report| report.available) {
                                    selected_report_key.set(first.report_key.clone());
                                }
                            }
                            if selected_run.get_untracked().is_none() {
                                selected_run.set(payload.recent_runs.first().cloned());
                            }
                        }
                        Err(_) => feedback.set(Some(reporting_error_message("finance_report_unavailable").to_string())),
                    }
                }
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    feedback.set(Some("Reporting is not available for this workspace".to_string()));
                }
                Ok(_) | Err(_) => feedback.set(Some("Reporting is temporarily unavailable".to_string())),
            }
            loading.set(false);
        });
    });

    let selected_report = create_memo(move |_| {
        let key = selected_report_key.get();
        reports
            .get()
            .into_iter()
            .find(|report| report.report_key == key)
    });

    let run_disabled = move || {
        reporting_run_disabled(
            selected_report.get().as_ref(),
            &date_from.get(),
            &date_to.get(),
            &filters_json.get(),
            &permissions.get(),
            running.get(),
        )
        .is_some()
    };

    let run_feedback = move || {
        reporting_run_disabled(
            selected_report.get().as_ref(),
            &date_from.get(),
            &date_to.get(),
            &filters_json.get(),
            &permissions.get(),
            running.get(),
        )
        .unwrap_or("Ready to run report")
    };

    let run_report = move |_| {
        let Some(report) = selected_report.get() else {
            feedback.set(Some("Select a report before running".to_string()));
            return;
        };
        let filter_value = match reporting_filter_payload(&filters_json.get()) {
            Ok(value) => value,
            Err(code) => {
                feedback.set(Some(reporting_error_message(code).to_string()));
                return;
            }
        };
        if let Some(reason) = reporting_run_disabled(
            Some(&report),
            &date_from.get(),
            &date_to.get(),
            &filters_json.get(),
            &permissions.get(),
            running.get(),
        ) {
            feedback.set(Some(reason.to_string()));
            return;
        }

        let route = report.run_route.clone();
        let request = ReportingRunRequest {
            date_from: date_from.get(),
            date_to: date_to.get(),
            filters: filter_value,
            format: Some(REPORTING_DEFAULT_FORMAT.to_string()),
        };
        let idempotency_key = reporting_run_idempotency_key(&report.report_key, &request.date_from, &request.date_to);
        running.set(true);
        feedback.set(Some("Running report".to_string()));

        spawn_local(async move {
            let response = Request::post(&route)
                .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
                .header(REPORTING_IDEMPOTENCY_HEADER, &idempotency_key)
                .json(&request);
            match response {
                Ok(request) => match request.send().await {
                    Ok(response) if response.ok() => match response.json::<ReportingRunResponse>().await {
                        Ok(payload) => {
                            if let Some(run) = payload.run {
                                selected_run.set(Some(run.clone()));
                                recent_runs.update(|runs| {
                                    runs.retain(|existing| existing.run_id != run.run_id);
                                    runs.insert(0, run);
                                });
                                active_tab.set("Run History");
                                feedback.set(Some(if payload.replayed {
                                    "Report run replayed from idempotency key".to_string()
                                } else {
                                    "Report run completed".to_string()
                                }));
                            } else {
                                feedback.set(Some("Report run completed with no run snapshot".to_string()));
                            }
                        }
                        Err(_) => feedback.set(Some("Report run response unavailable".to_string())),
                    },
                    Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
                    Err(_) => feedback.set(Some("Report run unavailable".to_string())),
                },
                Err(_) => feedback.set(Some("Report run request unavailable".to_string())),
            }
            running.set(false);
        });
    };

    view! {
        <section class=format!("feature-page enterprise-route-shell phase5-route-aligned {REPORTING_ROUTE_CLASS} reporting-workspace")>
            <header class="feature-header enterprise-command-header">
                <div>
                    <p class="eyebrow">"Finance"</p>
                    <h1>"Reporting"</h1>
                </div>
                <button
                    class="primary-action"
                    type="button"
                    disabled=run_disabled
                    aria-disabled=move || run_disabled().to_string()
                    on:click=run_report
                >
                    {move || if running.get() { "Running" } else { "Run Report" }}
                </button>
            </header>

            <div class="sales-ready-trust-strip phase6-data-trust" aria-label="Reporting trust indicators">
                <span>"Route-backed workspace"</span>
                <span>"Company-scoped reports"</span>
                <span>"Permission-aware exports"</span>
            </div>

            <section class="feature-layout">
                <section class="work-area">
                    <nav class="queue-tabs enterprise-saved-view-tabs" aria-label="Reporting views">
                        {["Catalog", "Required Filters", "Run History", "Export Ready", "Restricted"].into_iter().map(|tab| view! {
                            <button
                                class:active=move || active_tab.get() == tab
                                type="button"
                                on:click=move |_| active_tab.set(tab)
                            >
                                {tab}
                            </button>
                        }).collect_view()}
                    </nav>

                    <section class="enterprise-filter-bar route-filter-row" aria-label="Report run filters">
                        <label>
                            <span>"Report"</span>
                            <select
                                aria-label="Report"
                                prop:value=move || selected_report_key.get()
                                on:change=move |event| {
                                    selected_report_key.set(event_target_value(&event));
                                    selected_run.set(None);
                                }
                            >
                                <option value="">"Select report"</option>
                                {move || reports.get().into_iter().map(|report| view! {
                                    <option value=report.report_key.clone() disabled=!report.available>
                                        {format!("{}{}", report.title, if report.available { "" } else { " (restricted)" })}
                                    </option>
                                }).collect_view()}
                            </select>
                        </label>
                        <label>
                            <span>"Date from"</span>
                            <input
                                aria-label="Date from"
                                type="date"
                                prop:value=move || date_from.get()
                                on:input=move |event| date_from.set(event_target_value(&event))
                            />
                        </label>
                        <label>
                            <span>"Date to"</span>
                            <input
                                aria-label="Date to"
                                type="date"
                                prop:value=move || date_to.get()
                                on:input=move |event| date_to.set(event_target_value(&event))
                            />
                        </label>
                        <label>
                            <span>"Optional filters"</span>
                            <input
                                aria-label="Optional JSON filters"
                                placeholder=r#"{"customer":"Acme"}"#
                                prop:value=move || filters_json.get()
                                on:input=move |event| filters_json.set(event_target_value(&event))
                            />
                        </label>
                        <button type="button" class="secondary-action" on:click=move |_| refresh_nonce.update(|value| *value += 1)>"Refresh"</button>
                    </section>

                    {move || feedback.get().map(|message| view! {
                        <p class="inspector-guidance">{message}</p>
                    })}
                    <p class="inspector-guidance">{run_feedback}</p>

                    {move || if loading.get() {
                        view! { <div class="preview-message">"Loading reporting catalog"</div> }.into_view()
                    } else {
                        view! {
                            <div class="table-wrap enterprise-work-table-region" aria-label="Reporting catalog and run history">
                                <table class="enterprise-work-table">
                                    <thead>
                                        <tr>
                                            <th>"Report"</th>
                                            <th>"Sources"</th>
                                            <th>"Required Filters"</th>
                                            <th>"Last Run"</th>
                                            <th>"State"</th>
                                            <th>"Formats"</th>
                                            <th>"Redaction"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {move || reporting_visible_rows(&active_tab.get(), &reports.get(), &recent_runs.get()).into_iter().map(|row| {
                                            let row_key_for_selected = row.report_key.clone();
                                            let row_key_for_click = row.report_key.clone();
                                            let run_id_for_click = row.run_id.clone();
                                            view! {
                                                <tr
                                                    class="route-backed-record"
                                                    aria-selected=move || selected_report_key.get() == row_key_for_selected
                                                    on:click=move |_| {
                                                        selected_report_key.set(row_key_for_click.clone());
                                                        if let Some(id) = run_id_for_click.clone() {
                                                            fetch_reporting_run(id, selected_run, feedback);
                                                        }
                                                    }
                                                >
                                                    <td>{row.title}</td>
                                                    <td>{row.source_summary}</td>
                                                    <td>{row.required_filters}</td>
                                                    <td>{row.last_run}</td>
                                                    <td>{row.state}</td>
                                                    <td>{row.formats}</td>
                                                    <td>{row.redaction}</td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        }.into_view()
                    }}
                </section>

                <aside class="inspector enterprise-right-inspector" aria-label="Reporting inspector">
                    <div class="inspector-header">
                        <div>
                            <p class="eyebrow">"Run Metadata"</p>
                            <h2>{move || selected_run.get().map(|run| run.report_title).unwrap_or_else(|| "Select a report".to_string())}</h2>
                        </div>
                    </div>
                    {move || reporting_inspector(selected_report.get(), selected_run.get(), permissions.get())}
                </aside>
            </section>
        </section>
    }
}

fn fetch_reporting_run(
    run_id: String,
    selected_run: RwSignal<Option<ReportingRun>>,
    feedback: RwSignal<Option<String>>,
) {
    spawn_local(async move {
        match Request::get(&reporting_run_detail_route(&run_id)).send().await {
            Ok(response) if response.ok() => match response.json::<ReportingRunResponse>().await {
                Ok(payload) => {
                    selected_run.set(payload.run);
                    feedback.set(None);
                }
                Err(_) => feedback.set(Some("Run detail unavailable".to_string())),
            },
            Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
            Err(_) => feedback.set(Some("Run detail unavailable".to_string())),
        }
    });
}

fn reporting_inspector(
    report: Option<ReportingDefinition>,
    run: Option<ReportingRun>,
    permissions: ReportingPermissions,
) -> View {
    let report_rows = report.as_ref().map(reporting_report_rows).unwrap_or_default();
    let run_rows = run.as_ref().map(reporting_run_rows).unwrap_or_default();
    let export_formats = run
        .as_ref()
        .map(|run| run.export_formats.clone())
        .unwrap_or_default();
    let export_ready = run.as_ref().is_some_and(|run| run.export_ready);
    let run_id = run.as_ref().map(|run| run.run_id.clone()).unwrap_or_default();

    view! {
        <section class="inspector-panel">
            <h3>"Report"</h3>
            <dl class="inspector-list">
                {report_rows.into_iter().map(|(label, value)| view! {
                    <div><dt>{label}</dt><dd>{value}</dd></div>
                }).collect_view()}
            </dl>
            <h3>"Snapshot"</h3>
            <dl class="inspector-list">
                {run_rows.into_iter().map(|(label, value)| view! {
                    <div><dt>{label}</dt><dd>{value}</dd></div>
                }).collect_view()}
            </dl>
            <h3>"Exports"</h3>
            <div class="grid-tools enterprise-filter-bar">
                {export_formats.into_iter().map(|format| {
                    let route = reporting_export_route(&run_id, &format);
                    let disabled = !permissions.can_export || !export_ready || run_id.is_empty();
                    view! {
                        <button
                            type="button"
                            class="secondary-action"
                            disabled=disabled
                            aria-disabled=disabled.to_string()
                            on:click=move |_| {
                                if !disabled {
                                    if let Some(window) = web_sys::window() {
                                        let _ = window.location().set_href(&route);
                                    }
                                }
                            }
                        >
                            {format!("Export {}", format.to_ascii_uppercase())}
                        </button>
                    }
                }).collect_view()}
            </div>
            <p class="inspector-guidance">{reporting_export_guidance(permissions.can_export, export_ready, run_id.is_empty())}</p>
        </section>
    }.into_view()
}

#[derive(Clone, Debug, PartialEq)]
struct ReportingTableRow {
    report_key: String,
    run_id: Option<String>,
    title: String,
    source_summary: String,
    required_filters: String,
    last_run: String,
    state: String,
    formats: String,
    redaction: String,
}

fn reporting_visible_rows(
    active_tab: &str,
    reports: &[ReportingDefinition],
    runs: &[ReportingRun],
) -> Vec<ReportingTableRow> {
    if active_tab == "Run History" || active_tab == "Export Ready" {
        return runs
            .iter()
            .filter(|run| active_tab != "Export Ready" || run.export_ready)
            .map(|run| ReportingTableRow {
                report_key: run.report_key.clone(),
                run_id: Some(run.run_id.clone()),
                title: run.report_title.clone(),
                source_summary: reporting_snapshot_source_summary(&run.result_snapshot),
                required_filters: format!("{} to {}", run.date_from, run.date_to),
                last_run: compact_reporting_timestamp(run.completed_at.as_deref().unwrap_or(&run.created_at)),
                state: run.status.clone(),
                formats: joined_or_dash(&run.export_formats),
                redaction: run.redaction_state.clone(),
            })
            .collect();
    }

    reports
        .iter()
        .filter(|report| active_tab != "Restricted" || report.restricted)
        .map(|report| {
            let latest = runs.iter().find(|run| run.report_key == report.report_key);
            ReportingTableRow {
                report_key: report.report_key.clone(),
                run_id: latest.map(|run| run.run_id.clone()),
                title: report.title.clone(),
                source_summary: report.source_summary.clone(),
                required_filters: joined_or_dash(&report.required_filters),
                last_run: latest
                    .map(|run| compact_reporting_timestamp(run.completed_at.as_deref().unwrap_or(&run.created_at)))
                    .unwrap_or_else(|| "-".to_string()),
                state: if report.available { "Available" } else { "Restricted" }.to_string(),
                formats: joined_or_dash(&report.supported_formats),
                redaction: if report.restricted { "financial restricted" } else { "standard" }.to_string(),
            }
        })
        .collect()
}

fn reporting_report_rows(report: &ReportingDefinition) -> Vec<(String, String)> {
    vec![
        ("Report".to_string(), report.title.clone()),
        ("Key".to_string(), report.report_key.clone()),
        ("Sources".to_string(), report.source_summary.clone()),
        ("Required filters".to_string(), joined_or_dash(&report.required_filters)),
        ("Formats".to_string(), joined_or_dash(&report.supported_formats)),
        ("Availability".to_string(), if report.available { "Available" } else { "Restricted" }.to_string()),
        ("Description".to_string(), report.description.clone()),
    ]
}

fn reporting_run_rows(run: &ReportingRun) -> Vec<(String, String)> {
    vec![
        ("Run ID".to_string(), run.run_id.clone()),
        ("Status".to_string(), run.status.clone()),
        ("Date range".to_string(), format!("{} to {}", run.date_from, run.date_to)),
        ("Rows".to_string(), run.row_count.to_string()),
        ("Redaction".to_string(), run.redaction_state.clone()),
        ("Generated from".to_string(), reporting_snapshot_source_summary(&run.result_snapshot)),
        ("Completed".to_string(), compact_reporting_timestamp(run.completed_at.as_deref().unwrap_or(&run.created_at))),
        ("Error".to_string(), run.error_code.clone().unwrap_or_else(|| "-".to_string())),
    ]
}

fn reporting_catalog_route(include_runs: bool) -> String {
    format!("{REPORTING_CATALOG_ROUTE}?include_runs={include_runs}")
}

fn reporting_run_detail_route(run_id: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/runs/{run_id}")
}

fn reporting_export_route(run_id: &str, format: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/runs/{run_id}/export?format={format}")
}

fn reporting_filter_payload(input: &str) -> Result<Option<Value>, &'static str> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    serde_json::from_str::<Value>(trimmed)
        .map(Some)
        .map_err(|_| "finance_report_filter_invalid")
}

fn reporting_run_disabled(
    report: Option<&ReportingDefinition>,
    date_from: &str,
    date_to: &str,
    filters_json: &str,
    permissions: &ReportingPermissions,
    running: bool,
) -> Option<&'static str> {
    if running {
        return Some("Report run already in progress");
    }
    let Some(report) = report else {
        return Some("Select a report before running");
    };
    if !permissions.can_run {
        return Some("Report run permission required");
    }
    if !report.available {
        return Some("Restricted report permission required");
    }
    if !reporting_date_is_valid(date_from) || !reporting_date_is_valid(date_to) {
        return Some("Date from and date to are required");
    }
    if date_to < date_from {
        return Some("Date to must be on or after date from");
    }
    if reporting_filter_payload(filters_json).is_err() {
        return Some(reporting_error_message("finance_report_filter_invalid"));
    }
    None
}

fn reporting_date_is_valid(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
}

fn reporting_run_idempotency_key(report_key: &str, date_from: &str, date_to: &str) -> String {
    let millis = js_sys::Date::now() as u64;
    format!("reporting-run-{report_key}-{date_from}-{date_to}-{millis}")
}

fn reporting_status_error_code(status: u16) -> String {
    match status {
        400 => "finance_report_invalid_date_range",
        401 => "authentication_required",
        403 => "finance_report_restricted",
        404 => "finance_report_run_not_found",
        408 => "finance_report_timeout",
        409 => "finance_report_idempotency_conflict",
        413 => "finance_report_row_limit_exceeded",
        429 => "finance_report_rate_limited",
        _ => "finance_report_run_failed",
    }
    .to_string()
}

fn reporting_error_message(code: &str) -> &'static str {
    match code {
        "authentication_required" => "Sign in is required for reporting",
        "missing_company_scope" => "Company scope is required for reporting",
        "forbidden" => "Reporting permission required",
        "finance_csrf_required" => "Refresh reporting and try again",
        "finance_idempotency_required" => "Reporting request token required",
        "finance_report_idempotency_conflict" => "Reporting request token was reused with different filters",
        "finance_report_not_found" => "Report not found",
        "finance_report_run_not_found" => "Report run not found",
        "finance_report_invalid_date_range" => "Enter a valid reporting date range",
        "finance_report_date_range_too_broad" => "Reporting date range is too broad",
        "finance_report_restricted" => "Restricted finance permission required",
        "finance_report_export_not_permitted" => "Report export permission required",
        "finance_report_export_format_unsupported" => "Report export format is not supported",
        "finance_report_expired_export_blocked" => "Expired report runs cannot be exported",
        "finance_report_rate_limited" => "Reporting is receiving too many requests",
        "finance_report_timeout" => "Report run timed out safely",
        "finance_report_row_limit_exceeded" => "Report result is too large",
        "finance_report_source_row_limit_exceeded" => "Report source range is too large",
        "finance_report_filter_invalid" => "Optional filters must be valid JSON",
        "finance_report_limit_invalid" => "Run history page size is invalid",
        "finance_report_status_invalid" => "Run history status filter is invalid",
        "finance_report_cursor_invalid" => "Run history cursor is invalid",
        "finance_report_run_failed" => "Report run failed",
        "finance_report_export_failed" => "Report export failed",
        "finance_report_audit_failed" => "Reporting audit failed; no report was delivered",
        "database_unconfigured" => "Reporting storage is unavailable",
        _ => "Reporting is temporarily unavailable",
    }
}

fn reporting_export_guidance(can_export: bool, export_ready: bool, missing_run: bool) -> &'static str {
    if missing_run {
        "Run or select a report before exporting"
    } else if !can_export {
        "Report export permission required"
    } else if !export_ready {
        "Report export is not ready"
    } else {
        "Export uses the selected run snapshot and reporting redaction policy"
    }
}

fn reporting_snapshot_source_summary(snapshot: &Value) -> String {
    let Some(generated_from) = snapshot.get("generated_from").and_then(Value::as_object) else {
        return "-".to_string();
    };
    let mut parts = generated_from
        .iter()
        .map(|(key, value)| format!("{}={}", key, reporting_value_label(value)))
        .collect::<Vec<_>>();
    parts.sort();
    parts.join(", ")
}

fn reporting_value_label(value: &Value) -> String {
    value
        .as_i64()
        .map(|value| value.to_string())
        .or_else(|| value.as_str().map(str::to_string))
        .unwrap_or_else(|| value.to_string())
}

fn joined_or_dash(values: &[String]) -> String {
    if values.is_empty() {
        "-".to_string()
    } else {
        values.join(", ")
    }
}

fn compact_reporting_timestamp(value: &str) -> String {
    value
        .split_once('.')
        .map(|(prefix, _)| prefix)
        .unwrap_or(value)
        .replace('T', " ")
        .replace('Z', "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reporting_routes_cover_catalog_run_detail_and_export() {
        assert_eq!(reporting_catalog_route(true), "/api/finance/reports?include_runs=true");
        assert_eq!(
            reporting_run_detail_route("run-1"),
            "/api/finance/reports/runs/run-1"
        );
        assert_eq!(
            reporting_export_route("run-1", "csv"),
            "/api/finance/reports/runs/run-1/export?format=csv"
        );
    }

    #[test]
    fn reporting_run_controls_require_report_dates_permissions_and_json_filters() {
        let report = ReportingDefinition {
            report_key: "margin_summary".to_string(),
            title: "Margin Summary".to_string(),
            available: true,
            ..ReportingDefinition::default()
        };
        let permissions = ReportingPermissions {
            can_run: true,
            can_export: true,
            can_view_restricted: true,
        };

        assert_eq!(
            reporting_run_disabled(Some(&report), "", "2026-06-30", "", &permissions, false),
            Some("Date from and date to are required")
        );
        assert_eq!(
            reporting_run_disabled(
                Some(&report),
                "2026-07-01",
                "2026-06-30",
                "",
                &permissions,
                false
            ),
            Some("Date to must be on or after date from")
        );
        assert_eq!(
            reporting_run_disabled(
                Some(&report),
                "2026-06-01",
                "2026-06-30",
                "{bad",
                &permissions,
                false
            ),
            Some("Optional filters must be valid JSON")
        );
        assert_eq!(
            reporting_run_disabled(
                Some(&report),
                "2026-06-01",
                "2026-06-30",
                r#"{"customer":"Acme"}"#,
                &permissions,
                false
            ),
            None
        );
    }

    #[test]
    fn reporting_page_source_contains_route_backed_run_and_export_controls() {
        let source = include_str!("reporting.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "Request::get(&reporting_catalog_route(true))",
            "Request::post(&route)",
            "x-sabertms-csrf",
            "finance.v1",
            "idempotency-key",
            "Run Report",
            "Date from",
            "Date to",
            "Optional JSON filters",
            "GET /api/finance/reports",
            "POST /api/finance/reports/:report_key/run",
            "GET /api/finance/reports/runs/:run_id",
            "GET /api/finance/reports/runs/:run_id/export",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing Reporting page production control {required}"
            );
        }
    }

    #[test]
    fn reporting_error_copy_is_operator_safe() {
        for (code, expected) in [
            ("authentication_required", "Sign in is required for reporting"),
            ("missing_company_scope", "Company scope is required for reporting"),
            ("forbidden", "Reporting permission required"),
            ("finance_csrf_required", "Refresh reporting and try again"),
            ("finance_idempotency_required", "Reporting request token required"),
            ("finance_report_idempotency_conflict", "Reporting request token was reused with different filters"),
            ("finance_report_not_found", "Report not found"),
            ("finance_report_run_not_found", "Report run not found"),
            ("finance_report_invalid_date_range", "Enter a valid reporting date range"),
            ("finance_report_date_range_too_broad", "Reporting date range is too broad"),
            ("finance_report_restricted", "Restricted finance permission required"),
            ("finance_report_export_not_permitted", "Report export permission required"),
            ("finance_report_export_format_unsupported", "Report export format is not supported"),
            ("finance_report_expired_export_blocked", "Expired report runs cannot be exported"),
            ("finance_report_rate_limited", "Reporting is receiving too many requests"),
            ("finance_report_timeout", "Report run timed out safely"),
            ("finance_report_row_limit_exceeded", "Report result is too large"),
            ("finance_report_source_row_limit_exceeded", "Report source range is too large"),
            ("finance_report_filter_invalid", "Optional filters must be valid JSON"),
            ("finance_report_limit_invalid", "Run history page size is invalid"),
            ("finance_report_status_invalid", "Run history status filter is invalid"),
            ("finance_report_cursor_invalid", "Run history cursor is invalid"),
            ("finance_report_run_failed", "Report run failed"),
            ("finance_report_export_failed", "Report export failed"),
            ("finance_report_audit_failed", "Reporting audit failed; no report was delivered"),
            ("database_unconfigured", "Reporting storage is unavailable"),
        ] {
            let copy = reporting_error_message(code);
            assert_eq!(copy, expected);
            for forbidden in [
                "SQL",
                "stack trace",
                "provider payload",
                "credential",
                "token",
                "cookie",
                "authorization",
                "debug",
            ] {
                assert!(
                    !copy.to_ascii_lowercase().contains(&forbidden.to_ascii_lowercase()),
                    "unsafe reporting copy for {code}: {copy}"
                );
            }
        }
    }
}
