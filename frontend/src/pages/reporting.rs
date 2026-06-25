use gloo_net::http::Request;
use leptos::*;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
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
    #[serde(default)]
    support_metadata: Value,
    #[serde(default)]
    version_metadata: Value,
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
struct ReportingMetricDefinition {
    metric_key: String,
    label: String,
    business_definition: String,
    calculation_rule: String,
    source_tables: String,
    freshness: String,
    owner: String,
    caveats: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingMetricsResponse {
    #[serde(default)]
    metrics: Vec<ReportingMetricDefinition>,
    #[serde(default)]
    source_lineage: Value,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingReconciliationResponse {
    #[serde(default)]
    reconciliation: Value,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingAuditTimelineResponse {
    #[serde(default)]
    events: Vec<Value>,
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
    lifecycle: Value,
    #[serde(default)]
    failure: Value,
    #[serde(default)]
    progress: Value,
    #[serde(default)]
    export_review: Value,
    #[serde(default)]
    trust: Value,
    #[serde(default)]
    freshness: Value,
    #[serde(default)]
    recovery: Value,
    #[serde(default)]
    support_id: String,
    created_by_user_id: Option<String>,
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

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingPreset {
    preset_id: String,
    name: String,
    report_key: String,
    #[serde(default)]
    filters: Value,
    date_from: Option<String>,
    date_to: Option<String>,
    format: String,
    shared: bool,
    owned_by_current_user: bool,
    last_used_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingPresetsResponse {
    #[serde(default)]
    presets: Vec<ReportingPreset>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingPresetResponse {
    preset: ReportingPreset,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingSchedule {
    schedule_id: String,
    name: String,
    report_key: String,
    recurrence: String,
    timezone: String,
    paused: bool,
    last_failure_code: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingSchedulesResponse {
    #[serde(default)]
    schedules: Vec<ReportingSchedule>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingScheduleResponse {
    schedule: ReportingSchedule,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingSubscription {
    subscription_id: String,
    name: String,
    report_key: Option<String>,
    event_type: String,
    target_scope: String,
    enabled: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingSubscriptionsResponse {
    #[serde(default)]
    subscriptions: Vec<ReportingSubscription>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingSubscriptionResponse {
    subscription: ReportingSubscription,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingExportFile {
    export_id: String,
    run_id: String,
    report_title: String,
    format: String,
    file_size_bytes: usize,
    generated_at: Option<String>,
    expires_at: Option<String>,
    generated_by_user_id: Option<String>,
    redaction_state: String,
    download_ready: bool,
    revoked: bool,
    download_route: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingExportsResponse {
    #[serde(default)]
    exports: Vec<ReportingExportFile>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingExportResponse {
    export: ReportingExportFile,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingExportReviewResponse {
    #[serde(default)]
    review: Value,
    run: Option<ReportingRun>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ReportingExportAction {
    Revoke,
    Regenerate,
}

#[derive(Clone, Debug, Serialize)]
struct ReportingExportReviewRequest {
    reason: Option<String>,
    external_recipients: Option<Vec<String>>,
}

#[derive(Clone, Debug, Serialize)]
struct ReportingExportReviewDecisionRequest {
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingShare {
    share_id: String,
    resource_kind: String,
    resource_id: String,
    target_scope: String,
    target_ref: String,
    permission_level: String,
    expires_at: Option<String>,
    access_review_state: String,
    revoked: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingSharesResponse {
    #[serde(default)]
    shares: Vec<ReportingShare>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct ReportingShareResponse {
    share: ReportingShare,
}

#[derive(Clone, Debug, Serialize)]
struct ReportingShareRequest {
    resource_kind: Option<String>,
    resource_id: Option<String>,
    target_scope: Option<String>,
    target_ref: Option<String>,
    permission_level: Option<String>,
    access_review_state: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
struct ReportingRunRequest {
    date_from: String,
    date_to: String,
    filters: Option<Value>,
    format: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
struct ReportingPresetRequest {
    name: Option<String>,
    report_key: Option<String>,
    date_from: Option<String>,
    date_to: Option<String>,
    filters: Option<Value>,
    format: Option<String>,
    shared: Option<bool>,
}

#[derive(Clone, Debug, Serialize)]
struct ReportingScheduleRequest {
    name: Option<String>,
    report_key: Option<String>,
    filters: Option<Value>,
    recurrence: Option<String>,
    timezone: Option<String>,
    recipients: Option<Value>,
    format: Option<String>,
    paused: Option<bool>,
}

#[derive(Clone, Debug, Serialize)]
struct ReportingSubscriptionRequest {
    name: Option<String>,
    report_key: Option<String>,
    event_type: Option<String>,
    threshold: Option<Value>,
    target_scope: Option<String>,
    enabled: Option<bool>,
}

#[component]
pub fn ReportingPage() -> impl IntoView {
    let reports = create_rw_signal(Vec::<ReportingDefinition>::new());
    let recent_runs = create_rw_signal(Vec::<ReportingRun>::new());
    let presets = create_rw_signal(Vec::<ReportingPreset>::new());
    let schedules = create_rw_signal(Vec::<ReportingSchedule>::new());
    let subscriptions = create_rw_signal(Vec::<ReportingSubscription>::new());
    let export_files = create_rw_signal(Vec::<ReportingExportFile>::new());
    let shares = create_rw_signal(Vec::<ReportingShare>::new());
    let selected_report_key = create_rw_signal(String::new());
    let selected_run = create_rw_signal(None::<ReportingRun>);
    let permissions = create_rw_signal(ReportingPermissions::default());
    let selected_metrics = create_rw_signal(Vec::<ReportingMetricDefinition>::new());
    let reconciliation = create_rw_signal(Value::Null);
    let audit_events = create_rw_signal(Vec::<Value>::new());
    let catalog_search = create_rw_signal(String::new());
    let catalog_category_filter = create_rw_signal(String::new());
    let favorite_report_keys = create_rw_signal(Vec::<String>::new());
    let preset_name = create_rw_signal(String::new());
    let preset_shared = create_rw_signal(false);
    let export_review_confirmed = create_rw_signal(false);
    let selected_export_columns = create_rw_signal(Vec::<String>::new());
    let schedule_name = create_rw_signal(String::new());
    let schedule_recurrence = create_rw_signal("monthly".to_string());
    let subscription_name = create_rw_signal(String::new());
    let subscription_event_type = create_rw_signal("failed".to_string());
    let subscription_target_scope = create_rw_signal("user".to_string());
    let share_target_ref = create_rw_signal(String::new());
    let share_target_scope = create_rw_signal("team".to_string());
    let share_permission_level = create_rw_signal("view".to_string());
    let date_from = create_rw_signal(String::new());
    let date_to = create_rw_signal(String::new());
    let filter_customer = create_rw_signal(String::new());
    let filter_carrier = create_rw_signal(String::new());
    let filter_load_status = create_rw_signal(String::new());
    let filter_mode = create_rw_signal(String::new());
    let filter_office = create_rw_signal(String::new());
    let filter_include_archived = create_rw_signal(false);
    let advanced_filters_json = create_rw_signal(String::new());
    let loading = create_rw_signal(true);
    let running = create_rw_signal(false);
    let feedback = create_rw_signal(None::<String>);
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
                            match Request::get(&reporting_presets_route()).send().await {
                                Ok(response) if response.ok() => {
                                    if let Ok(payload) = response.json::<ReportingPresetsResponse>().await {
                                        presets.set(payload.presets);
                                    }
                                }
                                _ => presets.set(Vec::new()),
                            }
                            match Request::get(&reporting_schedules_route()).send().await {
                                Ok(response) if response.ok() => {
                                    if let Ok(payload) = response.json::<ReportingSchedulesResponse>().await {
                                        schedules.set(payload.schedules);
                                    }
                                }
                                _ => schedules.set(Vec::new()),
                            }
                            match Request::get(&reporting_subscriptions_route()).send().await {
                                Ok(response) if response.ok() => {
                                    if let Ok(payload) = response.json::<ReportingSubscriptionsResponse>().await {
                                        subscriptions.set(payload.subscriptions);
                                    }
                                }
                                _ => subscriptions.set(Vec::new()),
                            }
                            match Request::get(&reporting_exports_route()).send().await {
                                Ok(response) if response.ok() => {
                                    if let Ok(payload) = response.json::<ReportingExportsResponse>().await {
                                        export_files.set(payload.exports);
                                    }
                                }
                                _ => export_files.set(Vec::new()),
                            }
                            match Request::get(&reporting_shares_route()).send().await {
                                Ok(response) if response.ok() => {
                                    if let Ok(payload) = response.json::<ReportingSharesResponse>().await {
                                        shares.set(payload.shares);
                                    }
                                }
                                _ => shares.set(Vec::new()),
                            }
                            match Request::get(&reporting_reconciliation_route()).send().await {
                                Ok(response) if response.ok() => {
                                    if let Ok(payload) = response.json::<ReportingReconciliationResponse>().await {
                                        reconciliation.set(payload.reconciliation);
                                    }
                                }
                                _ => reconciliation.set(Value::Null),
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

    create_effect(move |_| {
        let report_key = selected_report_key.get();
        if report_key.is_empty() {
            selected_metrics.set(Vec::new());
            return;
        }
        spawn_local(async move {
            match Request::get(&reporting_metrics_route(&report_key)).send().await {
                Ok(response) if response.ok() => {
                    if let Ok(payload) = response.json::<ReportingMetricsResponse>().await {
                        selected_metrics.set(payload.metrics);
                    }
                }
                _ => selected_metrics.set(Vec::new()),
            }
        });
    });

    create_effect(move |_| {
        let run_id = selected_run.get().map(|run| run.run_id).unwrap_or_default();
        if run_id.is_empty() {
            audit_events.set(Vec::new());
            return;
        }
        spawn_local(async move {
            match Request::get(&reporting_run_audit_route(&run_id)).send().await {
                Ok(response) if response.ok() => {
                    if let Ok(payload) = response.json::<ReportingAuditTimelineResponse>().await {
                        audit_events.set(payload.events);
                    }
                }
                _ => audit_events.set(Vec::new()),
            }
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
            &advanced_filters_json.get(),
            permissions.get().can_view_restricted,
            reporting_filter_control_error(
                &filter_customer.get(),
                &filter_carrier.get(),
                &filter_office.get(),
            ),
            &permissions.get(),
            running.get(),
        )
        .is_some()
    };

    let run_feedback = create_memo(move |_| {
        reporting_run_disabled(
            selected_report.get().as_ref(),
            &date_from.get(),
            &date_to.get(),
            &advanced_filters_json.get(),
            permissions.get().can_view_restricted,
            reporting_filter_control_error(
                &filter_customer.get(),
                &filter_carrier.get(),
                &filter_office.get(),
            ),
            &permissions.get(),
            running.get(),
        )
        .unwrap_or("Ready to run report")
        .to_string()
    });

    let run_report = move |_| {
        let Some(report) = selected_report.get() else {
            feedback.set(Some("Select a report before running".to_string()));
            return;
        };
        let filter_value = match reporting_filter_payload(
            &advanced_filters_json.get(),
            permissions.get_untracked().can_view_restricted,
            &filter_customer.get(),
            &filter_carrier.get(),
            &filter_load_status.get(),
            &filter_mode.get(),
            &filter_office.get(),
            filter_include_archived.get(),
        ) {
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
            &advanced_filters_json.get(),
            permissions.get().can_view_restricted,
            reporting_filter_control_error(
                &filter_customer.get(),
                &filter_carrier.get(),
                &filter_office.get(),
            ),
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
                                export_review_confirmed.set(false);
                                recent_runs.update(|runs| {
                                    runs.retain(|existing| existing.run_id != run.run_id);
                                    runs.insert(0, run);
                                });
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
                    <p>"Run finance reports, review recent results, and export approved snapshots."</p>
                </div>
                <button
                    class="secondary-action"
                    type="button"
                    on:click=move |_| refresh_nonce.update(|value| *value += 1)
                >
                    "Refresh"
                </button>
            </header>

            <section class="reporting-runner-workflow" aria-label="Report runner workflow">
                <article class="reporting-workflow-step">
                    <span>"1"</span>
                    <strong>"Choose report"</strong>
                    <p>{move || selected_report.get().map(|report| report.title).unwrap_or_else(|| "Select an available report".to_string())}</p>
                </article>
                <article class="reporting-workflow-step">
                    <span>"2"</span>
                    <strong>"Set filters"</strong>
                    <p>{move || if date_from.get().is_empty() || date_to.get().is_empty() { "Required dates need values".to_string() } else { format!("{} to {}", date_from.get(), date_to.get()) }}</p>
                </article>
                <article class="reporting-workflow-step">
                    <span>"3"</span>
                    <strong>"Run report"</strong>
                    <p>{move || run_feedback.get()}</p>
                </article>
                <article class="reporting-workflow-step">
                    <span>"4"</span>
                    <strong>"Review and export"</strong>
                    <p>{move || selected_run.get().map(|run| if run.export_ready { "Selected run is export ready".to_string() } else { format!("Selected run is {}", run.status) }).unwrap_or_else(|| "Run or select a report result".to_string())}</p>
                </article>
            </section>

            <section class="reporting-state-model" aria-label="Report run state model">
                <div>
                    <p class="eyebrow">"Current state"</p>
                    <strong>{move || reporting_workspace_state_label(selected_report.get().as_ref(), &date_from.get(), &date_to.get(), &permissions.get(), running.get(), selected_run.get().as_ref())}</strong>
                    <span>{move || reporting_workspace_state_action(selected_report.get().as_ref(), &date_from.get(), &date_to.get(), &permissions.get(), running.get(), selected_run.get().as_ref())}</span>
                </div>
                <ul>
                    {["Ready", "Missing Required Filters", "Permission Denied", "Export Restricted", "Running", "Failed", "Complete", "Expired", "Retained"].into_iter().map(|state| view! {
                        <li>{state}</li>
                    }).collect_view()}
                </ul>
            </section>
            <section class="reporting-trust-panel" aria-label="Reconciliation and trust indicators">
                <div>
                    <p class="eyebrow">"Trust"</p>
                    <strong>{move || reporting_reconciliation_text(&reconciliation.get(), "confidence_state")}</strong>
                    <span>{move || format!("Last reconciled {}", reporting_reconciliation_text(&reconciliation.get(), "last_reconciled_at"))}</span>
                </div>
                <dl>
                    <div><dt>"Freshness"</dt><dd>{move || reporting_reconciliation_text(&reconciliation.get(), "source_freshness")}</dd></div>
                    <div><dt>"Rows"</dt><dd>{move || reporting_reconciliation_text(&reconciliation.get(), "row_count")}</dd></div>
                    <div><dt>"Warnings"</dt><dd>{move || reporting_reconciliation_warnings(&reconciliation.get())}</dd></div>
                    <div><dt>"Source cutoff"</dt><dd>{move || reporting_reconciliation_text(&reconciliation.get(), "source_cutoff")}</dd></div>
                </dl>
            </section>

            <section class="feature-layout">
                <section class="work-area">
                    <section class="enterprise-filter-bar route-filter-row reporting-report-picker-area" aria-label="Report run filters">
                        <label>
                            <span>"Report"</span>
                            <select
                                aria-label="Report"
                                prop:value=move || selected_report_key.get()
                                on:change=move |event| {
                                    selected_report_key.set(event_target_value(&event));
                                    selected_run.set(None);
                                    export_review_confirmed.set(false);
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
                        <label class="reporting-date-field">
                            <span class="reporting-required-label">"Date from" <strong>"Required"</strong></span>
                            <input
                                aria-label="Date from"
                                aria-describedby="reporting-date-from-error"
                                aria-invalid=move || reporting_date_from_error(&date_from.get(), &date_to.get()).is_some().to_string()
                                required=true
                                type="date"
                                prop:value=move || date_from.get()
                                on:input=move |event| date_from.set(event_target_value(&event))
                            />
                            <p id="reporting-date-from-error" class="reporting-date-validation" aria-live="polite">
                                {move || reporting_date_from_error(&date_from.get(), &date_to.get()).unwrap_or("Date from ready")}
                            </p>
                        </label>
                        <label class="reporting-date-field">
                            <span class="reporting-required-label">"Date to" <strong>"Required"</strong></span>
                            <input
                                aria-label="Date to"
                                aria-describedby="reporting-date-to-error"
                                aria-invalid=move || reporting_date_to_error(&date_from.get(), &date_to.get()).is_some().to_string()
                                required=true
                                type="date"
                                prop:value=move || date_to.get()
                                on:input=move |event| date_to.set(event_target_value(&event))
                            />
                            <p id="reporting-date-to-error" class="reporting-date-validation" aria-live="polite">
                                {move || reporting_date_to_error(&date_from.get(), &date_to.get()).unwrap_or("Date to ready")}
                            </p>
                        </label>
                        <div class="reporting-date-shortcuts" aria-label="Date shortcuts">
                            {["Today", "This Week", "This Month", "Last 30 Days", "Quarter", "Year To Date"].into_iter().map(|label| {
                                let shortcut = reporting_date_shortcut_key(label);
                                view! {
                                    <button
                                        type="button"
                                        class="secondary-action"
                                        on:click=move |_| reporting_apply_date_shortcut(shortcut, date_from, date_to)
                                    >
                                        {label}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                        <div class="reporting-filter-controls" aria-label="Optional report filters">
                            <label>
                                <span>"Customer"</span>
                                <input
                                    aria-label="Customer filter"
                                    placeholder="Customer name or code"
                                    prop:value=move || filter_customer.get()
                                    on:input=move |event| filter_customer.set(event_target_value(&event))
                                />
                            </label>
                            <label>
                                <span>"Carrier"</span>
                                <input
                                    aria-label="Carrier filter"
                                    placeholder="Carrier name or code"
                                    prop:value=move || filter_carrier.get()
                                    on:input=move |event| filter_carrier.set(event_target_value(&event))
                                />
                            </label>
                            <label>
                                <span>"Load status"</span>
                                <select
                                    aria-label="Load status filter"
                                    prop:value=move || filter_load_status.get()
                                    on:change=move |event| filter_load_status.set(event_target_value(&event))
                                >
                                    <option value="">"Any status"</option>
                                    <option value="open">"Open"</option>
                                    <option value="covered">"Covered"</option>
                                    <option value="dispatched">"Dispatched"</option>
                                    <option value="delivered">"Delivered"</option>
                                    <option value="invoiced">"Invoiced"</option>
                                    <option value="paid">"Paid"</option>
                                    <option value="cancelled">"Cancelled"</option>
                                </select>
                            </label>
                            <label>
                                <span>"Mode"</span>
                                <select
                                    aria-label="Mode filter"
                                    prop:value=move || filter_mode.get()
                                    on:change=move |event| filter_mode.set(event_target_value(&event))
                                >
                                    <option value="">"Any mode"</option>
                                    <option value="truckload">"Truckload"</option>
                                    <option value="ltl">"LTL"</option>
                                    <option value="intermodal">"Intermodal"</option>
                                    <option value="drayage">"Drayage"</option>
                                </select>
                            </label>
                            <label>
                                <span>"Office / Team"</span>
                                <input
                                    aria-label="Office or team filter"
                                    placeholder="Office or team"
                                    prop:value=move || filter_office.get()
                                    on:input=move |event| filter_office.set(event_target_value(&event))
                                />
                            </label>
                            <label>
                                <span>"Archived"</span>
                                <select
                                    aria-label="Include archived loads"
                                    prop:value=move || if filter_include_archived.get() { "true".to_string() } else { "false".to_string() }
                                    on:change=move |event| filter_include_archived.set(event_target_value(&event) == "true")
                                >
                                    <option value="false">"Active only"</option>
                                    <option value="true">"Include archived"</option>
                                </select>
                            </label>
                            <p class="reporting-filter-validation" aria-live="polite">
                                {move || reporting_filter_control_error(&filter_customer.get(), &filter_carrier.get(), &filter_office.get()).unwrap_or("Optional filters are ready")}
                            </p>
                        </div>
                        {move || if permissions.get().can_view_restricted {
                            view! {
                                <details class="enterprise-support-details reporting-advanced-filter-json">
                                    <summary>"Advanced JSON filters"</summary>
                                    <label>
                                        <span>"Raw filter JSON"</span>
                                        <input
                                            aria-label="Advanced JSON filters"
                                            placeholder=r#"{"customer":"Acme"}"#
                                            prop:value=move || advanced_filters_json.get()
                                            on:input=move |event| advanced_filters_json.set(event_target_value(&event))
                                        />
                                    </label>
                                </details>
                            }.into_view()
                        } else {
                            view! {}.into_view()
                        }}
                        <section class="reporting-presets-panel" aria-label="Saved report presets">
                            <div class="reporting-presets-header">
                                <div>
                                    <p class="eyebrow">"Saved presets"</p>
                                    <h3>"Repeat report setup"</h3>
                                </div>
                                <span>{move || format!("{} presets", presets.get().len())}</span>
                            </div>
                            <div class="reporting-preset-save-row">
                                <label>
                                    <span>"Preset name"</span>
                                    <input
                                        aria-label="Preset name"
                                        placeholder="Name this setup"
                                        prop:value=move || preset_name.get()
                                        on:input=move |event| preset_name.set(event_target_value(&event))
                                    />
                                </label>
                                <label>
                                    <span>"Visibility"</span>
                                    <select
                                        aria-label="Preset visibility"
                                        prop:value=move || if preset_shared.get() { "shared".to_string() } else { "private".to_string() }
                                        on:change=move |event| preset_shared.set(event_target_value(&event) == "shared")
                                    >
                                        <option value="private">"Private"</option>
                                        <option value="shared">"Shared"</option>
                                    </select>
                                </label>
                                <button
                                    type="button"
                                    class="secondary-action"
                                    disabled=move || preset_name.get().trim().is_empty() || selected_report_key.get().is_empty()
                                    on:click=move |_| save_reporting_preset(
                                        presets,
                                        feedback,
                                        preset_name,
                                        preset_shared,
                                        selected_report_key,
                                        date_from,
                                        date_to,
                                        advanced_filters_json,
                                        permissions,
                                        filter_customer,
                                        filter_carrier,
                                        filter_load_status,
                                        filter_mode,
                                        filter_office,
                                        filter_include_archived,
                                        selected_export_columns,
                                    )
                                >
                                    "Save Preset"
                                </button>
                            </div>
                            <div class="reporting-presets-list" role="list">
                                {move || if presets.get().is_empty() {
                                    view! {
                                        <article class="enterprise-empty-state reporting-presets-empty">
                                            <strong>"No saved presets"</strong>
                                            <p>"Save common report filters to restore them later."</p>
                                        </article>
                                    }.into_view()
                                } else {
                                    view! {
                                        <>
                                            {presets.get().into_iter().map(|preset| {
                                                let preset_for_apply = preset.clone();
                                                let preset_id_for_delete = preset.preset_id.clone();
                                                let preset_name_for_delete = preset.name.clone();
                                                view! {
                                                    <article class="reporting-preset-row" role="listitem">
                                                        <div>
                                                            <strong>{preset.name}</strong>
                                                            <span>{format!("{} - {}", reporting_report_title(&reports.get(), &preset.report_key), if preset.shared { "Shared" } else { "Private" })}</span>
                                                        </div>
                                                        <button
                                                            type="button"
                                                            class="secondary-action"
                                                            aria-label=format!("Apply preset {}", preset_for_apply.name)
                                                            on:click=move |_| apply_reporting_preset(
                                                                &preset_for_apply,
                                                                selected_report_key,
                                                                date_from,
                                                                date_to,
                                                                filter_customer,
                                                                filter_carrier,
                                                                filter_load_status,
                                                                filter_mode,
                                                                filter_office,
                                                                filter_include_archived,
                                                                advanced_filters_json,
                                                                selected_export_columns,
                                                                feedback,
                                                            )
                                                        >
                                                            "Apply"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="secondary-action"
                                                            aria-label=format!("Delete preset {}", preset_name_for_delete)
                                                            disabled=!preset.owned_by_current_user
                                                            on:click=move |_| delete_reporting_preset(presets, feedback, preset_id_for_delete.clone())
                                                        >
                                                            "Delete"
                                                        </button>
                                                    </article>
                                                }
                                            }).collect_view()}
                                        </>
                                    }.into_view()
                                }}
                            </div>
                        </section>
                        <section class="reporting-schedules-panel" aria-label="Scheduled reports">
                            <div class="reporting-presets-header">
                                <div>
                                    <p class="eyebrow">"Schedules"</p>
                                    <h3>"Recurring report delivery"</h3>
                                </div>
                                <span>{move || format!("{} schedules", schedules.get().len())}</span>
                            </div>
                            <div class="reporting-preset-save-row">
                                <label>
                                    <span>"Schedule name"</span>
                                    <input
                                        aria-label="Schedule name"
                                        placeholder="Name this schedule"
                                        prop:value=move || schedule_name.get()
                                        on:input=move |event| schedule_name.set(event_target_value(&event))
                                    />
                                </label>
                                <label>
                                    <span>"Recurrence"</span>
                                    <select
                                        aria-label="Schedule recurrence"
                                        prop:value=move || schedule_recurrence.get()
                                        on:change=move |event| schedule_recurrence.set(event_target_value(&event))
                                    >
                                        <option value="daily">"Daily"</option>
                                        <option value="weekly">"Weekly"</option>
                                        <option value="monthly">"Monthly"</option>
                                    </select>
                                </label>
                                <button
                                    type="button"
                                    class="secondary-action"
                                    disabled=move || schedule_name.get().trim().is_empty() || selected_report_key.get().is_empty()
                                    on:click=move |_| save_reporting_schedule(
                                        schedules,
                                        feedback,
                                        schedule_name,
                                        schedule_recurrence,
                                        selected_report_key,
                                        advanced_filters_json,
                                        permissions,
                                        filter_customer,
                                        filter_carrier,
                                        filter_load_status,
                                        filter_mode,
                                        filter_office,
                                        filter_include_archived,
                                    )
                                >
                                    "Save Schedule"
                                </button>
                            </div>
                            <div class="reporting-presets-list" role="list">
                                {move || if schedules.get().is_empty() {
                                    view! {
                                        <article class="enterprise-empty-state reporting-schedules-empty">
                                            <strong>"No scheduled reports"</strong>
                                            <p>"Create a schedule after choosing a report and filters."</p>
                                        </article>
                                    }.into_view()
                                } else {
                                    view! {
                                        <>
                                            {schedules.get().into_iter().map(|schedule| {
                                                let schedule_id_for_pause = schedule.schedule_id.clone();
                                                let schedule_id_for_delete = schedule.schedule_id.clone();
                                                view! {
                                                    <article class="reporting-preset-row" role="listitem">
                                                        <div>
                                                            <strong>{schedule.name}</strong>
                                                            <span>{format!("{} - {} - {}", reporting_report_title(&reports.get(), &schedule.report_key), schedule.recurrence, if schedule.paused { "Paused" } else { "Active" })}</span>
                                                        </div>
                                                        <button
                                                            type="button"
                                                            class="secondary-action"
                                                            on:click=move |_| toggle_reporting_schedule(schedules, feedback, schedule_id_for_pause.clone(), !schedule.paused)
                                                        >
                                                            {if schedule.paused { "Resume" } else { "Pause" }}
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="secondary-action"
                                                            on:click=move |_| delete_reporting_schedule(schedules, feedback, schedule_id_for_delete.clone())
                                                        >
                                                            "Delete"
                                                        </button>
                                                    </article>
                                                }
                                            }).collect_view()}
                                        </>
                                    }.into_view()
                                }}
                            </div>
                        </section>
                        <section class="reporting-subscriptions-panel" aria-label="Report subscriptions and alerts">
                            <div class="reporting-presets-header">
                                <div>
                                    <p class="eyebrow">"Alerts"</p>
                                    <h3>"Report subscriptions"</h3>
                                </div>
                                <span>{move || format!("{} alerts", subscriptions.get().len())}</span>
                            </div>
                            <div class="reporting-preset-save-row reporting-subscription-save-row">
                                <label>
                                    <span>"Alert name"</span>
                                    <input
                                        aria-label="Alert name"
                                        placeholder="Name this alert"
                                        prop:value=move || subscription_name.get()
                                        on:input=move |event| subscription_name.set(event_target_value(&event))
                                    />
                                </label>
                                <label>
                                    <span>"Event"</span>
                                    <select
                                        aria-label="Alert event"
                                        prop:value=move || subscription_event_type.get()
                                        on:change=move |event| subscription_event_type.set(event_target_value(&event))
                                    >
                                        <option value="report_ready">"Report ready"</option>
                                        <option value="failed">"Failed"</option>
                                        <option value="threshold_exceeded">"Threshold exceeded"</option>
                                        <option value="anomaly">"Anomaly"</option>
                                        <option value="export_expiring">"Export expiring"</option>
                                    </select>
                                </label>
                                <label>
                                    <span>"Target"</span>
                                    <select
                                        aria-label="Alert target scope"
                                        prop:value=move || subscription_target_scope.get()
                                        on:change=move |event| subscription_target_scope.set(event_target_value(&event))
                                    >
                                        <option value="user">"User"</option>
                                        <option value="team">"Team"</option>
                                        <option value="role">"Role"</option>
                                    </select>
                                </label>
                                <button
                                    type="button"
                                    class="secondary-action"
                                    disabled=move || subscription_name.get().trim().is_empty()
                                    on:click=move |_| save_reporting_subscription(
                                        subscriptions,
                                        feedback,
                                        subscription_name,
                                        subscription_event_type,
                                        subscription_target_scope,
                                        selected_report_key,
                                    )
                                >
                                    "Save Subscription"
                                </button>
                            </div>
                            <div class="reporting-presets-list" role="list">
                                {move || if subscriptions.get().is_empty() {
                                    view! {
                                        <article class="enterprise-empty-state reporting-subscriptions-empty">
                                            <strong>"No report subscriptions"</strong>
                                            <p>"Create an alert for report-ready, failed, threshold, anomaly, or expiring-export events."</p>
                                        </article>
                                    }.into_view()
                                } else {
                                    view! {
                                        <>
                                            {subscriptions.get().into_iter().map(|subscription| {
                                                let subscription_id_for_toggle = subscription.subscription_id.clone();
                                                let subscription_id_for_delete = subscription.subscription_id.clone();
                                                let report_label = subscription
                                                    .report_key
                                                    .as_deref()
                                                    .map(|key| reporting_report_title(&reports.get(), key))
                                                    .unwrap_or_else(|| "All reports".to_string());
                                                let event_label = reporting_subscription_event_label(&subscription.event_type);
                                                let scope_label = reporting_subscription_scope_label(&subscription.target_scope);
                                                view! {
                                                    <article class="reporting-preset-row" role="listitem">
                                                        <div>
                                                            <strong>{subscription.name}</strong>
                                                            <span>{format!("{} - {} - {} - {}", report_label, event_label, scope_label, if subscription.enabled { "Active" } else { "Paused" })}</span>
                                                        </div>
                                                        <button
                                                            type="button"
                                                            class="secondary-action"
                                                            on:click=move |_| toggle_reporting_subscription(subscriptions, feedback, subscription_id_for_toggle.clone(), !subscription.enabled)
                                                        >
                                                            {if subscription.enabled { "Pause" } else { "Resume" }}
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="secondary-action"
                                                            on:click=move |_| delete_reporting_subscription(subscriptions, feedback, subscription_id_for_delete.clone())
                                                        >
                                                            "Delete"
                                                        </button>
                                                    </article>
                                                }
                                            }).collect_view()}
                                        </>
                                    }.into_view()
                                }}
                            </div>
                        </section>
                        <section class="reporting-exports-panel" aria-label="Export file management">
                            <div class="reporting-presets-header">
                                <div>
                                    <p class="eyebrow">"Exports"</p>
                                    <h3>"File management"</h3>
                                </div>
                                <span>{move || format!("{} files", export_files.get().len())}</span>
                            </div>
                            <div class="reporting-presets-list" role="list">
                                {move || if export_files.get().is_empty() {
                                    view! {
                                        <article class="enterprise-empty-state reporting-exports-empty">
                                            <strong>"No managed exports"</strong>
                                            <p>"Completed report exports appear here with expiry, redaction, and audit-ready actions."</p>
                                        </article>
                                    }.into_view()
                                } else {
                                    view! {
                                        <>
                                            {export_files.get().into_iter().map(|file| {
                                                let export_id_for_revoke = file.export_id.clone();
                                                let export_id_for_regenerate = file.export_id.clone();
                                                let download_route = file.download_route.clone();
                                                let title_for_download = file.report_title.clone();
                                                let title_for_revoke = file.report_title.clone();
                                                let title_for_regenerate = file.report_title.clone();
                                                view! {
                                                    <article class="reporting-preset-row" role="listitem">
                                                        <div>
                                                            <strong>{file.report_title}</strong>
                                                            <span>{format!(
                                                                "{} - {} bytes - expires {} - {}",
                                                                file.format.to_ascii_uppercase(),
                                                                file.file_size_bytes,
                                                                file.expires_at.as_deref().map(compact_reporting_timestamp).unwrap_or_else(|| "not set".to_string()),
                                                                if file.revoked { "Revoked" } else if file.download_ready { "Ready" } else { "Not ready" }
                                                            )}</span>
                                                            <span>{format!("{} - generated by {}", file.redaction_state, file.generated_by_user_id.as_deref().unwrap_or("system"))}</span>
                                                        </div>
                                                        <button
                                                            type="button"
                                                            class="secondary-action"
                                                            aria-label=format!("Download {}", title_for_download)
                                                            disabled=!file.download_ready
                                                            on:click=move |_| {
                                                                if let Some(window) = web_sys::window() {
                                                                    let _ = window.location().set_href(&download_route);
                                                                }
                                                            }
                                                        >
                                                            "Download"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="secondary-action"
                                                            aria-label=format!("Revoke {}", title_for_revoke)
                                                            disabled=file.revoked
                                                            on:click=move |_| update_reporting_export_file(export_files, feedback, export_id_for_revoke.clone(), ReportingExportAction::Revoke)
                                                        >
                                                            "Revoke"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="secondary-action"
                                                            aria-label=format!("Regenerate {}", title_for_regenerate)
                                                            on:click=move |_| update_reporting_export_file(export_files, feedback, export_id_for_regenerate.clone(), ReportingExportAction::Regenerate)
                                                        >
                                                            "Regenerate"
                                                        </button>
                                                    </article>
                                                }
                                            }).collect_view()}
                                        </>
                                    }.into_view()
                                }}
                            </div>
                        </section>
                        <section class="reporting-shares-panel" aria-label="Sharing and permissions">
                            <div class="reporting-presets-header">
                                <div>
                                    <p class="eyebrow">"Sharing"</p>
                                    <h3>"Access review"</h3>
                                </div>
                                <span>{move || format!("{} shares", shares.get().len())}</span>
                            </div>
                            <div class="reporting-preset-save-row reporting-share-save-row">
                                <label>
                                    <span>"Shared with"</span>
                                    <input
                                        aria-label="Share target"
                                        placeholder="Team, role, or user"
                                        prop:value=move || share_target_ref.get()
                                        on:input=move |event| share_target_ref.set(event_target_value(&event))
                                    />
                                </label>
                                <label>
                                    <span>"Scope"</span>
                                    <select
                                        aria-label="Share target scope"
                                        prop:value=move || share_target_scope.get()
                                        on:change=move |event| share_target_scope.set(event_target_value(&event))
                                    >
                                        <option value="user">"User"</option>
                                        <option value="team">"Team"</option>
                                        <option value="role">"Role"</option>
                                    </select>
                                </label>
                                <label>
                                    <span>"Permission"</span>
                                    <select
                                        aria-label="Share permission"
                                        prop:value=move || share_permission_level.get()
                                        on:change=move |event| share_permission_level.set(event_target_value(&event))
                                    >
                                        <option value="view">"View"</option>
                                        <option value="export">"Export"</option>
                                    </select>
                                </label>
                                <button
                                    type="button"
                                    class="secondary-action"
                                    disabled=move || share_target_ref.get().trim().is_empty() || selected_run.get().is_none()
                                    on:click=move |_| create_reporting_share(
                                        shares,
                                        feedback,
                                        selected_run,
                                        share_target_ref,
                                        share_target_scope,
                                        share_permission_level,
                                    )
                                >
                                    "Share Run"
                                </button>
                            </div>
                            <div class="reporting-presets-list" role="list">
                                {move || if shares.get().is_empty() {
                                    view! {
                                        <article class="enterprise-empty-state reporting-shares-empty">
                                            <strong>"No report shares"</strong>
                                            <p>"Share a selected run with a same-company user, team, or role after access review."</p>
                                        </article>
                                    }.into_view()
                                } else {
                                    view! {
                                        <>
                                            {shares.get().into_iter().map(|share| {
                                                let share_id_for_approve = share.share_id.clone();
                                                let share_id_for_revoke = share.share_id.clone();
                                                view! {
                                                    <article class="reporting-preset-row" role="listitem">
                                                        <div>
                                                            <strong>{format!("{} {}", share.target_scope, share.target_ref)}</strong>
                                                            <span>{format!("{} {} - {} - {}", share.resource_kind, share.permission_level, share.access_review_state, if share.revoked { "Revoked" } else { "Active" })}</span>
                                                            <span>{format!("Owner-scoped - expires {}", share.expires_at.as_deref().map(compact_reporting_timestamp).unwrap_or_else(|| "not set".to_string()))}</span>
                                                        </div>
                                                        <button
                                                            type="button"
                                                            class="secondary-action"
                                                            disabled=share.revoked
                                                            on:click=move |_| update_reporting_share(shares, feedback, share_id_for_approve.clone(), "approved", "export")
                                                        >
                                                            "Approve Access"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="secondary-action"
                                                            disabled=share.revoked
                                                            on:click=move |_| delete_reporting_share(shares, feedback, share_id_for_revoke.clone())
                                                        >
                                                            "Revoke"
                                                        </button>
                                                    </article>
                                                }
                                            }).collect_view()}
                                        </>
                                    }.into_view()
                                }}
                            </div>
                        </section>
                        <div class="reporting-filter-footer" aria-label="Report filter actions">
                            <p class="reporting-run-disabled-reason">{move || run_feedback.get()}</p>
                            <div class="reporting-filter-actions">
                                <button
                                    type="button"
                                    class="secondary-action"
                                    on:click=move |_| {
                                        date_from.set(String::new());
                                        date_to.set(String::new());
                                        filter_customer.set(String::new());
                                        filter_carrier.set(String::new());
                                        filter_load_status.set(String::new());
                                        filter_mode.set(String::new());
                                        filter_office.set(String::new());
                                        filter_include_archived.set(false);
                                        advanced_filters_json.set(String::new());
                                    }
                                >
                                    "Reset"
                                </button>
                                <button
                                    class="primary-action"
                                    type="button"
                                    disabled=run_disabled
                                    aria-disabled=move || run_disabled().to_string()
                                    on:click=run_report
                                >
                                    {move || if running.get() { "Running" } else { "Run Report" }}
                                </button>
                                <button
                                    type="button"
                                    class="secondary-action"
                                    disabled=move || {
                                        !permissions.get().can_run
                                            || selected_run
                                                .get()
                                                .as_ref()
                                                .map(|run| !reporting_run_cancel_supported(run))
                                                .unwrap_or(true)
                                    }
                                    on:click=move |_| {
                                        if let Some(run) = selected_run.get_untracked() {
                                            cancel_reporting_run(run.run_id, recent_runs, selected_run, feedback);
                                        }
                                    }
                                >
                                    "Cancel Run"
                                </button>
                                <button
                                    type="button"
                                    class="secondary-action"
                                    disabled=move || {
                                        if !permissions.get().can_export {
                                            return true;
                                        }
                                        if !export_review_confirmed.get() {
                                            return true;
                                        }
                                        if selected_run
                                            .get()
                                            .as_ref()
                                            .is_some_and(|run| reporting_export_review_required(run) && !reporting_export_review_approved(run))
                                        {
                                            return true;
                                        }
                                        selected_run.get().as_ref().map(|run| !run.export_ready).unwrap_or(true)
                                    }
                                    on:click=move |_| {
                                        if !permissions.get_untracked().can_export {
                                            return;
                                        }
                                        if let Some(run) = selected_run.get_untracked() {
                                            if run.export_ready {
                                                if !export_review_confirmed.get_untracked() {
                                                    feedback.set(Some("Review the selected run before exporting".to_string()));
                                                    return;
                                                }
                                                if reporting_export_review_required(&run) && !reporting_export_review_approved(&run) {
                                                    feedback.set(Some("Sensitive export review approval required".to_string()));
                                                    return;
                                                }
                                                if let Some(window) = web_sys::window() {
                                                    let _ = window.location().set_href(&reporting_export_route(&run.run_id, REPORTING_DEFAULT_FORMAT));
                                                }
                                            }
                                        }
                                    }
                                >
                                    "Export Selected"
                                </button>
                            </div>
                        </div>
                    </section>

                    {move || feedback.get().map(|message| view! {
                        <p class="inspector-guidance" aria-live="polite">{message}</p>
                    })}
                    <p class="inspector-guidance" aria-live="polite">{move || run_feedback.get()}</p>
                    {move || reporting_incomplete_state(
                        selected_report.get().as_ref(),
                        selected_run.get().as_ref(),
                        &date_from.get(),
                        &date_to.get(),
                        &permissions.get(),
                    ).map(|state| view! {
                        <article class="enterprise-empty-state reporting-incomplete-state">
                            <strong>{state.0}</strong>
                            <p>{state.1}</p>
                            <span>{state.2}</span>
                        </article>
                    })}

                    {move || if loading.get() {
                        view! { <div class="preview-message">"Loading reporting catalog"</div> }.into_view()
                    } else {
                        view! {
                            <section class="reporting-catalog-section" aria-label="Reporting catalog">
                                <div class="reporting-catalog-toolbar">
                                    <div>
                                        <p class="eyebrow">"Report catalog"</p>
                                        <h2>"Choose a finance report"</h2>
                                        <span class="reporting-catalog-policy">"Fixed approved catalog; custom report builder is not enabled."</span>
                                    </div>
                                    <label>
                                        <span>"Search"</span>
                                        <input
                                            aria-label="Search report catalog"
                                            placeholder="Report name or source"
                                            prop:value=move || catalog_search.get()
                                            on:input=move |event| catalog_search.set(event_target_value(&event))
                                        />
                                    </label>
                                    <label>
                                        <span>"Category"</span>
                                        <select
                                            aria-label="Filter report catalog by category"
                                            prop:value=move || catalog_category_filter.get()
                                            on:change=move |event| catalog_category_filter.set(event_target_value(&event))
                                        >
                                            <option value="">"All categories"</option>
                                            {move || reporting_catalog_categories(&reports.get()).into_iter().map(|category| view! {
                                                <option value=category.clone()>{category}</option>
                                            }).collect_view()}
                                        </select>
                                    </label>
                                </div>
                                <nav class="reporting-category-nav" aria-label="Report categories">
                                    {["Finance", "Operations", "Customers", "Carriers", "Loads", "Compliance", "Exceptions", "Executive"].into_iter().map(|category| view! {
                                        <button
                                            type="button"
                                            class:active=move || catalog_category_filter.get() == category
                                            on:click=move |_| catalog_category_filter.set(category.to_string())
                                        >
                                            {category}
                                        </button>
                                    }).collect_view()}
                                </nav>
                                <nav class="reporting-recent-report-nav" aria-label="Recently used reports">
                                    <span>"Recent"</span>
                                    {move || reporting_recent_report_keys(&recent_runs.get()).into_iter().map(|(key, title)| view! {
                                        <button
                                            type="button"
                                            on:click=move |_| selected_report_key.set(key.clone())
                                        >
                                            {title}
                                        </button>
                                    }).collect_view()}
                                </nav>
                                <div class="reporting-catalog-list" role="list">
                                    {move || {
                                        let cards = reporting_catalog_cards(
                                            &reports.get(),
                                            &recent_runs.get(),
                                            &catalog_search.get(),
                                            &catalog_category_filter.get(),
                                            &favorite_report_keys.get(),
                                        );
                                        if cards.is_empty() {
                                            view! {
                                                <article class="enterprise-empty-state reporting-catalog-empty">
                                                    <strong>"No reports match"</strong>
                                                    <p>"Adjust search or category filters to find an available report."</p>
                                                </article>
                                            }.into_view()
                                        } else {
                                            view! {
                                                <>
                                                    {cards.into_iter().map(|card| {
                                                        let report_key_for_select = card.report_key.clone();
                                                        let report_key_for_selected = card.report_key.clone();
                                                        let report_key_for_favorite = card.report_key.clone();
                                                        let title_for_favorite = card.title.clone();
                                                        let title_for_select = card.title.clone();
                                                        let run_id_for_select = card.latest_run_id.clone();
                                                        let available = card.available;
                                                        view! {
                                                            <article
                                                                class="reporting-catalog-card"
                                                                class:selected=move || selected_report_key.get() == report_key_for_selected
                                                                role="listitem"
                                                            >
                                                                <div class="reporting-catalog-card-main">
                                                                    <div>
                                                                        <p class="eyebrow">{card.category}</p>
                                                                        <h3>{card.title}</h3>
                                                                        <p>{card.description}</p>
                                                                    </div>
                                                                    <button
                                                                        type="button"
                                                                        class="secondary-action reporting-favorite-button"
                                                                        aria-label=format!("Toggle favorite for {}", title_for_favorite)
                                                                        aria-pressed=card.favorite.to_string()
                                                                        on:click=move |_| {
                                                                            reporting_toggle_favorite(favorite_report_keys, &report_key_for_favorite);
                                                                        }
                                                                    >
                                                                        {if card.favorite { "Starred" } else { "Star" }}
                                                                    </button>
                                                                </div>
                                                                <dl class="reporting-catalog-facts">
                                                                    <div><dt>"Data source"</dt><dd>{card.source_summary}</dd></div>
                                                                    <div><dt>"Required filters"</dt><dd>{card.required_filters}</dd></div>
                                                                    <div><dt>"Last run"</dt><dd>{card.last_run}</dd></div>
                                                                    <div><dt>"Exports"</dt><dd>{card.formats}</dd></div>
                                                                    <div><dt>"Availability"</dt><dd>{card.state}</dd></div>
                                                                </dl>
                                                                <div class="reporting-catalog-actions">
                                                                    <button
                                                                        type="button"
                                                                        class="primary-action"
                                                                        aria-label=format!("Select {} to run", title_for_select)
                                                                        disabled=!available
                                                                        on:click=move |_| {
                                                                            selected_report_key.set(report_key_for_select.clone());
                                                                            selected_run.set(None);
                                                                            export_review_confirmed.set(false);
                                                                            if let Some(id) = run_id_for_select.clone() {
                                                                                fetch_reporting_run(id, selected_run, feedback);
                                                                            }
                                                                            feedback.set(Some(if available {
                                                                                "Report selected. Set required dates, then run.".to_string()
                                                                            } else {
                                                                                "Restricted report permission required".to_string()
                                                                            }));
                                                                        }
                                                                    >
                                                                        "Select to run"
                                                                    </button>
                                                                </div>
                                                            </article>
                                                        }
                                                    }).collect_view()}
                                                </>
                                            }.into_view()
                                        }
                                    }}
                                </div>
                            </section>
                            <section class="reporting-run-history-section" aria-label="Report run and export history">
                                <div class="reporting-history-header">
                                    <div>
                                        <p class="eyebrow">"Run history"</p>
                                        <h2>"Recent report results"</h2>
                                    </div>
                                    <span>{move || format!("{} runs", recent_runs.get().len())}</span>
                                </div>
                                <div class="reporting-run-history-list" role="list">
                                    {move || if recent_runs.get().is_empty() {
                                        view! {
                                            <article class="enterprise-empty-state reporting-history-empty">
                                                <strong>"No report runs yet"</strong>
                                                <p>"Choose a report, set filters, and run it to create history."</p>
                                            </article>
                                        }.into_view()
                                    } else {
                                        view! {
                                            <>
                                                {recent_runs.get().into_iter().map(|run| {
                                                    let run_id = run.run_id.clone();
                                                    let run_id_for_select = run.run_id.clone();
                                                    let run_id_for_rerun = run.run_id.clone();
                                                    let run_id_for_cancel = run.run_id.clone();
                                                    let title_for_review = run.report_title.clone();
                                                    let title_for_export = run.report_title.clone();
                                                    let title_for_rerun = run.report_title.clone();
                                                    let title_for_cancel = run.report_title.clone();
                                                    let run_cancel_supported = reporting_run_cancel_supported(&run);
                                                    view! {
                                                        <article class="reporting-run-history-row" role="listitem">
                                                            <div>
                                                                <strong>{title_for_review.clone()}</strong>
                                                                <span>{format!("{} - {}", compact_reporting_timestamp(&run.created_at), reporting_run_state_label(&run))}</span>
                                                            </div>
                                                            <div>
                                                                <span>{format!("{} to {}", run.date_from, run.date_to)}</span>
                                                                <span>{reporting_filters_summary(&run.filters)}</span>
                                                            </div>
                                                            <div>
                                                                <span>{reporting_run_actor_label(&run)}</span>
                                                                <span>{reporting_run_duration_label(&run)}</span>
                                                            </div>
                                                            <div>
                                                                <span>{format!("{} rows", run.row_count)}</span>
                                                                <span>{reporting_run_progress_label(&run)}</span>
                                                            </div>
                                                            <button
                                                                type="button"
                                                                class="secondary-action"
                                                                aria-label=format!("Review {}", title_for_review)
                                                                on:click=move |_| {
                                                                    export_review_confirmed.set(false);
                                                                    fetch_reporting_run(run_id_for_select.clone(), selected_run, feedback);
                                                                }
                                                            >
                                                                "Review"
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class="secondary-action"
                                                                aria-label=format!("Export {}", title_for_export)
                                                                disabled=!run.export_ready
                                                                on:click=move |_| {
                                                                    if run.export_ready {
                                                                        if let Some(window) = web_sys::window() {
                                                                            let _ = window.location().set_href(&reporting_export_route(&run_id, REPORTING_DEFAULT_FORMAT));
                                                                        }
                                                                    }
                                                                }
                                                            >
                                                                "Export"
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class="secondary-action"
                                                                aria-label=format!("Cancel {}", title_for_cancel)
                                                                disabled=move || !permissions.get().can_run || !run_cancel_supported
                                                                on:click=move |_| cancel_reporting_run(run_id_for_cancel.clone(), recent_runs, selected_run, feedback)
                                                            >
                                                                "Cancel"
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class="secondary-action"
                                                                aria-label=format!("Rerun {}", title_for_rerun)
                                                                disabled=move || !permissions.get().can_run
                                                                on:click=move |_| rerun_reporting_run(run_id_for_rerun.clone(), recent_runs, selected_run, feedback, export_review_confirmed)
                                                            >
                                                                "Rerun"
                                                            </button>
                                                        </article>
                                                    }
                                                }).collect_view()}
                                            </>
                                        }.into_view()
                                    }}
                                </div>
                            </section>
                        }.into_view()
                    }}
                </section>

                <aside class="inspector enterprise-right-inspector" aria-label="Reporting inspector">
                    <div class="inspector-header">
                        <div>
                            <p class="eyebrow">"Run Details"</p>
                            <h2>{move || selected_run.get().map(|run| run.report_title).unwrap_or_else(|| "Select a report".to_string())}</h2>
                        </div>
                    </div>
                    {move || reporting_inspector(
                        selected_report.get(),
                        selected_run.get(),
                        permissions.get(),
                        export_review_confirmed,
                        selected_export_columns,
                        selected_run,
                        recent_runs,
                        feedback,
                        selected_report_key,
                        date_from,
                        date_to,
                        advanced_filters_json,
                        selected_metrics.get(),
                        audit_events.get()
                    )}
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

fn rerun_reporting_run(
    run_id: String,
    recent_runs: RwSignal<Vec<ReportingRun>>,
    selected_run: RwSignal<Option<ReportingRun>>,
    feedback: RwSignal<Option<String>>,
    export_review_confirmed: RwSignal<bool>,
) {
    spawn_local(async move {
        let idempotency_key = reporting_recovery_idempotency_key("rerun", &run_id);
        let response = Request::post(&reporting_rerun_route(&run_id))
            .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
            .header(REPORTING_IDEMPOTENCY_HEADER, &idempotency_key)
            .send()
            .await;
        match response {
            Ok(response) if response.ok() => match response.json::<ReportingRunResponse>().await {
                Ok(payload) => {
                    if let Some(run) = payload.run {
                        selected_run.set(Some(run.clone()));
                        export_review_confirmed.set(false);
                        recent_runs.update(|runs| {
                            runs.retain(|existing| existing.run_id != run.run_id);
                            runs.insert(0, run);
                        });
                        feedback.set(Some("Report rerun completed".to_string()));
                    } else {
                        feedback.set(Some("Report rerun completed with no run snapshot".to_string()));
                    }
                }
                Err(_) => feedback.set(Some("Report rerun response unavailable".to_string())),
            },
            Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
            Err(_) => feedback.set(Some("Report rerun unavailable".to_string())),
        }
    });
}

fn retry_reporting_run(
    run_id: String,
    recent_runs: RwSignal<Vec<ReportingRun>>,
    selected_run: RwSignal<Option<ReportingRun>>,
    feedback: RwSignal<Option<String>>,
    export_review_confirmed: RwSignal<bool>,
) {
    feedback.set(Some("Retrying failed report run".to_string()));
    spawn_local(async move {
        let idempotency_key = reporting_recovery_idempotency_key("retry", &run_id);
        let response = Request::post(&reporting_retry_route(&run_id))
            .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
            .header(REPORTING_IDEMPOTENCY_HEADER, &idempotency_key)
            .send()
            .await;
        match response {
            Ok(response) if response.ok() => match response.json::<ReportingRunResponse>().await {
                Ok(payload) => {
                    if let Some(run) = payload.run {
                        selected_run.set(Some(run.clone()));
                        export_review_confirmed.set(false);
                        recent_runs.update(|runs| {
                            runs.retain(|existing| existing.run_id != run.run_id);
                            runs.insert(0, run);
                        });
                        feedback.set(Some("Report retry completed".to_string()));
                    } else {
                        feedback.set(Some("Report retry completed with no run snapshot".to_string()));
                    }
                }
                Err(_) => feedback.set(Some("Report retry response unavailable".to_string())),
            },
            Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
            Err(_) => feedback.set(Some("Report retry unavailable".to_string())),
        }
    });
}

fn cancel_reporting_run(
    run_id: String,
    recent_runs: RwSignal<Vec<ReportingRun>>,
    selected_run: RwSignal<Option<ReportingRun>>,
    feedback: RwSignal<Option<String>>,
) {
    feedback.set(Some("Canceling report run".to_string()));
    spawn_local(async move {
        match Request::post(&reporting_cancel_route(&run_id))
            .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
            .send()
            .await
        {
            Ok(response) if response.ok() => match response.json::<ReportingRunResponse>().await {
                Ok(payload) => {
                    if let Some(run) = payload.run {
                        recent_runs.update(|items| {
                            items.retain(|existing| existing.run_id != run.run_id);
                            items.insert(0, run.clone());
                        });
                        selected_run.set(Some(run));
                        feedback.set(Some("Report run canceled".to_string()));
                    } else {
                        feedback.set(Some("Report cancel completed with no run snapshot".to_string()));
                    }
                }
                Err(_) => feedback.set(Some("Report cancel response unavailable".to_string())),
            },
            Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
            Err(_) => feedback.set(Some("Report cancel unavailable".to_string())),
        }
    });
}

fn save_reporting_preset(
    presets: RwSignal<Vec<ReportingPreset>>,
    feedback: RwSignal<Option<String>>,
    preset_name: RwSignal<String>,
    preset_shared: RwSignal<bool>,
    selected_report_key: RwSignal<String>,
    date_from: RwSignal<String>,
    date_to: RwSignal<String>,
    advanced_filters_json: RwSignal<String>,
    permissions: RwSignal<ReportingPermissions>,
    filter_customer: RwSignal<String>,
    filter_carrier: RwSignal<String>,
    filter_load_status: RwSignal<String>,
    filter_mode: RwSignal<String>,
    filter_office: RwSignal<String>,
    filter_include_archived: RwSignal<bool>,
    selected_export_columns: RwSignal<Vec<String>>,
) {
    let mut filter_value = match reporting_filter_payload(
        &advanced_filters_json.get_untracked(),
        permissions.get_untracked().can_view_restricted,
        &filter_customer.get_untracked(),
        &filter_carrier.get_untracked(),
        &filter_load_status.get_untracked(),
        &filter_mode.get_untracked(),
        &filter_office.get_untracked(),
        filter_include_archived.get_untracked(),
    ) {
        Ok(value) => value,
        Err(code) => {
            feedback.set(Some(reporting_error_message(code).to_string()));
            return;
        }
    };
    reporting_merge_selected_columns(&mut filter_value, &selected_export_columns.get_untracked());
    let request = ReportingPresetRequest {
        name: Some(preset_name.get_untracked()),
        report_key: Some(selected_report_key.get_untracked()),
        date_from: non_empty_string(date_from.get_untracked()),
        date_to: non_empty_string(date_to.get_untracked()),
        filters: filter_value,
        format: Some(REPORTING_DEFAULT_FORMAT.to_string()),
        shared: Some(preset_shared.get_untracked()),
    };

    spawn_local(async move {
        let response = Request::post(&reporting_presets_route())
            .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
            .json(&request);
        match response {
            Ok(request) => match request.send().await {
                Ok(response) if response.ok() => match response.json::<ReportingPresetResponse>().await {
                    Ok(payload) => {
                        presets.update(|items| {
                            items.retain(|preset| preset.preset_id != payload.preset.preset_id);
                            items.insert(0, payload.preset);
                        });
                        preset_name.set(String::new());
                        feedback.set(Some("Report preset saved".to_string()));
                    }
                    Err(_) => feedback.set(Some("Report preset response unavailable".to_string())),
                },
                Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
                Err(_) => feedback.set(Some("Report preset save unavailable".to_string())),
            },
            Err(_) => feedback.set(Some("Report preset request unavailable".to_string())),
        }
    });
}

fn apply_reporting_preset(
    preset: &ReportingPreset,
    selected_report_key: RwSignal<String>,
    date_from: RwSignal<String>,
    date_to: RwSignal<String>,
    filter_customer: RwSignal<String>,
    filter_carrier: RwSignal<String>,
    filter_load_status: RwSignal<String>,
    filter_mode: RwSignal<String>,
    filter_office: RwSignal<String>,
    filter_include_archived: RwSignal<bool>,
    advanced_filters_json: RwSignal<String>,
    selected_export_columns: RwSignal<Vec<String>>,
    feedback: RwSignal<Option<String>>,
) {
    selected_report_key.set(preset.report_key.clone());
    date_from.set(preset.date_from.clone().unwrap_or_default());
    date_to.set(preset.date_to.clone().unwrap_or_default());
    filter_customer.set(reporting_filter_value(&preset.filters, "customer"));
    filter_carrier.set(reporting_filter_value(&preset.filters, "carrier"));
    filter_load_status.set(reporting_filter_value(&preset.filters, "load_status"));
    filter_mode.set(reporting_filter_value(&preset.filters, "mode"));
    filter_office.set(reporting_filter_value(&preset.filters, "office_team"));
    filter_include_archived.set(
        preset
            .filters
            .get("include_archived")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    );
    advanced_filters_json.set(String::new());
    selected_export_columns.set(reporting_filter_columns(&preset.filters));
    feedback.set(Some("Report preset applied".to_string()));
}

fn delete_reporting_preset(
    presets: RwSignal<Vec<ReportingPreset>>,
    feedback: RwSignal<Option<String>>,
    preset_id: String,
) {
    spawn_local(async move {
        match Request::delete(&reporting_preset_route(&preset_id))
            .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
            .send()
            .await
        {
            Ok(response) if response.ok() || response.status() == 204 => {
                presets.update(|items| items.retain(|preset| preset.preset_id != preset_id));
                feedback.set(Some("Report preset deleted".to_string()));
            }
            Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
            Err(_) => feedback.set(Some("Report preset delete unavailable".to_string())),
        }
    });
}

fn save_reporting_schedule(
    schedules: RwSignal<Vec<ReportingSchedule>>,
    feedback: RwSignal<Option<String>>,
    schedule_name: RwSignal<String>,
    schedule_recurrence: RwSignal<String>,
    selected_report_key: RwSignal<String>,
    advanced_filters_json: RwSignal<String>,
    permissions: RwSignal<ReportingPermissions>,
    filter_customer: RwSignal<String>,
    filter_carrier: RwSignal<String>,
    filter_load_status: RwSignal<String>,
    filter_mode: RwSignal<String>,
    filter_office: RwSignal<String>,
    filter_include_archived: RwSignal<bool>,
) {
    let filters = match reporting_filter_payload(
        &advanced_filters_json.get_untracked(),
        permissions.get_untracked().can_view_restricted,
        &filter_customer.get_untracked(),
        &filter_carrier.get_untracked(),
        &filter_load_status.get_untracked(),
        &filter_mode.get_untracked(),
        &filter_office.get_untracked(),
        filter_include_archived.get_untracked(),
    ) {
        Ok(value) => value,
        Err(code) => {
            feedback.set(Some(reporting_error_message(code).to_string()));
            return;
        }
    };
    let request = ReportingScheduleRequest {
        name: Some(schedule_name.get_untracked()),
        report_key: Some(selected_report_key.get_untracked()),
        filters,
        recurrence: Some(schedule_recurrence.get_untracked()),
        timezone: Some("UTC".to_string()),
        recipients: Some(Value::Array(Vec::new())),
        format: Some(REPORTING_DEFAULT_FORMAT.to_string()),
        paused: Some(false),
    };
    spawn_local(async move {
        let response = Request::post(&reporting_schedules_route())
            .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
            .json(&request);
        match response {
            Ok(request) => match request.send().await {
                Ok(response) if response.ok() => match response.json::<ReportingScheduleResponse>().await {
                    Ok(payload) => {
                        schedules.update(|items| {
                            items.retain(|schedule| schedule.schedule_id != payload.schedule.schedule_id);
                            items.insert(0, payload.schedule);
                        });
                        schedule_name.set(String::new());
                        feedback.set(Some("Report schedule saved".to_string()));
                    }
                    Err(_) => feedback.set(Some("Report schedule response unavailable".to_string())),
                },
                Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
                Err(_) => feedback.set(Some("Report schedule save unavailable".to_string())),
            },
            Err(_) => feedback.set(Some("Report schedule request unavailable".to_string())),
        }
    });
}

fn toggle_reporting_schedule(
    schedules: RwSignal<Vec<ReportingSchedule>>,
    feedback: RwSignal<Option<String>>,
    schedule_id: String,
    paused: bool,
) {
    let request = ReportingScheduleRequest {
        name: None,
        report_key: None,
        filters: None,
        recurrence: None,
        timezone: None,
        recipients: None,
        format: None,
        paused: Some(paused),
    };
    update_reporting_schedule(schedules, feedback, schedule_id, request);
}

fn delete_reporting_schedule(
    schedules: RwSignal<Vec<ReportingSchedule>>,
    feedback: RwSignal<Option<String>>,
    schedule_id: String,
) {
    spawn_local(async move {
        match Request::delete(&reporting_schedule_route(&schedule_id))
            .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
            .send()
            .await
        {
            Ok(response) if response.ok() || response.status() == 204 => {
                schedules.update(|items| items.retain(|schedule| schedule.schedule_id != schedule_id));
                feedback.set(Some("Report schedule deleted".to_string()));
            }
            Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
            Err(_) => feedback.set(Some("Report schedule delete unavailable".to_string())),
        }
    });
}

fn update_reporting_schedule(
    schedules: RwSignal<Vec<ReportingSchedule>>,
    feedback: RwSignal<Option<String>>,
    schedule_id: String,
    request: ReportingScheduleRequest,
) {
    spawn_local(async move {
        let response = Request::patch(&reporting_schedule_route(&schedule_id))
            .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
            .json(&request);
        match response {
            Ok(request) => match request.send().await {
                Ok(response) if response.ok() => match response.json::<ReportingScheduleResponse>().await {
                    Ok(payload) => {
                        schedules.update(|items| {
                            items.retain(|schedule| schedule.schedule_id != payload.schedule.schedule_id);
                            items.insert(0, payload.schedule);
                        });
                        feedback.set(Some("Report schedule updated".to_string()));
                    }
                    Err(_) => feedback.set(Some("Report schedule response unavailable".to_string())),
                },
                Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
                Err(_) => feedback.set(Some("Report schedule update unavailable".to_string())),
            },
            Err(_) => feedback.set(Some("Report schedule request unavailable".to_string())),
        }
    });
}

fn save_reporting_subscription(
    subscriptions: RwSignal<Vec<ReportingSubscription>>,
    feedback: RwSignal<Option<String>>,
    subscription_name: RwSignal<String>,
    subscription_event_type: RwSignal<String>,
    subscription_target_scope: RwSignal<String>,
    selected_report_key: RwSignal<String>,
) {
    let report_key = selected_report_key
        .get_untracked()
        .trim()
        .to_string();
    let request = ReportingSubscriptionRequest {
        name: Some(subscription_name.get_untracked()),
        report_key: if report_key.is_empty() { None } else { Some(report_key) },
        event_type: Some(subscription_event_type.get_untracked()),
        threshold: Some(Value::Object(Map::new())),
        target_scope: Some(subscription_target_scope.get_untracked()),
        enabled: Some(true),
    };
    spawn_local(async move {
        let response = Request::post(&reporting_subscriptions_route())
            .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
            .json(&request);
        match response {
            Ok(request) => match request.send().await {
                Ok(response) if response.ok() => match response.json::<ReportingSubscriptionResponse>().await {
                    Ok(payload) => {
                        subscriptions.update(|items| {
                            items.retain(|subscription| subscription.subscription_id != payload.subscription.subscription_id);
                            items.insert(0, payload.subscription);
                        });
                        subscription_name.set(String::new());
                        feedback.set(Some("Report subscription saved".to_string()));
                    }
                    Err(_) => feedback.set(Some("Report subscription response unavailable".to_string())),
                },
                Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
                Err(_) => feedback.set(Some("Report subscription save unavailable".to_string())),
            },
            Err(_) => feedback.set(Some("Report subscription request unavailable".to_string())),
        }
    });
}

fn toggle_reporting_subscription(
    subscriptions: RwSignal<Vec<ReportingSubscription>>,
    feedback: RwSignal<Option<String>>,
    subscription_id: String,
    enabled: bool,
) {
    let request = ReportingSubscriptionRequest {
        name: None,
        report_key: None,
        event_type: None,
        threshold: None,
        target_scope: None,
        enabled: Some(enabled),
    };
    update_reporting_subscription(subscriptions, feedback, subscription_id, request);
}

fn delete_reporting_subscription(
    subscriptions: RwSignal<Vec<ReportingSubscription>>,
    feedback: RwSignal<Option<String>>,
    subscription_id: String,
) {
    spawn_local(async move {
        match Request::delete(&reporting_subscription_route(&subscription_id))
            .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
            .send()
            .await
        {
            Ok(response) if response.ok() || response.status() == 204 => {
                subscriptions.update(|items| items.retain(|subscription| subscription.subscription_id != subscription_id));
                feedback.set(Some("Report subscription deleted".to_string()));
            }
            Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
            Err(_) => feedback.set(Some("Report subscription delete unavailable".to_string())),
        }
    });
}

fn update_reporting_subscription(
    subscriptions: RwSignal<Vec<ReportingSubscription>>,
    feedback: RwSignal<Option<String>>,
    subscription_id: String,
    request: ReportingSubscriptionRequest,
) {
    spawn_local(async move {
        let response = Request::patch(&reporting_subscription_route(&subscription_id))
            .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
            .json(&request);
        match response {
            Ok(request) => match request.send().await {
                Ok(response) if response.ok() => match response.json::<ReportingSubscriptionResponse>().await {
                    Ok(payload) => {
                        subscriptions.update(|items| {
                            items.retain(|subscription| subscription.subscription_id != payload.subscription.subscription_id);
                            items.insert(0, payload.subscription);
                        });
                        feedback.set(Some("Report subscription updated".to_string()));
                    }
                    Err(_) => feedback.set(Some("Report subscription response unavailable".to_string())),
                },
                Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
                Err(_) => feedback.set(Some("Report subscription update unavailable".to_string())),
            },
            Err(_) => feedback.set(Some("Report subscription request unavailable".to_string())),
        }
    });
}

fn update_reporting_export_file(
    export_files: RwSignal<Vec<ReportingExportFile>>,
    feedback: RwSignal<Option<String>>,
    export_id: String,
    action: ReportingExportAction,
) {
    let route = match action {
        ReportingExportAction::Revoke => reporting_export_revoke_route(&export_id),
        ReportingExportAction::Regenerate => reporting_export_regenerate_route(&export_id),
    };
    let label = match action {
        ReportingExportAction::Revoke => "revoked",
        ReportingExportAction::Regenerate => "regenerated",
    };
    spawn_local(async move {
        match Request::post(&route)
            .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
            .send()
            .await
        {
            Ok(response) if response.ok() => match response.json::<ReportingExportResponse>().await {
                Ok(payload) => {
                    export_files.update(|items| {
                        items.retain(|file| file.export_id != payload.export.export_id);
                        items.insert(0, payload.export);
                    });
                    feedback.set(Some(format!("Report export {label}")));
                }
                Err(_) => feedback.set(Some("Report export response unavailable".to_string())),
            },
            Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
            Err(_) => feedback.set(Some("Report export management unavailable".to_string())),
        }
    });
}

fn request_reporting_export_review(
    selected_run: RwSignal<Option<ReportingRun>>,
    feedback: RwSignal<Option<String>>,
    run_id: String,
) {
    let request = ReportingExportReviewRequest {
        reason: Some("Sensitive export review requested from Reporting workspace".to_string()),
        external_recipients: Some(Vec::new()),
    };
    send_reporting_export_review_request(
        reporting_export_review_route(&run_id),
        request,
        selected_run,
        feedback,
        "Sensitive export review requested",
    );
}

fn approve_reporting_export_review(
    selected_run: RwSignal<Option<ReportingRun>>,
    feedback: RwSignal<Option<String>>,
) {
    if let Some((run_id, review_id)) = reporting_selected_export_review_ids(&selected_run.get_untracked()) {
        send_reporting_export_review_decision(
            reporting_export_review_approve_route(&run_id, &review_id),
            ReportingExportReviewDecisionRequest {
                reason: Some("Approved for controlled finance export".to_string()),
            },
            selected_run,
            feedback,
            "Sensitive export review approved",
        );
    } else {
        feedback.set(Some("Request export review before approval".to_string()));
    }
}

fn reject_reporting_export_review(
    selected_run: RwSignal<Option<ReportingRun>>,
    feedback: RwSignal<Option<String>>,
) {
    if let Some((run_id, review_id)) = reporting_selected_export_review_ids(&selected_run.get_untracked()) {
        send_reporting_export_review_decision(
            reporting_export_review_reject_route(&run_id, &review_id),
            ReportingExportReviewDecisionRequest {
                reason: Some("Rejected until risk is reduced or approval evidence is updated".to_string()),
            },
            selected_run,
            feedback,
            "Sensitive export review rejected",
        );
    } else {
        feedback.set(Some("Request export review before rejection".to_string()));
    }
}

fn send_reporting_export_review_request(
    route: String,
    request: ReportingExportReviewRequest,
    selected_run: RwSignal<Option<ReportingRun>>,
    feedback: RwSignal<Option<String>>,
    success_message: &'static str,
) {
    spawn_local(async move {
        let response = Request::post(&route)
            .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
            .json(&request);
        match response {
            Ok(request) => match request.send().await {
                Ok(response) if response.ok() => match response.json::<ReportingExportReviewResponse>().await {
                    Ok(payload) => {
                        selected_run.set(payload.run);
                        feedback.set(Some(success_message.to_string()));
                    }
                    Err(_) => feedback.set(Some("Export review response unavailable".to_string())),
                },
                Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
                Err(_) => feedback.set(Some("Export review request unavailable".to_string())),
            },
            Err(_) => feedback.set(Some("Export review request unavailable".to_string())),
        }
    });
}

fn send_reporting_export_review_decision(
    route: String,
    request: ReportingExportReviewDecisionRequest,
    selected_run: RwSignal<Option<ReportingRun>>,
    feedback: RwSignal<Option<String>>,
    success_message: &'static str,
) {
    spawn_local(async move {
        let response = Request::post(&route)
            .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
            .json(&request);
        match response {
            Ok(request) => match request.send().await {
                Ok(response) if response.ok() => match response.json::<ReportingExportReviewResponse>().await {
                    Ok(payload) => {
                        selected_run.set(payload.run);
                        feedback.set(Some(success_message.to_string()));
                    }
                    Err(_) => feedback.set(Some("Export review decision response unavailable".to_string())),
                },
                Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
                Err(_) => feedback.set(Some("Export review decision unavailable".to_string())),
            },
            Err(_) => feedback.set(Some("Export review decision unavailable".to_string())),
        }
    });
}

fn create_reporting_share(
    shares: RwSignal<Vec<ReportingShare>>,
    feedback: RwSignal<Option<String>>,
    selected_run: RwSignal<Option<ReportingRun>>,
    share_target_ref: RwSignal<String>,
    share_target_scope: RwSignal<String>,
    share_permission_level: RwSignal<String>,
) {
    let Some(run) = selected_run.get_untracked() else {
        feedback.set(Some("Select a run before sharing".to_string()));
        return;
    };
    let request = ReportingShareRequest {
        resource_kind: Some("run".to_string()),
        resource_id: Some(run.run_id),
        target_scope: Some(share_target_scope.get_untracked()),
        target_ref: Some(share_target_ref.get_untracked()),
        permission_level: Some(share_permission_level.get_untracked()),
        access_review_state: Some("pending".to_string()),
    };
    spawn_local(async move {
        let response = Request::post(&reporting_shares_route())
            .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
            .json(&request);
        match response {
            Ok(request) => match request.send().await {
                Ok(response) if response.ok() => match response.json::<ReportingShareResponse>().await {
                    Ok(payload) => {
                        shares.update(|items| {
                            items.retain(|share| share.share_id != payload.share.share_id);
                            items.insert(0, payload.share);
                        });
                        share_target_ref.set(String::new());
                        feedback.set(Some("Report share created for access review".to_string()));
                    }
                    Err(_) => feedback.set(Some("Report share response unavailable".to_string())),
                },
                Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
                Err(_) => feedback.set(Some("Report share create unavailable".to_string())),
            },
            Err(_) => feedback.set(Some("Report share request unavailable".to_string())),
        }
    });
}

fn update_reporting_share(
    shares: RwSignal<Vec<ReportingShare>>,
    feedback: RwSignal<Option<String>>,
    share_id: String,
    access_review_state: &str,
    permission_level: &str,
) {
    let request = ReportingShareRequest {
        resource_kind: None,
        resource_id: None,
        target_scope: None,
        target_ref: None,
        permission_level: Some(permission_level.to_string()),
        access_review_state: Some(access_review_state.to_string()),
    };
    spawn_local(async move {
        let response = Request::patch(&reporting_share_route(&share_id))
            .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
            .json(&request);
        match response {
            Ok(request) => match request.send().await {
                Ok(response) if response.ok() => match response.json::<ReportingShareResponse>().await {
                    Ok(payload) => {
                        shares.update(|items| {
                            items.retain(|share| share.share_id != payload.share.share_id);
                            items.insert(0, payload.share);
                        });
                        feedback.set(Some("Report share access updated".to_string()));
                    }
                    Err(_) => feedback.set(Some("Report share response unavailable".to_string())),
                },
                Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
                Err(_) => feedback.set(Some("Report share update unavailable".to_string())),
            },
            Err(_) => feedback.set(Some("Report share request unavailable".to_string())),
        }
    });
}

fn delete_reporting_share(
    shares: RwSignal<Vec<ReportingShare>>,
    feedback: RwSignal<Option<String>>,
    share_id: String,
) {
    spawn_local(async move {
        match Request::delete(&reporting_share_route(&share_id))
            .header(REPORTING_CSRF_HEADER, REPORTING_CSRF_TOKEN)
            .send()
            .await
        {
            Ok(response) if response.ok() => match response.json::<ReportingShareResponse>().await {
                Ok(payload) => {
                    shares.update(|items| {
                        items.retain(|share| share.share_id != payload.share.share_id);
                        items.insert(0, payload.share);
                    });
                    feedback.set(Some("Report share revoked".to_string()));
                }
                Err(_) => feedback.set(Some("Report share response unavailable".to_string())),
            },
            Ok(response) => feedback.set(Some(reporting_error_message(&reporting_status_error_code(response.status())).to_string())),
            Err(_) => feedback.set(Some("Report share revoke unavailable".to_string())),
        }
    });
}

fn reporting_inspector(
    report: Option<ReportingDefinition>,
    run: Option<ReportingRun>,
    permissions: ReportingPermissions,
    export_review_confirmed: RwSignal<bool>,
    selected_export_columns: RwSignal<Vec<String>>,
    selected_run: RwSignal<Option<ReportingRun>>,
    recent_runs: RwSignal<Vec<ReportingRun>>,
    feedback: RwSignal<Option<String>>,
    selected_report_key: RwSignal<String>,
    date_from: RwSignal<String>,
    date_to: RwSignal<String>,
    advanced_filters_json: RwSignal<String>,
    selected_metrics: Vec<ReportingMetricDefinition>,
    audit_events: Vec<Value>,
) -> View {
    let report_summary = report
        .as_ref()
        .map(reporting_report_summary)
        .unwrap_or_else(ReportingReportSummary::empty);
    let run_rows = run.as_ref().map(reporting_run_rows).unwrap_or_default();
    let export_formats = run
        .as_ref()
        .map(|run| run.export_formats.clone())
        .unwrap_or_default();
    let export_ready = run.as_ref().is_some_and(|run| run.export_ready);
    let run_id = run.as_ref().map(|run| run.run_id.clone()).unwrap_or_default();

    view! {
        <section class="inspector-panel">
            <section class="reporting-metadata-summary" aria-label="Report metadata summary">
                <p class="eyebrow">"Report summary"</p>
                <h3>{report_summary.title.clone()}</h3>
                <p>{report_summary.description.clone()}</p>
                <dl class="reporting-metadata-grid">
                    {report_summary.rows.clone().into_iter().map(|(label, value)| view! {
                        <div><dt>{label}</dt><dd>{value}</dd></div>
                    }).collect_view()}
                </dl>
            </section>
            <h3>"Snapshot"</h3>
            <dl class="inspector-list">
                {run_rows.into_iter().map(|(label, value)| view! {
                    <div><dt>{label}</dt><dd>{value}</dd></div>
                }).collect_view()}
            </dl>
            {if let Some(run) = run.as_ref() {
                view! {
                    <section class="reporting-freshness-panel" aria-label="Data freshness and accounting cutoff">
                        <h3>"Data Freshness"</h3>
                        <dl class="reporting-metadata-grid">
                            {reporting_freshness_rows(run).into_iter().map(|(label, value)| view! {
                                <div><dt>{label}</dt><dd>{value}</dd></div>
                            }).collect_view()}
                        </dl>
                        <p>{reporting_freshness_guidance(run)}</p>
                    </section>
                }.into_view()
            } else {
                view! {}.into_view()
            }}
            {if let Some(run) = run.as_ref() {
                view! {
                    <section class="reporting-drilldown-panel" aria-label="Report row drilldown links">
                        <h3>"Related records"</h3>
                        <div class="reporting-drilldown-links">
                            {reporting_drilldown_links(run, &permissions).into_iter().map(|(label, route, context)| view! {
                                <a href=route aria-label=format!("Open {}", label)>
                                    <strong>{label}</strong>
                                    <span>{context}</span>
                                </a>
                            }).collect_view()}
                        </div>
                    </section>
                }.into_view()
            } else {
                view! {}.into_view()
            }}
            <details class="enterprise-support-details reporting-metric-glossary" open>
                <summary>"Metric glossary"</summary>
                <div class="reporting-metric-glossary-list" role="list">
                    {if selected_metrics.is_empty() {
                        view! {
                            <article class="enterprise-empty-state reporting-metrics-empty">
                                <strong>"Metric definitions unavailable"</strong>
                                <p>"Select an available report to review business definitions and source lineage."</p>
                            </article>
                        }.into_view()
                    } else {
                        view! {
                            <>
                                {selected_metrics.into_iter().map(|metric| view! {
                                    <article class="reporting-metric-glossary-row" role="listitem">
                                        <strong>{metric.label}</strong>
                                        <span>{metric.business_definition}</span>
                                        <dl>
                                            <div><dt>"Calculation"</dt><dd>{metric.calculation_rule}</dd></div>
                                            <div><dt>"Sources"</dt><dd>{metric.source_tables}</dd></div>
                                            <div><dt>"Freshness"</dt><dd>{metric.freshness}</dd></div>
                                            <div><dt>"Owner"</dt><dd>{metric.owner}</dd></div>
                                            <div><dt>"Caveats"</dt><dd>{metric.caveats}</dd></div>
                                        </dl>
                                    </article>
                                }).collect_view()}
                            </>
                        }.into_view()
                    }}
                </div>
            </details>
            <section class="reporting-audit-timeline" aria-label="Report run audit timeline">
                <h3>"Audit timeline"</h3>
                {if audit_events.is_empty() {
                    view! {
                        <article class="enterprise-empty-state reporting-audit-empty">
                            <strong>"No audit events loaded"</strong>
                            <p>"Select a report run to review the redacted timeline."</p>
                        </article>
                    }.into_view()
                } else {
                    view! {
                        <div class="reporting-audit-timeline-list" role="list">
                            {audit_events.into_iter().map(|event| view! {
                                <article class="reporting-audit-timeline-row" role="listitem">
                                    <strong>{reporting_value_text(&event, "label")}</strong>
                                    <span>{format!("{} - {}", reporting_value_text(&event, "timestamp"), reporting_value_text(&event, "route"))}</span>
                                    <span>{reporting_value_text(&event, "safe_reason")}</span>
                                </article>
                            }).collect_view()}
                        </div>
                    }.into_view()
                }}
            </section>
            {if let Some(run) = run.as_ref() {
                let can_run = permissions.can_run;
                let run_id_for_retry = run.run_id.clone();
                let run_id_for_rerun = run.run_id.clone();
                let run_for_filters = run.clone();
                let support_id = reporting_support_id(run);
                let support_for_copy = support_id.clone();
                let support_for_contact = support_id.clone();
                let error_summary_route = reporting_error_summary_route(&run.run_id);
                view! {
                    <section class="reporting-recovery-panel" aria-label="Failure recovery actions">
                        <h3>"Recovery"</h3>
                        <dl class="inspector-list">
                            <div><dt>"Support ID"</dt><dd>{support_id}</dd></div>
                            <div><dt>"Failure"</dt><dd>{reporting_failure_label(run)}</dd></div>
                            <div><dt>"Next action"</dt><dd>{reporting_recovery_guidance(run)}</dd></div>
                        </dl>
                        <div class="reporting-recovery-actions">
                            <button
                                type="button"
                                class="secondary-action"
                                disabled=move || !can_run || !reporting_retry_allowed(&selected_run.get_untracked())
                                on:click=move |_| retry_reporting_run(run_id_for_retry.clone(), recent_runs, selected_run, feedback, export_review_confirmed)
                            >
                                "Retry"
                            </button>
                            <button
                                type="button"
                                class="secondary-action"
                                disabled=move || !can_run || selected_run.get_untracked().is_none()
                                on:click=move |_| rerun_reporting_run(run_id_for_rerun.clone(), recent_runs, selected_run, feedback, export_review_confirmed)
                            >
                                "Rerun With Same Filters"
                            </button>
                            <button
                                type="button"
                                class="secondary-action"
                                disabled=!can_run
                                on:click=move |_| apply_reporting_recovery_filters(
                                    &run_for_filters,
                                    selected_report_key,
                                    date_from,
                                    date_to,
                                    advanced_filters_json,
                                    feedback
                                )
                            >
                                "Edit Filters"
                            </button>
                            <button
                                type="button"
                                class="secondary-action"
                                on:click=move |_| feedback.set(Some(format!("Contact support with support ID {}", support_for_contact)))
                            >
                                "Contact Support"
                            </button>
                            <button
                                type="button"
                                class="secondary-action"
                                on:click=move |_| feedback.set(Some(format!("Support ID {}", support_for_copy)))
                            >
                                "Copy Support ID"
                            </button>
                            <button
                                type="button"
                                class="secondary-action"
                                disabled=move || !reporting_error_summary_available(&selected_run.get_untracked())
                                on:click=move |_| {
                                    if let Some(window) = web_sys::window() {
                                        let _ = window.location().set_href(&error_summary_route);
                                    }
                                }
                            >
                                "Download Safe Error Summary"
                            </button>
                        </div>
                    </section>
                }.into_view()
            } else {
                view! {}.into_view()
            }}
            <section class="reporting-export-preview" aria-label="Export preview before download">
                <h3>"Export Preview"</h3>
                {if let Some(run) = run.as_ref() {
                    let run_id_for_review = run_id.clone();
                    view! {
                        <dl class="reporting-metadata-grid">
                            <div><dt>"Rows"</dt><dd>{run.row_count.to_string()}</dd></div>
                            <div><dt>"Columns"</dt><dd>{reporting_snapshot_columns(&run.result_snapshot)}</dd></div>
                            <div><dt>"Filters"</dt><dd>{reporting_filters_summary(&run.filters)}</dd></div>
                            <div><dt>"Redaction"</dt><dd>{run.redaction_state.clone()}</dd></div>
                            <div><dt>"Export review"</dt><dd>{reporting_export_risk_label(run, permissions.can_export)}</dd></div>
                            <div><dt>"Review status"</dt><dd>{reporting_export_review_status_label(run)}</dd></div>
                        </dl>
                        <div class="reporting-export-review-actions" aria-label="Sensitive export review actions">
                            <span>{reporting_export_review_reason_label(run)}</span>
                            <button
                                type="button"
                                class="secondary-action"
                                disabled=!reporting_export_review_required(run)
                                on:click=move |_| request_reporting_export_review(selected_run, feedback, run_id_for_review.clone())
                            >
                                "Request Review"
                            </button>
                            <button
                                type="button"
                                class="secondary-action"
                                disabled=move || !permissions.can_export || !reporting_export_review_decision_ready(&selected_run.get_untracked())
                                on:click=move |_| approve_reporting_export_review(selected_run, feedback)
                            >
                                "Approve"
                            </button>
                            <button
                                type="button"
                                class="secondary-action"
                                disabled=move || !permissions.can_export || !reporting_export_review_decision_ready(&selected_run.get_untracked())
                                on:click=move |_| reject_reporting_export_review(selected_run, feedback)
                            >
                                "Reject"
                            </button>
                        </div>
                        <div class="reporting-column-selector" aria-label="Export column selection">
                            <span>"Export columns"</span>
                            {reporting_available_columns(&run.result_snapshot).into_iter().map(|column| {
                                let column_for_toggle = column.clone();
                                let column_for_selected = column.clone();
                                let column_for_pressed = column.clone();
                                let column_label = column.clone();
                                view! {
                                    <button
                                        type="button"
                                        class:active=move || selected_export_columns.get().iter().any(|selected| selected == &column_for_selected)
                                        aria-pressed=move || selected_export_columns.get().iter().any(|selected| selected == &column_for_pressed).to_string()
                                        on:click=move |_| reporting_toggle_column(selected_export_columns, &column_for_toggle)
                                    >
                                        {column_label}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                        <section class="reporting-print-pdf-panel" aria-label="Print and PDF layout quality">
                            <h3>"Print/PDF QA"</h3>
                            <dl class="reporting-metadata-grid">
                                <div><dt>"Header"</dt><dd>"Brand, report title, generated timestamp"</dd></div>
                                <div><dt>"Footer"</dt><dd>"Page number, audit-safe run reference"</dd></div>
                                <div><dt>"Totals"</dt><dd>{format!("{} rows with totals", run.row_count)}</dd></div>
                                <div><dt>"Redaction"</dt><dd>{run.redaction_state.clone()}</dd></div>
                            </dl>
                        </section>
                        <section class="reporting-spreadsheet-qa-panel" aria-label="CSV and XLSX usability">
                            <h3>"Spreadsheet QA"</h3>
                            <dl class="reporting-metadata-grid">
                                <div><dt>"CSV"</dt><dd>"Stable headers, UTF-8, formula-safe cells"</dd></div>
                                <div><dt>"XLSX"</dt><dd>"Workbook with Report and Metadata sheets"</dd></div>
                                <div><dt>"Dates"</dt><dd>{format!("{} to {}", run.date_from, run.date_to)}</dd></div>
                                <div><dt>"Currency"</dt><dd>{reporting_value_text(&run.result_snapshot, "currency_code")}</dd></div>
                            </dl>
                        </section>
                    }.into_view()
                } else {
                    view! {
                        <article class="enterprise-empty-state reporting-export-empty">
                            <strong>"No run selected"</strong>
                            <p>"Run or select a report before reviewing export details."</p>
                        </article>
                    }.into_view()
                }}
                <button
                    type="button"
                    class="secondary-action"
                    disabled=run_id.is_empty()
                    aria-pressed=move || export_review_confirmed.get().to_string()
                    on:click=move |_| export_review_confirmed.set(true)
                >
                    "Mark Preview Reviewed"
                </button>
            </section>
            <h3>"Exports"</h3>
            <div class="grid-tools enterprise-filter-bar">
                {if export_formats.is_empty() {
                    view! {
                        <article class="enterprise-empty-state reporting-export-empty">
                            <strong>"No exports available"</strong>
                            <p>{reporting_export_guidance(permissions.can_export, export_ready, run_id.is_empty())}</p>
                        </article>
                    }.into_view()
                } else {
                    view! {
                        <>
                            {export_formats.into_iter().map(|format| {
                                let route = reporting_export_route(&run_id, &format);
                                let can_export = permissions.can_export;
                                let has_run = !run_id.is_empty();
                                let review_blocked = run
                                    .as_ref()
                                    .is_some_and(|run| reporting_export_review_required(run) && !reporting_export_review_approved(run));
                                let disabled = move || !can_export || !export_ready || !has_run || !export_review_confirmed.get() || review_blocked;
                                view! {
                                    <button
                                        type="button"
                                        class="secondary-action"
                                        disabled=disabled
                                        aria-disabled=move || disabled().to_string()
                                        on:click=move |_| {
                                            if !disabled() {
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
                        </>
                    }.into_view()
                }}
            </div>
            <p class="inspector-guidance">{reporting_export_guidance(permissions.can_export, export_ready, run_id.is_empty())}</p>
            {if permissions.can_view_restricted {
                view! {
                    <details class="enterprise-support-details reporting-support-diagnostics">
                        <summary>"Support diagnostics"</summary>
                        <dl class="inspector-list">
                            <div><dt>"Report key"</dt><dd>{report_summary.technical_key.clone()}</dd></div>
                            <div><dt>"Run route"</dt><dd>{report_summary.technical_run_route.clone()}</dd></div>
                            <div><dt>"Catalog source"</dt><dd>{REPORTING_CATALOG_ROUTE}</dd></div>
                            <div><dt>"Run snapshot"</dt><dd>{if run_id.is_empty() { "No selected run".to_string() } else { "Selected run available".to_string() }}</dd></div>
                            <div><dt>"Export state"</dt><dd>{reporting_export_guidance(permissions.can_export, export_ready, run_id.is_empty())}</dd></div>
                        </dl>
                    </details>
                }.into_view()
            } else {
                view! {}.into_view()
            }}
        </section>
    }.into_view()
}

#[derive(Clone, Debug, PartialEq)]
struct ReportingCatalogCard {
    report_key: String,
    latest_run_id: Option<String>,
    title: String,
    description: String,
    category: String,
    source_summary: String,
    required_filters: String,
    last_run: String,
    state: String,
    formats: String,
    available: bool,
    favorite: bool,
}

struct ReportingReportSummary {
    title: String,
    description: String,
    rows: Vec<(String, String)>,
    technical_key: String,
    technical_run_route: String,
}

impl ReportingReportSummary {
    fn empty() -> Self {
        Self {
            title: "Select a report".to_string(),
            description: "Choose a report from the catalog to see its purpose, source data, required filters, and export options.".to_string(),
            rows: vec![
                ("Data source".to_string(), "Select a report".to_string()),
                ("Required dates".to_string(), "Select a report".to_string()),
                ("Available exports".to_string(), "Select a completed run".to_string()),
                ("Access".to_string(), "Select a report".to_string()),
                ("Restrictions".to_string(), "None selected".to_string()),
                ("Owner".to_string(), "Select a report".to_string()),
                ("Support".to_string(), "Select a report".to_string()),
                ("Version".to_string(), "Select a report".to_string()),
            ],
            technical_key: "No report selected".to_string(),
            technical_run_route: "No report selected".to_string(),
        }
    }
}

fn reporting_catalog_cards(
    reports: &[ReportingDefinition],
    runs: &[ReportingRun],
    search: &str,
    category_filter: &str,
    favorites: &[String],
) -> Vec<ReportingCatalogCard> {
    let normalized_search = search.trim().to_ascii_lowercase();
    let mut cards = reports
        .iter()
        .filter(|report| {
            let category = reporting_report_category(report);
            let matches_category = category_filter.is_empty() || category == category_filter;
            let matches_search = normalized_search.is_empty()
                || report.title.to_ascii_lowercase().contains(&normalized_search)
                || report.description.to_ascii_lowercase().contains(&normalized_search)
                || report.source_summary.to_ascii_lowercase().contains(&normalized_search)
                || reporting_value_text(&report.support_metadata, "owner")
                    .to_ascii_lowercase()
                    .contains(&normalized_search)
                || reporting_value_text(&report.support_metadata, "support_contact")
                    .to_ascii_lowercase()
                    .contains(&normalized_search);
            matches_category && matches_search
        })
        .map(|report| {
            let latest = runs.iter().find(|run| run.report_key == report.report_key);
            ReportingCatalogCard {
                report_key: report.report_key.clone(),
                latest_run_id: latest.map(|run| run.run_id.clone()),
                title: report.title.clone(),
                description: report.description.clone(),
                category: reporting_report_category(report),
                source_summary: report.source_summary.clone(),
                required_filters: joined_or_dash(&report.required_filters),
                last_run: latest
                    .map(|run| compact_reporting_timestamp(run.completed_at.as_deref().unwrap_or(&run.created_at)))
                    .unwrap_or_else(|| "-".to_string()),
                state: if report.available { "Available" } else { "Restricted" }.to_string(),
                formats: joined_or_dash(&report.supported_formats),
                available: report.available,
                favorite: favorites.iter().any(|key| key == &report.report_key),
            }
        })
        .collect::<Vec<_>>();
    cards.sort_by(|left, right| right.favorite.cmp(&left.favorite).then(left.title.cmp(&right.title)));
    cards
}

fn reporting_catalog_categories(reports: &[ReportingDefinition]) -> Vec<String> {
    let mut categories = reports
        .iter()
        .map(reporting_report_category)
        .collect::<Vec<_>>();
    categories.sort();
    categories.dedup();
    categories
}

fn reporting_report_category(report: &ReportingDefinition) -> String {
    let haystack = format!("{} {}", report.title, report.source_summary).to_ascii_lowercase();
    if haystack.contains("audit") {
        "Compliance".to_string()
    } else if haystack.contains("exception") || haystack.contains("hold") || haystack.contains("blocker") {
        "Exceptions".to_string()
    } else if haystack.contains("customer") || haystack.contains("aging") || haystack.contains("receivable") {
        "Customers".to_string()
    } else if haystack.contains("carrier") || haystack.contains("payable") || haystack.contains("cost") {
        "Carriers".to_string()
    } else if haystack.contains("load") {
        "Loads".to_string()
    } else if haystack.contains("executive") || haystack.contains("summary") {
        "Executive".to_string()
    } else if haystack.contains("margin") || haystack.contains("revenue") || haystack.contains("invoice") || haystack.contains("fuel") || haystack.contains("ifta") {
        "Finance".to_string()
    } else {
        "Operations".to_string()
    }
}

fn reporting_recent_report_keys(runs: &[ReportingRun]) -> Vec<(String, String)> {
    let mut recent = Vec::<(String, String)>::new();
    for run in runs {
        if recent.iter().all(|(key, _)| key != &run.report_key) {
            recent.push((run.report_key.clone(), run.report_title.clone()));
        }
        if recent.len() >= 4 {
            break;
        }
    }
    recent
}

fn reporting_report_title(reports: &[ReportingDefinition], report_key: &str) -> String {
    reports
        .iter()
        .find(|report| report.report_key == report_key)
        .map(|report| report.title.clone())
        .unwrap_or_else(|| "Selected report".to_string())
}

fn reporting_toggle_favorite(favorites: RwSignal<Vec<String>>, report_key: &str) {
    favorites.update(|keys| {
        if keys.iter().any(|key| key == report_key) {
            keys.retain(|key| key != report_key);
        } else {
            keys.push(report_key.to_string());
        }
    });
}

fn reporting_report_summary(report: &ReportingDefinition) -> ReportingReportSummary {
    ReportingReportSummary {
        title: report.title.clone(),
        description: report.description.clone(),
        rows: vec![
            ("Data source".to_string(), report.source_summary.clone()),
            ("Required dates".to_string(), joined_or_dash(&report.required_filters)),
            ("Available exports".to_string(), joined_or_dash(&report.supported_formats)),
            ("Access".to_string(), if report.available { "Available to run" } else { "Access restricted" }.to_string()),
            (
                "Restrictions".to_string(),
                if report.restricted {
                    "Restricted financial fields are redacted unless permission allows full detail"
                } else {
                    "Standard finance reporting access"
                }
                .to_string(),
            ),
            ("Owner".to_string(), reporting_value_text(&report.support_metadata, "owner")),
            ("Steward".to_string(), reporting_value_text(&report.support_metadata, "steward")),
            ("Approver".to_string(), reporting_value_text(&report.support_metadata, "approver")),
            ("SLA".to_string(), reporting_value_text(&report.support_metadata, "sla")),
            ("Support".to_string(), reporting_value_text(&report.support_metadata, "support_contact")),
            ("Escalation".to_string(), reporting_value_text(&report.support_metadata, "escalation_path")),
            ("Deprecation".to_string(), reporting_value_text(&report.support_metadata, "deprecation_policy")),
            ("Version".to_string(), reporting_value_text(&report.version_metadata, "current_version")),
            ("Retirement".to_string(), reporting_value_text(&report.version_metadata, "retirement_state")),
            ("Replacement".to_string(), reporting_value_text(&report.version_metadata, "replacement_report")),
            ("Migration".to_string(), reporting_value_text(&report.version_metadata, "migration_notes")),
            ("Compatibility".to_string(), reporting_value_text(&report.version_metadata, "compatibility_window")),
            ("Version control".to_string(), reporting_value_text(&report.version_metadata, "breaking_change_control")),
        ],
        technical_key: report.report_key.clone(),
        technical_run_route: report.run_route.clone(),
    }
}

fn reporting_run_rows(run: &ReportingRun) -> Vec<(String, String)> {
    vec![
        ("Run state".to_string(), reporting_run_state_label(run)),
        ("Progress".to_string(), reporting_run_progress_label(run)),
        ("Date range".to_string(), format!("{} to {}", run.date_from, run.date_to)),
        ("Rows returned".to_string(), run.row_count.to_string()),
        ("Access level".to_string(), run.redaction_state.clone()),
        ("Data source".to_string(), reporting_snapshot_source_summary(&run.result_snapshot)),
        ("Completed at".to_string(), compact_reporting_timestamp(run.completed_at.as_deref().unwrap_or(&run.created_at))),
        ("Failure reason".to_string(), reporting_failure_label(run)),
    ]
}

fn reporting_freshness_rows(run: &ReportingRun) -> Vec<(String, String)> {
    vec![
        (
            "Accounting cutoff".to_string(),
            reporting_value_text(&run.freshness, "accounting_cutoff"),
        ),
        (
            "Timezone".to_string(),
            reporting_value_text(&run.freshness, "timezone"),
        ),
        (
            "As of".to_string(),
            compact_reporting_timestamp(&reporting_value_text(&run.freshness, "as_of_timestamp")),
        ),
        (
            "Source refresh".to_string(),
            compact_reporting_timestamp(&reporting_value_text(&run.freshness, "source_refresh_timestamp")),
        ),
        (
            "Closed period".to_string(),
            reporting_closed_period_label(&reporting_value_text(&run.freshness, "closed_period_status")),
        ),
        (
            "Lock rules".to_string(),
            reporting_period_lock_rules_label(&run.freshness),
        ),
    ]
}

fn reporting_freshness_guidance(run: &ReportingRun) -> String {
    let status = reporting_value_text(&run.freshness, "closed_period_status");
    if status == "crosses_closed_period_boundary" {
        return "This run crosses locked and open accounting periods; compare totals before export.".to_string();
    }
    if run
        .freshness
        .get("incomplete_source_boundary")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return "This run touches incomplete source data and should be rerun after refresh.".to_string();
    }
    "Historical freshness context is preserved with this run.".to_string()
}

fn reporting_closed_period_label(status: &str) -> String {
    match status {
        "closed_period" => "Closed period".to_string(),
        "crosses_closed_period_boundary" => "Crosses closed and open periods".to_string(),
        "open_period" => "Open period".to_string(),
        value if value.is_empty() || value == "Unavailable" => "Unavailable".to_string(),
        value => value.replace('_', " "),
    }
}

fn reporting_period_lock_rules_label(freshness: &Value) -> String {
    let rules = freshness.get("period_lock_rules").unwrap_or(&Value::Null);
    let closed_locked = rules
        .get("closed_periods_locked")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let future_blocked = rules
        .get("future_source_dates_blocked")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    match (closed_locked, future_blocked) {
        (true, true) => "Closed periods locked; future sources blocked".to_string(),
        (true, false) => "Closed periods locked".to_string(),
        (false, true) => "Future sources blocked".to_string(),
        (false, false) => "No lock rules returned".to_string(),
    }
}

fn reporting_catalog_route(include_runs: bool) -> String {
    format!("{REPORTING_CATALOG_ROUTE}?include_runs={include_runs}")
}

fn reporting_presets_route() -> String {
    format!("{REPORTING_CATALOG_ROUTE}/presets")
}

fn reporting_preset_route(preset_id: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/presets/{preset_id}")
}

fn reporting_metrics_route(report_key: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/{report_key}/metrics")
}

fn reporting_versions_route(report_key: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/{report_key}/versions")
}

fn reporting_reconciliation_route() -> String {
    format!("{REPORTING_CATALOG_ROUTE}/reconciliation")
}

fn reporting_schedules_route() -> String {
    format!("{REPORTING_CATALOG_ROUTE}/schedules")
}

fn reporting_schedule_route(schedule_id: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/schedules/{schedule_id}")
}

fn reporting_subscriptions_route() -> String {
    format!("{REPORTING_CATALOG_ROUTE}/subscriptions")
}

fn reporting_subscription_route(subscription_id: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/subscriptions/{subscription_id}")
}

fn reporting_shares_route() -> String {
    format!("{REPORTING_CATALOG_ROUTE}/shares")
}

fn reporting_share_route(share_id: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/shares/{share_id}")
}

fn reporting_run_detail_route(run_id: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/runs/{run_id}")
}

fn reporting_run_audit_route(run_id: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/runs/{run_id}/audit")
}

fn reporting_retry_route(run_id: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/runs/{run_id}/retry")
}

fn reporting_rerun_route(run_id: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/runs/{run_id}/rerun")
}

fn reporting_error_summary_route(run_id: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/runs/{run_id}/error-summary")
}

fn reporting_cancel_route(run_id: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/runs/{run_id}/cancel")
}

fn reporting_subscription_event_label(event_type: &str) -> &'static str {
    match event_type {
        "report_ready" => "Report ready",
        "failed" => "Failed",
        "threshold_exceeded" => "Threshold exceeded",
        "anomaly" => "Anomaly",
        "export_expiring" => "Export expiring",
        _ => "Alert",
    }
}

fn reporting_subscription_scope_label(target_scope: &str) -> &'static str {
    match target_scope {
        "team" => "Team",
        "role" => "Role",
        _ => "User",
    }
}

fn reporting_export_route(run_id: &str, format: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/runs/{run_id}/export?format={format}")
}

fn reporting_export_review_route(run_id: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/runs/{run_id}/export-review")
}

fn reporting_export_review_approve_route(run_id: &str, review_id: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/runs/{run_id}/export-review/{review_id}/approve")
}

fn reporting_export_review_reject_route(run_id: &str, review_id: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/runs/{run_id}/export-review/{review_id}/reject")
}

fn reporting_exports_route() -> String {
    format!("{REPORTING_CATALOG_ROUTE}/exports")
}

fn reporting_export_revoke_route(export_id: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/exports/{export_id}/revoke")
}

fn reporting_export_regenerate_route(export_id: &str) -> String {
    format!("{REPORTING_CATALOG_ROUTE}/exports/{export_id}/regenerate")
}

fn non_empty_string(value: String) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn reporting_filter_value(filters: &Value, key: &str) -> String {
    filters
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_default()
}

fn reporting_run_state_label(run: &ReportingRun) -> String {
    if reporting_run_retained(run) {
        return "Retained".to_string();
    }
    if reporting_run_expired(run) {
        return "Expired".to_string();
    }
    match run.status.as_str() {
        "completed" => "Complete".to_string(),
        "failed" => "Failed".to_string(),
        "running" => "Running".to_string(),
        "queued" => "Queued".to_string(),
        "canceling" => "Canceling".to_string(),
        "timed_out" => "Timed out".to_string(),
        "cancelled" => "Cancelled".to_string(),
        value if value.is_empty() => "Unknown".to_string(),
        value => value.to_string(),
    }
}

fn reporting_run_progress_label(run: &ReportingRun) -> String {
    let state = run
        .progress
        .get("state")
        .and_then(Value::as_str)
        .unwrap_or(run.status.as_str());
    let detail = run
        .progress
        .get("detail")
        .and_then(Value::as_str)
        .unwrap_or("Progress details are unavailable");
    let percent = run
        .progress
        .get("percent")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    format!("{} - {}%", detail, percent.max(0).min(100))
}

fn reporting_reconciliation_text(reconciliation: &Value, key: &str) -> String {
    let Some(value) = reconciliation.get(key) else {
        return "Unavailable".to_string();
    };
    if let Some(text) = value.as_str() {
        if key.ends_with("_at") || key == "source_cutoff" {
            return compact_reporting_timestamp(text);
        }
        return text.replace('_', " ");
    }
    if let Some(number) = value.as_i64() {
        return number.to_string();
    }
    "Unavailable".to_string()
}

fn reporting_reconciliation_warnings(reconciliation: &Value) -> String {
    reconciliation
        .get("variance_warnings")
        .and_then(Value::as_array)
        .map(|items| {
            let warnings = items
                .iter()
                .filter_map(Value::as_str)
                .map(|value| value.replace('_', " "))
                .collect::<Vec<_>>();
            if warnings.is_empty() {
                "None".to_string()
            } else {
                warnings.join(", ")
            }
        })
        .unwrap_or_else(|| "Unavailable".to_string())
}

fn reporting_value_text(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(|text| {
            if key == "timestamp" {
                compact_reporting_timestamp(text)
            } else {
                text.to_string()
            }
        })
        .unwrap_or_else(|| "Unavailable".to_string())
}

fn reporting_drilldown_links(
    run: &ReportingRun,
    permissions: &ReportingPermissions,
) -> Vec<(String, String, String)> {
    if run.redaction_state == "financial_restricted" && !permissions.can_view_restricted {
        return Vec::new();
    }
    let context = format!("Preserve context from {} run {}", run.report_title, run.run_id);
    match run.report_key.as_str() {
        "load_revenue" | "margin_summary" => vec![
            ("Loads".to_string(), "/loads".to_string(), context.clone()),
            ("Customers".to_string(), "/customers".to_string(), context.clone()),
            ("Accounting".to_string(), "/accounting".to_string(), context),
        ],
        "carrier_cost" => vec![
            ("Carriers".to_string(), "/carriers".to_string(), context.clone()),
            ("Loads".to_string(), "/loads".to_string(), context),
        ],
        "document_billing" => vec![
            ("Documents".to_string(), "/documents".to_string(), context.clone()),
            ("Accounting".to_string(), "/accounting".to_string(), context),
        ],
        "credit_memo_workflow" => vec![
            ("Accounting".to_string(), "/accounting".to_string(), context.clone()),
            ("AR Aging".to_string(), "/accounting?view=aging".to_string(), context.clone()),
            ("Payments".to_string(), "/accounting?view=payments".to_string(), context.clone()),
            ("Disputes".to_string(), "/accounting?view=disputes".to_string(), context.clone()),
            ("Statements".to_string(), "/accounting?view=statements".to_string(), context),
        ],
        "customer_statement_workflow" => vec![
            ("Statements".to_string(), "/accounting?view=statements".to_string(), context.clone()),
            ("Customers".to_string(), "/customers".to_string(), context.clone()),
            ("AR Aging".to_string(), "/accounting?view=aging".to_string(), context.clone()),
            ("Payments".to_string(), "/accounting?view=payments".to_string(), context.clone()),
            ("Disputes".to_string(), "/accounting?view=disputes".to_string(), context),
        ],
        "collections_cadence_workflow" => vec![
            ("Collections".to_string(), "/accounting?view=collections".to_string(), context.clone()),
            ("Customers".to_string(), "/customers".to_string(), context.clone()),
            ("AR Aging".to_string(), "/accounting?view=aging".to_string(), context.clone()),
            ("Overdue".to_string(), "/accounting?view=overdue".to_string(), context.clone()),
            ("Contact History".to_string(), "/contact-log".to_string(), context),
        ],
        "tax_fee_governance_workflow" => vec![
            ("Accounting".to_string(), "/accounting".to_string(), context.clone()),
            ("Line Items".to_string(), "/accounting?view=line-items".to_string(), context.clone()),
            ("Statements".to_string(), "/accounting?view=statements".to_string(), context.clone()),
            ("Exports".to_string(), "/reporting?panel=exports".to_string(), context.clone()),
            ("Sync".to_string(), "/accounting?view=sync".to_string(), context),
        ],
        "currency_policy_workflow" => vec![
            ("Accounting".to_string(), "/accounting".to_string(), context.clone()),
            ("Payments".to_string(), "/accounting?view=payments".to_string(), context.clone()),
            ("Statements".to_string(), "/accounting?view=statements".to_string(), context.clone()),
            ("Exports".to_string(), "/reporting?panel=exports".to_string(), context.clone()),
            ("Sync".to_string(), "/accounting?view=sync".to_string(), context),
        ],
        "revenue_recognition_workflow" => vec![
            ("Accounting".to_string(), "/accounting".to_string(), context.clone()),
            ("AR Aging".to_string(), "/accounting?view=aging".to_string(), context.clone()),
            ("Invoices".to_string(), "/accounting?view=invoices".to_string(), context.clone()),
            ("Closeout".to_string(), "/loads?view=closeout".to_string(), context.clone()),
            ("Periods".to_string(), "/accounting?view=periods".to_string(), context),
        ],
        "gl_mapping_workflow" => vec![
            ("Accounting".to_string(), "/accounting".to_string(), context.clone()),
            ("Line Items".to_string(), "/accounting?view=line-items".to_string(), context.clone()),
            ("Credit Memos".to_string(), "/accounting?view=credit-memos".to_string(), context.clone()),
            ("Payments".to_string(), "/accounting?view=payments".to_string(), context.clone()),
            ("Sync".to_string(), "/accounting?view=sync".to_string(), context),
        ],
        "invoice_numbering_workflow" => vec![
            ("Accounting".to_string(), "/accounting".to_string(), context.clone()),
            ("Invoices".to_string(), "/accounting?view=invoices".to_string(), context.clone()),
            ("Data Quality".to_string(), "/reporting?panel=data-quality".to_string(), context.clone()),
            ("Audit".to_string(), "/audit".to_string(), context.clone()),
            ("Exports".to_string(), "/reporting?panel=exports".to_string(), context),
        ],
        "customer_billing_profile_workflow" => vec![
            ("Customers".to_string(), "/customers".to_string(), context.clone()),
            ("Readiness".to_string(), "/accounting?view=billing-readiness".to_string(), context.clone()),
            ("Documents".to_string(), "/documents".to_string(), context.clone()),
            ("Data Quality".to_string(), "/reporting?panel=data-quality".to_string(), context.clone()),
            ("Invoices".to_string(), "/accounting?view=invoices".to_string(), context),
        ],
        "remittance_policy_workflow" => vec![
            ("Statements".to_string(), "/accounting?view=statements".to_string(), context.clone()),
            ("PDFs".to_string(), "/accounting?view=pdfs".to_string(), context.clone()),
            ("Exports".to_string(), "/reporting?panel=exports".to_string(), context.clone()),
            ("Payments".to_string(), "/accounting?view=payments".to_string(), context.clone()),
            ("Portal".to_string(), "/customer-portal".to_string(), context),
        ],
        "adjustment_approval_workflow" => vec![
            ("Adjustments".to_string(), "/accounting?view=adjustments".to_string(), context.clone()),
            ("Line Items".to_string(), "/accounting?view=line-items".to_string(), context.clone()),
            ("Credit Memos".to_string(), "/accounting?view=credit-memos".to_string(), context.clone()),
            ("Periods".to_string(), "/accounting?view=periods".to_string(), context.clone()),
            ("Audit".to_string(), "/audit".to_string(), context),
        ],
        "invoice_revision_workflow" => vec![
            ("Invoices".to_string(), "/accounting?view=invoices".to_string(), context.clone()),
            ("AR Aging".to_string(), "/accounting?view=aging".to_string(), context.clone()),
            ("Customers".to_string(), "/customers".to_string(), context.clone()),
            ("Disputes".to_string(), "/accounting?view=disputes".to_string(), context.clone()),
            ("Audit".to_string(), "/audit".to_string(), context),
        ],
        "refund_workflow" => vec![
            ("Refunds".to_string(), "/accounting?view=refunds".to_string(), context.clone()),
            ("Payments".to_string(), "/accounting?view=payments".to_string(), context.clone()),
            ("AR Aging".to_string(), "/accounting?view=aging".to_string(), context.clone()),
            ("Statements".to_string(), "/accounting?view=statements".to_string(), context.clone()),
            ("Reconciliation".to_string(), "/accounting?view=reconciliation".to_string(), context),
        ],
        "customer_portal_exposure_workflow" => vec![
            ("Portal".to_string(), "/customer-portal".to_string(), context.clone()),
            ("Invoices".to_string(), "/accounting?view=invoices".to_string(), context.clone()),
            ("PDFs".to_string(), "/accounting?view=pdfs".to_string(), context.clone()),
            ("Disputes".to_string(), "/accounting?view=disputes".to_string(), context.clone()),
            ("Statements".to_string(), "/accounting?view=statements".to_string(), context),
        ],
        "accounting_dashboard_workflow" => vec![
            ("Accounting".to_string(), "/accounting".to_string(), context.clone()),
            ("Payments".to_string(), "/accounting?view=payments".to_string(), context.clone()),
            ("Disputes".to_string(), "/accounting?view=disputes".to_string(), context.clone()),
            ("Sync".to_string(), "/accounting?view=sync".to_string(), context.clone()),
            ("Collections".to_string(), "/accounting?view=collections".to_string(), context),
        ],
        "accounting_data_quality_workflow" => vec![
            ("Data Quality".to_string(), "/reporting?panel=data-quality".to_string(), context.clone()),
            ("Invoices".to_string(), "/accounting?view=invoices".to_string(), context.clone()),
            ("Documents".to_string(), "/documents".to_string(), context.clone()),
            ("Sync".to_string(), "/accounting?view=sync".to_string(), context.clone()),
            ("Periods".to_string(), "/accounting?view=periods".to_string(), context),
        ],
        "load_closeout_dependency_workflow" => vec![
            ("Closeout".to_string(), "/loads?view=closeout".to_string(), context.clone()),
            ("Readiness".to_string(), "/accounting?view=billing-readiness".to_string(), context.clone()),
            ("Documents".to_string(), "/documents".to_string(), context.clone()),
            ("Invoices".to_string(), "/accounting?view=invoices".to_string(), context.clone()),
            ("Periods".to_string(), "/accounting?view=periods".to_string(), context),
        ],
        "accounting_reconciliation_workflow" => vec![
            ("Reconciliation".to_string(), "/accounting?view=reconciliation".to_string(), context.clone()),
            ("Sync".to_string(), "/accounting?view=sync".to_string(), context.clone()),
            ("Invoices".to_string(), "/accounting?view=invoices".to_string(), context.clone()),
            ("Payments".to_string(), "/accounting?view=payments".to_string(), context.clone()),
            ("Audit".to_string(), "/audit".to_string(), context),
        ],
        "accounting_notification_workflow" => vec![
            ("Notifications".to_string(), "/accounting?view=notifications".to_string(), context.clone()),
            ("Invoices".to_string(), "/accounting?view=invoices".to_string(), context.clone()),
            ("Payments".to_string(), "/accounting?view=payments".to_string(), context.clone()),
            ("Disputes".to_string(), "/accounting?view=disputes".to_string(), context.clone()),
            ("Collections".to_string(), "/accounting?view=collections".to_string(), context),
        ],
        "role_based_accounting_views_workflow" => vec![
            ("Role Views".to_string(), "/accounting?view=role-views".to_string(), context.clone()),
            ("Dashboard".to_string(), "/accounting?view=dashboard".to_string(), context.clone()),
            ("AR Aging".to_string(), "/accounting?view=aging".to_string(), context.clone()),
            ("Reconciliation".to_string(), "/accounting?view=reconciliation".to_string(), context.clone()),
            ("Observability".to_string(), "/accounting?view=observability".to_string(), context),
        ],
        "audit_activity" => vec![("Audit".to_string(), "/audit".to_string(), context)],
        _ => vec![("Loads".to_string(), "/loads".to_string(), context)],
    }
}

fn reporting_run_cancel_supported(run: &ReportingRun) -> bool {
    run.lifecycle
        .get("cancellation_supported")
        .and_then(Value::as_bool)
        .unwrap_or_else(|| matches!(run.status.as_str(), "queued" | "running" | "canceling"))
}

fn reporting_workspace_state_label(
    report: Option<&ReportingDefinition>,
    date_from: &str,
    date_to: &str,
    permissions: &ReportingPermissions,
    running: bool,
    run: Option<&ReportingRun>,
) -> &'static str {
    if running {
        return "Running";
    }
    if !permissions.can_run {
        return "Permission Denied";
    }
    let Some(report) = report else {
        return "Missing Required Filters";
    };
    if !report.available {
        return "Permission Denied";
    }
    if !reporting_date_is_valid(date_from) || !reporting_date_is_valid(date_to) || date_to < date_from {
        return "Missing Required Filters";
    }
    if let Some(run) = run {
        if reporting_run_retained(run) {
            return "Retained";
        }
        if reporting_run_expired(run) {
            return "Expired";
        }
        if run.status == "failed" {
            return "Failed";
        }
        if run.status == "queued" || run.status == "running" || run.status == "canceling" {
            return "Running";
        }
        if run.status == "timed_out" {
            return "Timed Out";
        }
        if !permissions.can_export || !run.export_ready {
            return "Export Restricted";
        }
        if run.status == "completed" {
            return "Complete";
        }
    }
    "Ready"
}

fn reporting_workspace_state_action(
    report: Option<&ReportingDefinition>,
    date_from: &str,
    date_to: &str,
    permissions: &ReportingPermissions,
    running: bool,
    run: Option<&ReportingRun>,
) -> &'static str {
    match reporting_workspace_state_label(report, date_from, date_to, permissions, running, run) {
        "Ready" => "Run Report is available",
        "Missing Required Filters" => "Select a report and complete required dates",
        "Permission Denied" => "Request reporting access before running",
        "Export Restricted" => "Review run state or request export permission",
        "Running" => "Wait for the current run to finish",
        "Failed" => "Review the failure reason or rerun",
        "Timed Out" => "Rerun with narrower filters or try again",
        "Complete" => "Review or export the selected run",
        "Expired" => "Create a fresh run before export",
        "Retained" => "Run is retained under reporting lifecycle policy",
        _ => "Review reporting state",
    }
}

fn reporting_incomplete_state(
    report: Option<&ReportingDefinition>,
    run: Option<&ReportingRun>,
    date_from: &str,
    date_to: &str,
    permissions: &ReportingPermissions,
) -> Option<(&'static str, &'static str, &'static str)> {
    if !permissions.can_run {
        return Some((
            "Reporting access needed",
            "You can review available reporting information, but running reports requires additional access.",
            "Request access",
        ));
    }
    if report.is_none() {
        return Some((
            "Select a report",
            "Choose a report from the catalog before setting filters or running.",
            "Select report",
        ));
    }
    if !reporting_date_is_valid(date_from) || !reporting_date_is_valid(date_to) || date_to < date_from {
        return Some((
            "Required dates incomplete",
            "Enter Date from and Date to, or use a date shortcut.",
            "Set dates",
        ));
    }
    if let Some(run) = run {
        if !run.export_ready {
            return Some((
                "Export not ready",
                "Review the run state or rerun the report before exporting.",
                "Review run",
            ));
        }
    }
    None
}

fn reporting_run_retained(run: &ReportingRun) -> bool {
    run.lifecycle
        .get("legal_hold")
        .and_then(|hold| hold.get("active"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn reporting_run_expired(run: &ReportingRun) -> bool {
    run.lifecycle
        .get("expired_by_policy")
        .and_then(Value::as_bool)
        .unwrap_or(false)
        || run.status == "expired"
}

fn reporting_filters_summary(filters: &Value) -> String {
    if filters.get("redacted").and_then(Value::as_bool).unwrap_or(false) {
        return "Filters redacted".to_string();
    }
    let Some(map) = filters.as_object() else {
        return "No optional filters".to_string();
    };
    if map.is_empty() {
        return "No optional filters".to_string();
    }
    let mut parts = map
        .iter()
        .take(3)
        .map(|(key, value)| format!("{}={}", key.replace('_', " "), reporting_value_label(value)))
        .collect::<Vec<_>>();
    if map.len() > 3 {
        parts.push(format!("+{} more", map.len() - 3));
    }
    parts.join(", ")
}

fn reporting_snapshot_columns(snapshot: &Value) -> String {
    let Some(first_row) = snapshot
        .get("rows")
        .and_then(Value::as_array)
        .and_then(|rows| rows.first())
        .and_then(Value::as_object)
    else {
        return "No preview columns available".to_string();
    };
    let mut columns = first_row.keys().take(6).cloned().collect::<Vec<_>>();
    columns.sort();
    if first_row.len() > columns.len() {
        columns.push(format!("+{} more", first_row.len() - columns.len()));
    }
    columns.join(", ")
}

fn reporting_available_columns(snapshot: &Value) -> Vec<String> {
    let Some(first_row) = snapshot
        .get("rows")
        .and_then(Value::as_array)
        .and_then(|rows| rows.first())
        .and_then(Value::as_object)
    else {
        return Vec::new();
    };
    let mut columns = first_row
        .keys()
        .filter(|key| !matches!(key.as_str(), "redaction_state"))
        .cloned()
        .collect::<Vec<_>>();
    columns.sort();
    columns
}

fn reporting_toggle_column(selected_export_columns: RwSignal<Vec<String>>, column: &str) {
    selected_export_columns.update(|columns| {
        if columns.iter().any(|selected| selected == column) {
            columns.retain(|selected| selected != column);
        } else {
            columns.push(column.to_string());
            columns.sort();
        }
    });
}

fn reporting_merge_selected_columns(filters: &mut Option<Value>, columns: &[String]) {
    if columns.is_empty() {
        return;
    }
    let mut object = filters
        .take()
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default();
    object.insert(
        "selected_columns".to_string(),
        Value::Array(columns.iter().cloned().map(Value::String).collect()),
    );
    *filters = Some(Value::Object(object));
}

fn reporting_filter_columns(filters: &Value) -> Vec<String> {
    filters
        .get("selected_columns")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
}

fn reporting_export_risk_label(run: &ReportingRun, can_export: bool) -> String {
    if !can_export {
        return "Export permission required".to_string();
    }
    if !run.export_ready {
        return "Export is not ready".to_string();
    }
    if run.redaction_state == "financial_restricted" {
        return "Restricted financial fields are redacted".to_string();
    }
    if run.row_count > 1000 {
        return "Large export; review filters before download".to_string();
    }
    "Ready after preview review".to_string()
}

fn reporting_export_review_required(run: &ReportingRun) -> bool {
    run.export_review
        .get("required")
        .and_then(Value::as_bool)
        .unwrap_or_else(|| {
            run.row_count >= 1000
                || matches!(
                    run.report_key.as_str(),
                    "load_revenue" | "carrier_cost" | "margin_summary" | "fuel_ifta"
                )
                || matches!(
                    run.report_key.as_str(),
                    "margin_summary" | "fuel_ifta" | "document_billing" | "audit_activity"
                )
        })
}

fn reporting_export_review_approved(run: &ReportingRun) -> bool {
    run.export_review
        .get("approved")
        .and_then(Value::as_bool)
        .unwrap_or_else(|| {
            run.export_review
                .get("status")
                .and_then(Value::as_str)
                == Some("approved")
        })
}

fn reporting_export_review_status_label(run: &ReportingRun) -> String {
    let status = run
        .export_review
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or(if reporting_export_review_required(run) { "missing" } else { "not_required" });
    match status {
        "approved" => "Approved".to_string(),
        "rejected" => "Rejected".to_string(),
        "pending" => "Pending review".to_string(),
        "not_required" => "Not required".to_string(),
        _ => "Review required".to_string(),
    }
}

fn reporting_export_review_reason_label(run: &ReportingRun) -> String {
    let reasons = run
        .export_review
        .get("risk_reasons")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(reporting_export_review_reason_copy)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if reasons.is_empty() {
        "No sensitive export review risks detected".to_string()
    } else {
        format!("Risk reasons: {}", reasons.join(", "))
    }
}

fn reporting_export_review_reason_copy(reason: &str) -> String {
    match reason {
        "restricted_fields" => "restricted fields".to_string(),
        "large_row_count" => "large row count".to_string(),
        "cross_functional_dataset" => "cross-functional dataset".to_string(),
        "external_recipients" => "external recipients".to_string(),
        value => value.replace('_', " "),
    }
}

fn reporting_export_review_decision_ready(run: &Option<ReportingRun>) -> bool {
    run.as_ref()
        .and_then(|run| {
            run.export_review
                .get("review")
                .and_then(|review| review.get("review_id"))
                .and_then(Value::as_str)
        })
        .is_some()
}

fn reporting_selected_export_review_ids(run: &Option<ReportingRun>) -> Option<(String, String)> {
    let run = run.as_ref()?;
    let review_id = run
        .export_review
        .get("review")
        .and_then(|review| review.get("review_id"))
        .and_then(Value::as_str)?;
    Some((run.run_id.clone(), review_id.to_string()))
}

fn reporting_run_actor_label(run: &ReportingRun) -> String {
    run.created_by_user_id
        .as_ref()
        .map(|_| "Run by reporting user".to_string())
        .unwrap_or_else(|| "Actor unavailable".to_string())
}

fn reporting_run_duration_label(run: &ReportingRun) -> String {
    let started = run
        .lifecycle
        .get("started_at")
        .and_then(Value::as_str)
        .unwrap_or(&run.created_at);
    let completed = run
        .completed_at
        .as_deref()
        .or_else(|| run.lifecycle.get("failed_at").and_then(Value::as_str))
        .unwrap_or(started);
    format!(
        "{} to {}",
        compact_reporting_timestamp(started),
        compact_reporting_timestamp(completed)
    )
}

fn reporting_failure_label(run: &ReportingRun) -> String {
    if run.status != "failed" {
        return if run.export_ready {
            "Export ready".to_string()
        } else {
            "Export unavailable".to_string()
        };
    }
    run.failure
        .get("failure_message_redacted")
        .and_then(Value::as_str)
        .or_else(|| run.failure.get("failure_code").and_then(Value::as_str))
        .or(run.error_code.as_deref())
        .map(str::to_string)
        .unwrap_or_else(|| "Run failed safely".to_string())
}

fn reporting_error_summary_available(run: &Option<ReportingRun>) -> bool {
    run.as_ref().is_some_and(|run| {
        matches!(run.status.as_str(), "failed" | "timed_out" | "cancelled")
            || run.failure.get("failure_code").and_then(Value::as_str).is_some()
    })
}

fn reporting_retry_allowed(run: &Option<ReportingRun>) -> bool {
    run.as_ref().is_some_and(|run| {
        run.recovery
            .get("retry_allowed")
            .and_then(Value::as_bool)
            .unwrap_or_else(|| matches!(run.status.as_str(), "failed" | "timed_out" | "cancelled"))
    })
}

fn reporting_support_id(run: &ReportingRun) -> String {
    if !run.support_id.trim().is_empty() {
        return run.support_id.clone();
    }
    run.recovery
        .get("support_id")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| format!("FR-{}", run.run_id.chars().take(12).collect::<String>()))
}

fn reporting_recovery_guidance(run: &ReportingRun) -> String {
    if reporting_retry_allowed(&Some(run.clone())) {
        return "Retry is available with an idempotency key; use rerun when the original filters should be reproduced.".to_string();
    }
    if reporting_error_summary_available(&Some(run.clone())) {
        return "Download the safe error summary and edit filters before rerunning.".to_string();
    }
    "No recovery action is required for the selected run.".to_string()
}

fn apply_reporting_recovery_filters(
    run: &ReportingRun,
    selected_report_key: RwSignal<String>,
    date_from: RwSignal<String>,
    date_to: RwSignal<String>,
    advanced_filters_json: RwSignal<String>,
    feedback: RwSignal<Option<String>>,
) {
    selected_report_key.set(run.report_key.clone());
    date_from.set(run.date_from.clone());
    date_to.set(run.date_to.clone());
    let filters = run.filters.as_object().filter(|object| !object.is_empty());
    advanced_filters_json.set(
        filters
            .and_then(|_| serde_json::to_string_pretty(&run.filters).ok())
            .unwrap_or_default(),
    );
    feedback.set(Some("Filters loaded from the selected run".to_string()));
}

fn reporting_filter_payload(
    advanced_input: &str,
    allow_advanced_filters: bool,
    customer: &str,
    carrier: &str,
    load_status: &str,
    mode: &str,
    office: &str,
    include_archived: bool,
) -> Result<Option<Value>, &'static str> {
    let mut filters = Map::new();
    reporting_insert_filter(&mut filters, "customer", customer);
    reporting_insert_filter(&mut filters, "carrier", carrier);
    reporting_insert_filter(&mut filters, "load_status", load_status);
    reporting_insert_filter(&mut filters, "mode", mode);
    reporting_insert_filter(&mut filters, "office_team", office);
    if include_archived {
        filters.insert("include_archived".to_string(), Value::Bool(true));
    }

    let advanced = advanced_input.trim();
    if allow_advanced_filters && !advanced.is_empty() {
        match serde_json::from_str::<Value>(advanced).map_err(|_| "finance_report_filter_invalid")? {
            Value::Object(map) => {
                for (key, value) in map {
                    filters.insert(key, value);
                }
            }
            _ => return Err("finance_report_filter_invalid"),
        }
    }

    if filters.is_empty() {
        Ok(None)
    } else {
        Ok(Some(Value::Object(filters)))
    }
}

fn reporting_insert_filter(filters: &mut Map<String, Value>, key: &str, value: &str) {
    let trimmed = value.trim();
    if !trimmed.is_empty() {
        filters.insert(key.to_string(), Value::String(trimmed.to_string()));
    }
}

fn reporting_filter_control_error(customer: &str, carrier: &str, office: &str) -> Option<&'static str> {
    if [customer, carrier, office]
        .iter()
        .any(|value| value.len() > 120 || value.contains('{') || value.contains('}') || value.contains('[') || value.contains(']'))
    {
        return Some("Use names or codes in filter fields, not raw JSON");
    }
    None
}

fn reporting_run_disabled(
    report: Option<&ReportingDefinition>,
    date_from: &str,
    date_to: &str,
    advanced_filters_json: &str,
    allow_advanced_filters: bool,
    filter_control_error: Option<&'static str>,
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
    if let Some(message) = filter_control_error {
        return Some(message);
    }
    if allow_advanced_filters && !advanced_filters_json.trim().is_empty() {
        if serde_json::from_str::<Value>(advanced_filters_json).is_err() {
            return Some(reporting_error_message("finance_report_filter_invalid"));
        }
    }
    if !allow_advanced_filters && !advanced_filters_json.trim().is_empty() {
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

fn reporting_date_from_error(date_from: &str, date_to: &str) -> Option<&'static str> {
    if date_from.is_empty() {
        return Some("Date from is required");
    }
    if !reporting_date_is_valid(date_from) {
        return Some("Use a valid date from value");
    }
    if reporting_date_is_valid(date_to) && date_to < date_from {
        return Some("Date from must be on or before date to");
    }
    None
}

fn reporting_date_to_error(date_from: &str, date_to: &str) -> Option<&'static str> {
    if date_to.is_empty() {
        return Some("Date to is required");
    }
    if !reporting_date_is_valid(date_to) {
        return Some("Use a valid date to value");
    }
    if reporting_date_is_valid(date_from) && date_to < date_from {
        return Some("Date to must be on or after date from");
    }
    None
}

fn reporting_date_shortcut_key(label: &str) -> &'static str {
    match label {
        "Today" => "today",
        "This Week" => "this_week",
        "This Month" => "this_month",
        "Last 30 Days" => "last_30_days",
        "Quarter" => "quarter",
        "Year To Date" => "year_to_date",
        _ => "today",
    }
}

fn reporting_apply_date_shortcut(shortcut: &str, date_from: RwSignal<String>, date_to: RwSignal<String>) {
    if let Some((from, to)) = reporting_date_range_for_shortcut(shortcut, &reporting_current_date()) {
        date_from.set(from);
        date_to.set(to);
    }
}

fn reporting_date_range_for_shortcut(shortcut: &str, base_date: &str) -> Option<(String, String)> {
    let base_days = reporting_date_to_days(base_date)?;
    let today = reporting_days_to_date(base_days);
    let mut parts = today.split('-');
    let year = parts.next()?.parse::<i32>().ok()?;
    let month = parts.next()?.parse::<u32>().ok()?;

    match shortcut {
        "today" => Some((today.clone(), today)),
        "this_week" => {
            let weekday = (base_days + 3).rem_euclid(7);
            Some((
                reporting_days_to_date(base_days - weekday),
                reporting_days_to_date(base_days + (6 - weekday)),
            ))
        }
        "this_month" => Some((format!("{year:04}-{month:02}-01"), today)),
        "last_30_days" => Some((reporting_days_to_date(base_days - 29), today)),
        "quarter" => {
            let quarter_month = (((month - 1) / 3) * 3) + 1;
            Some((format!("{year:04}-{quarter_month:02}-01"), today))
        }
        "year_to_date" => Some((format!("{year:04}-01-01"), today)),
        _ => None,
    }
}

#[cfg(target_arch = "wasm32")]
fn reporting_current_date() -> String {
    let date = js_sys::Date::new_0();
    format!(
        "{:04}-{:02}-{:02}",
        date.get_full_year(),
        date.get_month() + 1,
        date.get_date()
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn reporting_current_date() -> String {
    "2026-06-24".to_string()
}

fn reporting_date_to_days(value: &str) -> Option<i32> {
    let mut parts = value.split('-');
    let year = parts.next()?.parse::<i32>().ok()?;
    let month = parts.next()?.parse::<u32>().ok()?;
    let day = parts.next()?.parse::<u32>().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }

    Some(reporting_days_from_civil(year, month, day))
}

fn reporting_days_to_date(days: i32) -> String {
    let (year, month, day) = reporting_civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

fn reporting_days_from_civil(year: i32, month: u32, day: u32) -> i32 {
    let year = year - (month <= 2) as i32;
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = (year - era * 400) as u32;
    let month_prime = month as i32 + if month > 2 { -3 } else { 9 };
    let day_of_year = ((153 * month_prime + 2) / 5) as u32 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146097 + day_of_era as i32 - 719468
}

fn reporting_civil_from_days(days: i32) -> (i32, u32, u32) {
    let days = days + 719468;
    let era = if days >= 0 { days } else { days - 146096 } / 146097;
    let day_of_era = (days - era * 146097) as u32;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36524 - day_of_era / 146096) / 365;
    let year = year_of_era as i32 + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    };
    let year = year + (month <= 2) as i32;

    (year, month, day)
}

fn reporting_run_idempotency_key(report_key: &str, date_from: &str, date_to: &str) -> String {
    let millis = js_sys::Date::now() as u64;
    format!("reporting-run-{report_key}-{date_from}-{date_to}-{millis}")
}

fn reporting_recovery_idempotency_key(action: &str, run_id: &str) -> String {
    let millis = js_sys::Date::now() as u64;
    format!("reporting-{action}-{run_id}-{millis}")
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
        "finance_report_incomplete_source_boundary" => "Reporting date range includes incomplete future source data",
        "finance_report_restricted" => "Restricted finance permission required",
        "finance_report_export_not_permitted" => "Report export permission required",
        "finance_report_export_not_found" => "Report export not found",
        "finance_report_export_not_ready" => "Report export is not ready",
        "finance_report_export_review_required" => "Sensitive export review approval required",
        "finance_report_export_review_rejected" => "Sensitive export review was rejected",
        "finance_report_export_review_not_found" => "Sensitive export review not found",
        "finance_report_export_review_failed" => "Sensitive export review failed",
        "finance_report_retry_not_allowed" => "Retry is only available for failed, timed out, or cancelled runs",
        "finance_report_error_summary_unavailable" => "Safe error summary is only available for failed runs",
        "finance_report_export_format_unsupported" => "Report export format is not supported",
        "finance_report_expired_export_blocked" => "Expired report runs cannot be exported",
        "finance_report_export_management_failed" => "Report export management failed",
        "finance_report_rate_limited" => "Reporting is receiving too many requests",
        "finance_report_timeout" => "Report run timed out safely",
        "finance_report_row_limit_exceeded" => "Report result is too large",
        "finance_report_source_row_limit_exceeded" => "Report source range is too large",
        "finance_report_filter_invalid" => "Advanced filters must be valid JSON",
        "finance_report_preset_invalid" => "Report preset needs a name and report",
        "finance_report_preset_conflict" => "A preset with that name already exists",
        "finance_report_preset_not_found" => "Report preset not found",
        "finance_report_preset_unavailable" => "Report presets are temporarily unavailable",
        "finance_report_schedule_invalid" => "Report schedule needs a name, report, and recurrence",
        "finance_report_schedule_conflict" => "A schedule with that name already exists",
        "finance_report_schedule_not_found" => "Report schedule not found",
        "finance_report_schedule_unavailable" => "Report schedules are temporarily unavailable",
        "finance_report_subscription_invalid" => "Report subscription needs a name and event",
        "finance_report_subscription_conflict" => "A subscription with that name already exists",
        "finance_report_subscription_not_found" => "Report subscription not found",
        "finance_report_subscription_unavailable" => "Report subscriptions are temporarily unavailable",
        "finance_report_share_invalid" => "Report share needs a resource, target, and permission",
        "finance_report_share_conflict" => "Report share conflicts with an existing access record",
        "finance_report_share_not_found" => "Report share not found",
        "finance_report_share_unavailable" => "Report sharing is temporarily unavailable",
        "finance_report_limit_invalid" => "Run history page size is invalid",
        "finance_report_status_invalid" => "Run history status filter is invalid",
        "finance_report_cursor_invalid" => "Run history cursor is invalid",
        "finance_report_run_failed" => "Report run failed",
        "finance_report_cancel_failed" => "Report cancel failed",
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
    fn reporting_run_controls_require_report_dates_permissions_and_filters() {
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
            reporting_run_disabled(Some(&report), "", "2026-06-30", "", true, None, &permissions, false),
            Some("Date from and date to are required")
        );
        assert_eq!(
            reporting_run_disabled(
                Some(&report),
                "2026-07-01",
                "2026-06-30",
                "",
                true,
                None,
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
                true,
                None,
                &permissions,
                false
            ),
            Some("Advanced filters must be valid JSON")
        );
        assert_eq!(
            reporting_run_disabled(
                Some(&report),
                "2026-06-01",
                "2026-06-30",
                r#"{"customer":"Acme"}"#,
                true,
                None,
                &permissions,
                false
            ),
            None
        );
        assert_eq!(
            reporting_run_disabled(
                Some(&report),
                "2026-06-01",
                "2026-06-30",
                "",
                false,
                reporting_filter_control_error("{bad", "", ""),
                &permissions,
                false
            ),
            Some("Use names or codes in filter fields, not raw JSON")
        );
        assert_eq!(
            reporting_filter_payload("", false, "Acme", "Best Carrier", "delivered", "truckload", "Chicago", true)
                .expect("filters should build")
                .is_some(),
            true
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
            "Customer filter",
            "Carrier filter",
            "Load status filter",
            "Advanced JSON filters",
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
            ("finance_report_filter_invalid", "Advanced filters must be valid JSON"),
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
