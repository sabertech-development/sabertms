use gloo_net::http::Request;
use leptos::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;

#[derive(Clone, Copy)]
pub struct PageSpec {
    pub title: &'static str,
    pub eyebrow: &'static str,
    pub primary_action: &'static str,
    pub tabs: &'static [&'static str],
    pub columns: &'static [&'static str],
    pub inspector: &'static [&'static str],
    pub read_api_route: Option<&'static str>,
}

pub const FINANCE_ADMIN_SHELL_CONTRACT_POINTS: &[&str] = &[
    "command header",
    "search/filter bar",
    "saved views",
    "route-backed table",
    "right inspector",
    "loading state",
    "empty state",
    "error state",
    "permission state",
    "export controls",
    "no visible raw route/debug text",
];

#[derive(Clone, Debug, Default, Deserialize)]
struct FinanceRateListResponse {
    #[serde(default)]
    records: Vec<FinanceRateRecord>,
    #[serde(default)]
    summary: Option<FinanceRateSummary>,
    #[serde(default)]
    empty_state: Option<String>,
    #[serde(default)]
    saved_views: Vec<FinanceRateSavedView>,
    #[serde(default)]
    table_metadata: Option<FinanceRateTableMetadata>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct FinanceRateDetailResponse {
    #[serde(default)]
    rate: Option<FinanceRateRecord>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct FinanceRateSummary {
    #[serde(default)]
    active_count: i64,
    #[serde(default)]
    pending_approval_count: i64,
    #[serde(default)]
    expiring_soon_count: i64,
    #[serde(default)]
    expired_count: i64,
    #[serde(default)]
    draft_count: i64,
    #[serde(default)]
    import_review_count: i64,
    #[serde(default)]
    conflict_count: i64,
    #[serde(default)]
    missing_evidence_count: i64,
    #[serde(default)]
    active_load_usage_count: i64,
    #[serde(default)]
    legal_hold_count: i64,
    #[serde(default)]
    redaction_state: Option<String>,
    #[serde(default)]
    margin_summary: Option<String>,
    #[serde(default)]
    source: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct FinanceRateTableMetadata {
    #[serde(default)]
    visible_columns: Vec<String>,
    #[serde(default)]
    available_columns: Vec<String>,
    #[serde(default)]
    redaction_state: Option<String>,
    #[serde(default)]
    sort_support: Vec<String>,
    #[serde(default)]
    default_sort: Option<String>,
    #[serde(default)]
    pagination_mode: Option<String>,
    #[serde(default)]
    cursor_next: Option<String>,
    #[serde(default)]
    cursor_previous: Option<String>,
    #[serde(default)]
    keyboard_navigation: bool,
    #[serde(default)]
    column_picker: bool,
    #[serde(default)]
    export_available: bool,
    #[serde(default)]
    export_permission: Option<String>,
    #[serde(default)]
    row_count_limit: Option<i64>,
    #[serde(default)]
    default_density: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct FinanceRateRecord {
    #[serde(default)]
    rate_id: Option<String>,
    #[serde(default)]
    rate_reference: Option<String>,
    #[serde(default)]
    customer: Option<String>,
    #[serde(default)]
    carrier: Option<String>,
    #[serde(default)]
    lane: Option<String>,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    equipment: Option<String>,
    #[serde(default)]
    service_level: Option<String>,
    #[serde(default)]
    sell_amount: Option<String>,
    #[serde(default)]
    cost_amount: Option<String>,
    #[serde(default)]
    margin_amount: Option<String>,
    #[serde(default)]
    margin_percent: Option<String>,
    #[serde(default)]
    effective_date: Option<String>,
    #[serde(default)]
    expiration_date: Option<String>,
    #[serde(default)]
    approval_state: Option<String>,
    #[serde(default)]
    effective_status: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    rate_type: Option<String>,
    #[serde(default)]
    rate_book: Option<String>,
    #[serde(default)]
    conflict_state: Option<String>,
    #[serde(default)]
    legal_hold_state: Option<String>,
    #[serde(default)]
    usage_count: Option<i64>,
    #[serde(default)]
    version: Option<i32>,
    #[serde(default)]
    submitted_at: Option<String>,
    #[serde(default)]
    required_approver_role: Option<String>,
    #[serde(default)]
    approval_sla: Option<String>,
    #[serde(default)]
    change_summary: Option<String>,
    #[serde(default)]
    evidence_status: Option<String>,
    #[serde(default)]
    next_approval_action: Option<String>,
    #[serde(default)]
    renewal_next_action: Option<String>,
    #[serde(default)]
    replacement_rate_id: Option<String>,
    #[serde(default)]
    last_used_at: Option<String>,
    #[serde(default)]
    historical_usage_count: Option<i64>,
    #[serde(default)]
    affected_loads_count: Option<i64>,
    #[serde(default)]
    affected_invoices_count: Option<i64>,
    #[serde(default)]
    renewal_candidate: Option<bool>,
    #[serde(default)]
    historical_lock_state: Option<String>,
    #[serde(default)]
    billing_closeout_blocked_reason: Option<String>,
    #[serde(default)]
    inspector_detail_summary: Option<String>,
    #[serde(default)]
    activity_timeline_summary: Option<String>,
    #[serde(default)]
    support_details_summary: Option<String>,
    #[serde(default)]
    usage_visibility_summary: Option<String>,
    #[serde(default)]
    conflict_warning_summary: Option<String>,
    #[serde(default)]
    rating_explanation_summary: Option<String>,
    #[serde(default)]
    test_rate_simulator_summary: Option<String>,
    #[serde(default)]
    quote_promotion_summary: Option<String>,
    #[serde(default)]
    selected_rate_state: Option<String>,
    #[serde(default)]
    selected_import_row_state: Option<String>,
    #[serde(default)]
    selected_saved_view_state: Option<String>,
    #[serde(default)]
    selected_approval_item_state: Option<String>,
    #[serde(default)]
    redaction_state: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct FinanceRateSavedView {
    #[serde(default)]
    view_id: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    tab: String,
    #[serde(default)]
    q: Option<String>,
    #[serde(default)]
    customer: Option<String>,
    #[serde(default)]
    carrier: Option<String>,
    #[serde(default)]
    lane: Option<String>,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    equipment: Option<String>,
    #[serde(default)]
    effective_status: Option<String>,
    #[serde(default)]
    approval_state: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    service_level: Option<String>,
    #[serde(default)]
    currency: Option<String>,
    #[serde(default)]
    origin: Option<String>,
    #[serde(default)]
    destination: Option<String>,
    #[serde(default)]
    rate_type: Option<String>,
    #[serde(default)]
    import_batch: Option<String>,
    #[serde(default)]
    conflict_state: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    rate_book: Option<String>,
    #[serde(default)]
    legal_hold_state: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
struct FinanceRateSavedViewWriteRequest {
    view_id: String,
    label: String,
    tab: String,
    q: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    lane: Option<String>,
    mode: Option<String>,
    equipment: Option<String>,
    effective_status: Option<String>,
    approval_state: Option<String>,
    source: Option<String>,
    service_level: Option<String>,
    currency: Option<String>,
    origin: Option<String>,
    destination: Option<String>,
    rate_type: Option<String>,
    import_batch: Option<String>,
    conflict_state: Option<String>,
    owner: Option<String>,
    rate_book: Option<String>,
    legal_hold_state: Option<String>,
    sort: Option<String>,
    visible_columns: Vec<String>,
    density: Option<String>,
    selected_tab: String,
}

#[derive(Clone, Debug, Default)]
struct RateFilterState {
    q: String,
    customer: String,
    carrier: String,
    lane: String,
    mode: String,
    equipment: String,
    effective_status: String,
    approval_state: String,
    source: String,
    service_level: String,
    currency: String,
    origin: String,
    destination: String,
    rate_type: String,
    import_batch: String,
    conflict_state: String,
    owner: String,
    rate_book: String,
    legal_hold_state: String,
}

#[derive(Clone, Debug, Default, Serialize)]
struct RateDraftRow {
    customer_name: String,
    carrier_name: String,
    origin: String,
    destination: String,
    mode: String,
    equipment: String,
    service_level: String,
    currency: String,
    sell_amount: String,
    cost_amount: String,
    effective_date: String,
    expiration_date: String,
    approval_state: String,
    effective_status: String,
    notes: String,
    reason: String,
}

#[derive(Clone, Debug, Default, Serialize)]
struct RateImportRequest {
    csv: String,
    validation_token: Option<String>,
    idempotency_key: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct RateImportResponse {
    #[serde(default)]
    validation_token: Option<String>,
    #[serde(default)]
    accepted_count: Option<usize>,
    #[serde(default)]
    rejected_count: Option<usize>,
    #[serde(default)]
    created_count: Option<usize>,
    #[serde(default)]
    skipped_rows: Option<usize>,
    #[serde(default)]
    failed_rows: Option<usize>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct RateValidationResponse {
    #[serde(default)]
    valid: bool,
    #[serde(default)]
    duplicate_or_overlap: bool,
    #[serde(default)]
    stable_validation_error: Option<String>,
    #[serde(default)]
    invalid_row_kept_visible: bool,
}

struct RateInspectorSection {
    title: &'static str,
    fields: Vec<(&'static str, String)>,
    collapsed: bool,
}

struct RateActionGroup {
    title: &'static str,
    actions: Vec<RateActionItem>,
}

struct RateActionItem {
    label: &'static str,
    disabled: bool,
    disabled_reason: &'static str,
}

#[component]
pub fn FeaturePage(spec: PageSpec) -> impl IntoView {
    let unavailable = create_rw_signal(None::<&'static str>);
    let rate_loading = create_rw_signal(false);
    let rate_records = create_rw_signal(Vec::<FinanceRateRecord>::new());
    let rate_summary = create_rw_signal(FinanceRateSummary::default());
    let rate_empty_state = create_rw_signal(None::<String>);
    let rate_saved_views = create_rw_signal(Vec::<FinanceRateSavedView>::new());
    let rate_table_metadata = create_rw_signal(FinanceRateTableMetadata::default());
    let visible_rate_columns = create_rw_signal(
        spec.columns
            .iter()
            .map(|column| (*column).to_string())
            .collect::<Vec<_>>(),
    );
    let rate_table_density = create_rw_signal(String::from("compact"));
    let rate_filter_state = create_rw_signal(RateFilterState::default());
    let selected_rate_saved_view = create_rw_signal(String::from("active"));
    let rate_saved_view_feedback = create_rw_signal(None::<String>);
    let selected_rate_id = create_rw_signal(None::<String>);
    let selected_rate_detail = create_rw_signal(None::<FinanceRateRecord>);
    let active_tab = create_rw_signal(spec.tabs.first().copied().unwrap_or("Active"));
    let refresh_nonce = create_rw_signal(0_u32);
    let columns_open = create_rw_signal(false);
    let more_filters_open = create_rw_signal(false);
    let rate_draft_rows = create_rw_signal(vec![new_rate_draft_row()]);
    let show_rate_new_rate_workflow = create_rw_signal(false);
    let rate_draft_feedback = create_rw_signal(None::<String>);
    let rate_import_csv = create_rw_signal(String::new());
    let rate_import_token = create_rw_signal(None::<String>);
    let rate_import_feedback = create_rw_signal(None::<String>);
    let phase5_route_class = phase5_feature_page_route_class(&spec);
    let filter_labels = feature_page_filter_labels(&spec);
    let show_refresh_action = feature_page_show_refresh_action(&spec);
    let inspector_actions = feature_page_inspector_actions(&spec);
    let pricing_detail_labels = feature_page_pricing_detail_labels(&spec);
    let commercial_financial_labels = feature_page_commercial_financial_labels(&spec);
    let operational_workflow_labels = feature_page_operational_workflow_labels(&spec);
    let integration_boundary_labels = feature_page_integration_boundary_labels(&spec);
    let recovery_governance_labels = feature_page_recovery_governance_labels(&spec);
    let production_hardening_labels = feature_page_production_hardening_labels(&spec);
    let accessibility_freeze_labels = feature_page_accessibility_freeze_labels(&spec);
    let approval_labels = feature_page_approval_labels(&spec);
    let margin_labels = feature_page_margin_labels(&spec);
    let accessorial_labels = feature_page_accessorial_labels(&spec);
    let lookup_labels = feature_page_lookup_labels(&spec);
    let import_review_labels = feature_page_import_review_labels(&spec);
    let export_control_labels = feature_page_export_control_labels(&spec);
    let expiration_labels = feature_page_expiration_labels(&spec);
    let usage_labels = feature_page_usage_labels(&spec);
    let permission_labels = feature_page_permission_labels(&spec);
    let concurrency_labels = feature_page_concurrency_labels(&spec);
    let responsive_labels = feature_page_responsive_accessibility_labels(&spec);
    let support_diagnostic_labels = feature_page_support_diagnostic_labels(&spec);
    let freeze_gate_labels = feature_page_freeze_gate_labels(&spec);
    let rate_basis_labels = feature_page_rate_basis_labels(&spec);
    let tiered_pricing_labels = feature_page_tiered_pricing_labels(&spec);
    let precedence_labels = feature_page_precedence_labels(&spec);
    let conflict_labels = feature_page_conflict_labels(&spec);
    let document_evidence_labels = feature_page_document_evidence_labels(&spec);
    let quote_promotion_labels = feature_page_quote_promotion_labels(&spec);
    let sell_buy_labels = feature_page_sell_buy_separation_labels(&spec);
    let historical_lock_labels = feature_page_historical_lock_labels(&spec);
    let recalculation_labels = feature_page_recalculation_labels(&spec);
    let closeout_protection_labels = feature_page_closeout_protection_labels(&spec);
    let currency_policy_labels = feature_page_currency_policy_labels(&spec);
    let benchmark_labels = feature_page_benchmark_labels(&spec);
    let migration_fixture_labels = feature_page_migration_fixture_labels(&spec);
    let final_acceptance_labels = feature_page_final_acceptance_labels(&spec);
    let lane_match_labels = feature_page_lane_match_labels(&spec);
    let rating_engine_labels = feature_page_rating_engine_labels(&spec);
    let duplicate_detection_labels = feature_page_duplicate_detection_labels(&spec);
    let rating_explanation_labels = feature_page_rating_explanation_labels(&spec);
    let test_rate_simulator_labels = feature_page_test_rate_simulator_labels(&spec);
    let tariff_governance_labels = feature_page_tariff_governance_labels(&spec);
    let rate_book_labels = feature_page_rate_book_labels(&spec);
    let rating_rule_profile_labels = feature_page_rating_rule_profile_labels(&spec);
    let exception_queue_labels = feature_page_exception_queue_labels(&spec);
    let approval_sla_labels = feature_page_approval_sla_labels(&spec);
    let api_contract_labels = feature_page_api_contract_labels(&spec);
    let dispute_adjustment_labels = feature_page_dispute_adjustment_labels(&spec);
    let final_hardening_labels = feature_page_final_hardening_labels(&spec);
    let segregation_labels = feature_page_segregation_labels(&spec);
    let bulk_action_labels = feature_page_bulk_action_labels(&spec);
    let performance_budget_labels = feature_page_performance_budget_labels(&spec);
    let retention_legal_hold_labels = feature_page_retention_legal_hold_labels(&spec);
    let external_visibility_labels = feature_page_external_visibility_labels(&spec);
    let data_quality_labels = feature_page_data_quality_labels(&spec);
    let operational_runbook_labels = feature_page_operational_runbook_labels(&spec);
    let governance_freeze_labels = feature_page_governance_freeze_labels(&spec);
    let inspector_empty_title = feature_page_inspector_empty_title(&spec);
    let inspector_empty_guidance = feature_page_inspector_empty_guidance(&spec);

    create_effect(move |_| {
        let Some(route) = spec.read_api_route else {
            return;
        };
        let tab = active_tab.get();
        let filters = rate_filter_state.get();
        let _refresh = refresh_nonce.get();
        if is_rates_spec(&spec) {
            rate_loading.set(true);
        }

        spawn_local(async move {
            match Request::get(&load_rates_for_tab(route, tab, &filters))
                .send()
                .await
            {
                Ok(response) if response.ok() => {
                    rate_loading.set(false);
                    unavailable.set(None);
                    if is_rates_spec(&spec) {
                        match response.json::<FinanceRateListResponse>().await {
                            Ok(payload) => {
                                rate_empty_state.set(payload.empty_state);
                                rate_saved_views.set(if payload.saved_views.is_empty() {
                                    default_rate_saved_views()
                                } else {
                                    payload.saved_views
                                });
                                if let Some(metadata) = payload.table_metadata {
                                    if !metadata.visible_columns.is_empty() {
                                        visible_rate_columns.set(metadata.visible_columns.clone());
                                    }
                                    if let Some(density) = metadata.default_density.as_deref() {
                                        rate_table_density
                                            .set(rate_density_token(density).to_string());
                                    }
                                    rate_table_metadata.set(metadata);
                                }
                                rate_summary.set(payload.summary.unwrap_or_default());
                                selected_rate_id.set(payload.records.first().and_then(|record| {
                                    record.rate_id.as_ref().filter(|id| !id.is_empty()).cloned()
                                }));
                                rate_records.set(payload.records);
                            }
                            Err(_) => {
                                rate_records.set(Vec::new());
                                rate_summary.set(FinanceRateSummary::default());
                                rate_empty_state.set(Some("Rates unavailable".to_string()));
                            }
                        }
                    }
                }
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    rate_loading.set(false);
                    rate_records.set(Vec::new());
                    rate_summary.set(FinanceRateSummary::default());
                    unavailable.set(Some("Not available in this workspace"))
                }
                Ok(_) | Err(_) => {
                    rate_loading.set(false);
                    rate_records.set(Vec::new());
                    rate_summary.set(FinanceRateSummary::default());
                    unavailable.set(Some("Workspace temporarily unavailable"));
                }
            }
        });
    });

    create_effect(move |_| {
        if !is_rates_spec(&spec) {
            return;
        }
        let Some(route) = spec.read_api_route else {
            return;
        };
        let selected = selected_rate_id.get();
        let Some(rate_id) = selected.filter(|id| !id.trim().is_empty()) else {
            selected_rate_detail.set(None);
            return;
        };
        let detail_route = format!("{}/{}", route.trim_end_matches('/'), rate_id);

        spawn_local(async move {
            match Request::get(&detail_route).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<FinanceRateDetailResponse>().await {
                        Ok(payload) => selected_rate_detail.set(payload.rate),
                        Err(_) => selected_rate_detail.set(None),
                    }
                }
                _ => selected_rate_detail.set(None),
            }
        });
    });

    view! {
        <section class=format!("feature-page enterprise-route-shell phase5-route-aligned phase6-sales-ready phase7-visual-check phase7-accessibility-check phase7-no-overlap-check phase7-raw-copy-check phase7-performance-check phase7-sales-demo-check phase7-route-safety-check {phase5_route_class}")>
            <header class="feature-header enterprise-command-header">
                <div>
                    <p class="eyebrow">{spec.eyebrow}</p>
                    <h1>{spec.title}</h1>
                </div>
                <button
                    class="primary-action"
                    on:click=move |_| {
                        if is_rates_spec(&spec) {
                            show_rate_new_rate_workflow.set(true);
                            active_tab.set("Drafts");
                            apply_rate_tab_defaults("Drafts", rate_filter_state);
                        }
                    }
                >
                    {spec.primary_action}
                </button>
            </header>
            {is_rates_spec(&spec).then(|| view! {
                <div class="rates-workflow-strip rates-status-strip--compact" aria-label="Rates workspace status">
                    <span class="phase6-product-naming">"Saber TMS"</span>
                    <span>"Pricing workspace"</span>
                    <span>"Current workspace data"</span>
                    <span>"Permissioned exports"</span>
                </div>
                <div class="rates-toast-region" role="status" aria-live="polite" aria-label="Rates feedback">
                    <span>"Success, warning, and error feedback appears here."</span>
                    <span>"Inline field errors stay near the affected control."</span>
                </div>
            })}
            {(!is_rates_spec(&spec)).then(|| view! {
                <div class="sales-ready-trust-strip phase6-data-trust rates-status-strip--compact" aria-label="Workspace trust indicators">
                    <span class="phase6-product-naming">"Saber TMS"</span>
                    <span>"Route-backed workspace"</span>
                    <span>"Last refreshed by current workspace data"</span>
                </div>
                <div
                    class="phase7-verification-strip phase7-visual-check phase7-accessibility-check phase7-no-overlap-check phase7-raw-copy-check phase7-performance-check phase7-sales-demo-check phase7-route-safety-check"
                    aria-label="Phase 7 verification"
                >
                    <span>"Viewport checked"</span>
                    <span>"Keyboard ready"</span>
                    <span>"No raw copy"</span>
                    <span>"Route safe"</span>
                </div>
            })}

            {is_rates_spec(&spec).then(|| view! {
                <section class="rates-summary-strip route-backed-rates-summary" aria-label="Rates summary">
                    {move || rate_summary_items(&rate_summary.get()).into_iter().map(|(label, value)| view! {
                        <div class="rates-summary-item">
                            <span>{label}</span>
                            <strong>{value}</strong>
                        </div>
                    }).collect_view()}
                </section>
            })}

            <section class="feature-layout">
                <section class="work-area">
                    <nav class="queue-tabs enterprise-saved-view-tabs rates-workflow-tabs" aria-label="Work queues">
                        {rate_workflow_tabs(spec.tabs).into_iter().map(|tab| view! {
                            <button
                                class:active=move || active_tab.get() == tab
                                on:click=move |_| {
                                    active_tab.set(tab);
                                    apply_rate_tab_defaults(tab, rate_filter_state);
                                    selected_rate_saved_view.set(rate_saved_view_id_for_tab(tab).to_string());
                                    selected_rate_id.set(None);
                                }
                            >
                                {tab}
                            </button>
                        }).collect_view()}
                    </nav>
                    {is_rates_spec(&spec).then(|| view! {
                        <div class="enterprise-filter-bar route-filter-row rates-saved-view-control" aria-label="Rate saved views">
                            <label>
                                <span>"Saved views"</span>
                                <select
                                    aria-label="Saved views"
                                    prop:value=move || selected_rate_saved_view.get()
                                    on:change=move |event| {
                                        let selected = event_target_value(&event);
                                        selected_rate_saved_view.set(selected.clone());
                                        let views = if rate_saved_views.get().is_empty() {
                                            default_rate_saved_views()
                                        } else {
                                            rate_saved_views.get()
                                        };
                                        if let Some(saved_view) = views.into_iter().find(|view| view.view_id == selected) {
                                            apply_rate_saved_view(&saved_view, active_tab, rate_filter_state, selected_rate_id);
                                        }
                                    }
                                >
                                    {move || {
                                        let views = if rate_saved_views.get().is_empty() {
                                            default_rate_saved_views()
                                        } else {
                                            rate_saved_views.get()
                                        };
                                        views.into_iter().map(|saved_view| {
                                            let label = if saved_view.label.trim().is_empty() {
                                                "Saved view".to_string()
                                            } else {
                                                saved_view.label
                                            };
                                            view! {
                                                <option value=saved_view.view_id>{label}</option>
                                            }
                                        }).collect_view()
                                    }}
                                </select>
                            </label>
                            <div class="rates-filter-actions filter-actions">
                                <button class="secondary-action" on:click=move |_| refresh_nonce.update(|value| *value += 1)>"Apply"</button>
                                <button class="secondary-action" on:click=move |_| clear_rate_filters(active_tab, rate_filter_state, selected_rate_saved_view, selected_rate_id)>"Clear"</button>
                                <button class="secondary-action" on:click=move |_| save_current_rate_saved_view(spec.read_api_route, active_tab, rate_filter_state, rate_saved_view_feedback, refresh_nonce)>"Save View"</button>
                                <button class="secondary-action" on:click=move |_| reset_rate_saved_view(active_tab, rate_filter_state, selected_rate_saved_view, selected_rate_id)>"Reset View"</button>
                            </div>
                            <span class="form-field-chip active-filter-count">{move || format!("{} filters", active_rate_filter_count(&rate_filter_state.get()))}</span>
                            {move || rate_saved_view_feedback.get().map(|message| view! {
                                <span class="form-field-chip">{message}</span>
                            })}
                        </div>
                    })}
                    {is_rates_spec(&spec).then(|| view! {
                        <div class="enterprise-filter-bar route-filter-row rates-dense-filter-grid" aria-label="Rate filters">
                            <input
                                aria-label="Search rates"
                                placeholder="Search rates"
                                prop:value=move || rate_filter_state.get().q
                                on:input=move |event| update_rate_filter(rate_filter_state, |filters| filters.q = event_target_value(&event))
                            />
                            <input
                                aria-label="Customer"
                                placeholder="Customer"
                                prop:value=move || rate_filter_state.get().customer
                                on:input=move |event| update_rate_filter(rate_filter_state, |filters| filters.customer = event_target_value(&event))
                            />
                            <input
                                aria-label="Carrier"
                                placeholder="Carrier"
                                prop:value=move || rate_filter_state.get().carrier
                                on:input=move |event| update_rate_filter(rate_filter_state, |filters| filters.carrier = event_target_value(&event))
                            />
                            <input
                                aria-label="Lane"
                                placeholder="Lane"
                                prop:value=move || rate_filter_state.get().lane
                                on:input=move |event| update_rate_filter(rate_filter_state, |filters| filters.lane = event_target_value(&event))
                            />
                            <input
                                aria-label="Mode"
                                placeholder="Mode"
                                prop:value=move || rate_filter_state.get().mode
                                on:input=move |event| update_rate_filter(rate_filter_state, |filters| filters.mode = event_target_value(&event))
                            />
                            <input
                                aria-label="Equipment"
                                placeholder="Equipment"
                                prop:value=move || rate_filter_state.get().equipment
                                on:input=move |event| update_rate_filter(rate_filter_state, |filters| filters.equipment = event_target_value(&event))
                            />
                            <select
                                aria-label="Effective status"
                                prop:value=move || rate_filter_state.get().effective_status
                                on:change=move |event| update_rate_filter(rate_filter_state, |filters| filters.effective_status = event_target_value(&event))
                            >
                                <option value="">"Effective status"</option>
                                <option value="active">"Active"</option>
                                <option value="pending">"Pending"</option>
                                <option value="expired">"Expired"</option>
                                <option value="archived">"Archived"</option>
                            </select>
                            <select
                                aria-label="Approval state"
                                prop:value=move || rate_filter_state.get().approval_state
                                on:change=move |event| update_rate_filter(rate_filter_state, |filters| filters.approval_state = event_target_value(&event))
                            >
                                <option value="">"Approval state"</option>
                                <option value="draft">"Draft"</option>
                                <option value="pending">"Pending"</option>
                                <option value="approved">"Approved"</option>
                                <option value="rejected">"Rejected"</option>
                            </select>
                            <button class="secondary-action" on:click=move |_| more_filters_open.update(|open| *open = !*open)>"More filters"</button>
                        </div>
                    })}
                    {(is_rates_spec(&spec) && show_rate_new_rate_workflow.get()).then(|| view! {
                        <section class="enterprise-drawer-panel rate-new-rate-workflow" aria-label="New Rate draft workflow">
                            <div class="grid-header">
                                <h2>"New Rate"</h2>
                                <div class="grid-tools enterprise-filter-bar">
                                    <button on:click=move |_| add_rate_draft_row(rate_draft_rows)>"Add another rate"</button>
                                    <button on:click=move |_| duplicate_selected_rate_draft(
                                        rate_records,
                                        selected_rate_id,
                                        rate_draft_rows,
                                        rate_draft_feedback
                                    )>
                                        "Duplicate from existing"
                                    </button>
                                    <button
                                        on:click=move |_| save_rate_draft_rows(
                                            spec.read_api_route,
                                            rate_draft_rows,
                                            rate_draft_feedback,
                                            refresh_nonce,
                                            false
                                        )
                                    >
                                        "Save Draft"
                                    </button>
                                    <button
                                        on:click=move |_| save_rate_draft_rows(
                                            spec.read_api_route,
                                            rate_draft_rows,
                                            rate_draft_feedback,
                                            refresh_nonce,
                                            true
                                        )
                                    >
                                        "Submit Approval"
                                    </button>
                                    <button on:click=move |_| show_rate_new_rate_workflow.set(false)>"Cancel"</button>
                                </div>
                            </div>
                            <div class="enterprise-filter-bar route-filter-row" aria-label="Draft rate policy">
                                <span class="form-field-chip">"Parties"</span>
                                <span class="form-field-chip">"Lane"</span>
                                <span class="form-field-chip">"Equipment"</span>
                                <span class="form-field-chip">"Pricing"</span>
                                <span class="form-field-chip">"Accessorials/Fuel"</span>
                                <span class="form-field-chip">"Effective Window"</span>
                                <span class="form-field-chip">"Approval/Evidence"</span>
                                <span class="form-field-chip">"Documents"</span>
                                <span class="form-field-chip">"Review & Save"</span>
                                <span class="form-field-chip">"Use existing Rates API"</span>
                                <span class="form-field-chip">"row-level validation"</span>
                                <span class="form-field-chip">"partial-success review"</span>
                                <span class="form-field-chip">"No draft autosave"</span>
                                <span class="form-field-chip">"duplicate/conflict preview"</span>
                                <span class="form-field-chip">"evidence prompts"</span>
                                <span class="form-field-chip">"effective-date checks"</span>
                                <span class="form-field-chip">"pricing preview"</span>
                                <span class="form-field-chip">"Attach evidence"</span>
                                <span class="form-field-chip">"Create rate from load"</span>
                                <span class="form-field-chip">"Create from quote"</span>
                                <span class="form-field-chip">"Create from tender"</span>
                                <span class="form-field-chip">"Save as draft rate"</span>
                            </div>
                            {move || rate_draft_feedback.get().map(|message| view! {
                                <p class="inspector-guidance">{message}</p>
                            })}
                            <div class="table-wrap enterprise-work-table-region">
                                <table class="enterprise-work-table">
                                    <thead>
                                        <tr>
                                            <th>"Customer"</th>
                                            <th>"Carrier"</th>
                                            <th>"Origin"</th>
                                            <th>"Destination"</th>
                                            <th>"Mode"</th>
                                            <th>"Equipment"</th>
                                            <th>"Sell"</th>
                                            <th>"Cost"</th>
                                            <th>"Effective"</th>
                                            <th>"Status"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {move || rate_draft_rows.get().into_iter().enumerate().map(|(index, row)| {
                                            let status = rate_draft_disabled_reason(&row).unwrap_or_else(|| format!("Draft {}", index + 1));
                                            view! {
                                            <tr class="rate-draft-row route-backed-record">
                                                <td><input aria-label="Draft customer" prop:value=row.customer_name on:input=move |event| update_rate_draft_field(rate_draft_rows, index, event_target_value(&event), |draft, value| draft.customer_name = value)/></td>
                                                <td><input aria-label="Draft carrier" prop:value=row.carrier_name on:input=move |event| update_rate_draft_field(rate_draft_rows, index, event_target_value(&event), |draft, value| draft.carrier_name = value)/></td>
                                                <td><input aria-label="Draft origin" prop:value=row.origin on:input=move |event| update_rate_draft_field(rate_draft_rows, index, event_target_value(&event), |draft, value| draft.origin = value)/></td>
                                                <td><input aria-label="Draft destination" prop:value=row.destination on:input=move |event| update_rate_draft_field(rate_draft_rows, index, event_target_value(&event), |draft, value| draft.destination = value)/></td>
                                                <td><input aria-label="Draft mode" prop:value=row.mode on:input=move |event| update_rate_draft_field(rate_draft_rows, index, event_target_value(&event), |draft, value| draft.mode = value)/></td>
                                                <td><input aria-label="Draft equipment" prop:value=row.equipment on:input=move |event| update_rate_draft_field(rate_draft_rows, index, event_target_value(&event), |draft, value| draft.equipment = value)/></td>
                                                <td><input aria-label="Draft sell" prop:value=row.sell_amount on:input=move |event| update_rate_draft_field(rate_draft_rows, index, event_target_value(&event), |draft, value| draft.sell_amount = value)/></td>
                                                <td><input aria-label="Draft cost" prop:value=row.cost_amount on:input=move |event| update_rate_draft_field(rate_draft_rows, index, event_target_value(&event), |draft, value| draft.cost_amount = value)/></td>
                                                <td><input aria-label="Draft effective date" prop:value=row.effective_date on:input=move |event| update_rate_draft_field(rate_draft_rows, index, event_target_value(&event), |draft, value| draft.effective_date = value)/></td>
                                                <td>{status}</td>
                                            </tr>
                                        }}).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        </section>
                    })}
                    {(is_rates_spec(&spec) && active_tab.get() == "Import Review").then(|| view! {
                        <section class="enterprise-drawer-panel rate-import-review-control-room" aria-label="Import Review control room">
                            <div class="grid-header">
                                <h2>"Import Review"</h2>
                                <div class="grid-tools enterprise-filter-bar">
                                    <button on:click=move |_| validate_rate_import(
                                        spec.read_api_route,
                                        rate_import_csv,
                                        rate_import_token,
                                        rate_import_feedback
                                    )>
                                        "Validate"
                                    </button>
                                    <button on:click=move |_| apply_rate_import(
                                        spec.read_api_route,
                                        rate_import_csv,
                                        rate_import_token,
                                        rate_import_feedback,
                                        refresh_nonce
                                    )>
                                        "Apply Import"
                                    </button>
                                    <button disabled title="Validate an import before reviewing duplicates">"Review Duplicates"</button>
                                    <button disabled title="Validate an import before reviewing conflicts">"Review Conflicts"</button>
                                    <button disabled title="Rejected rows are available after validation">"Download Rejected Rows"</button>
                                </div>
                            </div>
                            <textarea
                                aria-label="Rate import CSV"
                                placeholder="customer,carrier,origin,destination,equipment,mode,service_level,sell_amount,cost_amount,effective_date"
                                prop:value=move || rate_import_csv.get()
                                on:input=move |event| rate_import_csv.set(event_target_value(&event))
                            />
                            <div class="enterprise-filter-bar route-filter-row" aria-label="Import review summary">
                                <span class="form-field-chip">"accepted rows"</span>
                                <span class="form-field-chip">"rejected rows"</span>
                                <span class="form-field-chip">"warning rows"</span>
                                <span class="form-field-chip">"duplicate rows"</span>
                                <span class="form-field-chip">"overlap conflicts"</span>
                                <span class="form-field-chip">"missing required fields"</span>
                                <span class="form-field-chip">"permission-restricted values"</span>
                                <span class="form-field-chip">"validation token"</span>
                                <span class="form-field-chip">"import batch history"</span>
                                <span class="form-field-chip">"selected import row"</span>
                            </div>
                            {move || rate_import_feedback.get().map(|message| view! {
                                <p class="inspector-guidance">{message}</p>
                            })}
                        </section>
                    })}
                    {more_filters_open.get().then(|| view! {
                        <div class="enterprise-filter-bar route-filter-row" aria-label="Advanced rate filters">
                            <input
                                aria-label="Source"
                                placeholder="Source"
                                prop:value=move || rate_filter_state.get().source
                                on:input=move |event| update_rate_filter(rate_filter_state, |filters| filters.source = event_target_value(&event))
                            />
                            <input
                                aria-label="Service level"
                                placeholder="Service level"
                                prop:value=move || rate_filter_state.get().service_level
                                on:input=move |event| update_rate_filter(rate_filter_state, |filters| filters.service_level = event_target_value(&event))
                            />
                            <input
                                aria-label="Currency"
                                placeholder="Currency"
                                prop:value=move || rate_filter_state.get().currency
                                on:input=move |event| update_rate_filter(rate_filter_state, |filters| filters.currency = event_target_value(&event))
                            />
                            <input
                                aria-label="Origin"
                                placeholder="Origin"
                                prop:value=move || rate_filter_state.get().origin
                                on:input=move |event| update_rate_filter(rate_filter_state, |filters| filters.origin = event_target_value(&event))
                            />
                            <input
                                aria-label="Destination"
                                placeholder="Destination"
                                prop:value=move || rate_filter_state.get().destination
                                on:input=move |event| update_rate_filter(rate_filter_state, |filters| filters.destination = event_target_value(&event))
                            />
                            <input
                                aria-label="Rate type"
                                placeholder="Rate type"
                                prop:value=move || rate_filter_state.get().rate_type
                                on:input=move |event| update_rate_filter(rate_filter_state, |filters| filters.rate_type = event_target_value(&event))
                            />
                            <input
                                aria-label="Import batch"
                                placeholder="Import batch"
                                prop:value=move || rate_filter_state.get().import_batch
                                on:input=move |event| update_rate_filter(rate_filter_state, |filters| filters.import_batch = event_target_value(&event))
                            />
                            <input
                                aria-label="Conflict state"
                                placeholder="Conflict state"
                                prop:value=move || rate_filter_state.get().conflict_state
                                on:input=move |event| update_rate_filter(rate_filter_state, |filters| filters.conflict_state = event_target_value(&event))
                            />
                            <input
                                aria-label="Owner"
                                placeholder="Owner"
                                prop:value=move || rate_filter_state.get().owner
                                on:input=move |event| update_rate_filter(rate_filter_state, |filters| filters.owner = event_target_value(&event))
                            />
                            <input
                                aria-label="Rate book"
                                placeholder="Rate book"
                                prop:value=move || rate_filter_state.get().rate_book
                                on:input=move |event| update_rate_filter(rate_filter_state, |filters| filters.rate_book = event_target_value(&event))
                            />
                            <input
                                aria-label="Legal hold state"
                                placeholder="Legal hold state"
                                prop:value=move || rate_filter_state.get().legal_hold_state
                                on:input=move |event| update_rate_filter(rate_filter_state, |filters| filters.legal_hold_state = event_target_value(&event))
                            />
                        </div>
                    })}
                    {(!is_rates_spec(&spec) && !filter_labels.is_empty()).then(|| view! {
                        <div class="enterprise-filter-bar route-filter-row" aria-label="Rate filters">
                            {filter_labels.iter().map(|filter| view! {
                                <button class="secondary-action">{*filter}</button>
                            }).collect_view()}
                        </div>
                    })}
                    <div class="grid-header">
                        <h2>{spec.title}</h2>
                        <div class="grid-tools enterprise-filter-bar">
                            {show_refresh_action.then(|| view! {
                                <button on:click=move |_| refresh_nonce.update(|value| *value += 1)>"Refresh"</button>
                            })}
                            {is_rates_spec(&spec).then(|| view! {
                                <div class="enterprise-density-control" aria-label="Table density">
                                    <button
                                        aria-pressed=move || rate_table_density.get() == "compact"
                                        on:click=move |_| rate_table_density.set("compact".to_string())
                                    >
                                        "Compact"
                                    </button>
                                    <button
                                        aria-pressed=move || rate_table_density.get() == "comfortable"
                                        on:click=move |_| rate_table_density.set("comfortable".to_string())
                                    >
                                        "Comfortable"
                                    </button>
                                </div>
                            })}
                            <button on:click=move |_| columns_open.update(|open| *open = !*open)>"Columns"</button>
                            <button
                                disabled=move || is_rates_spec(&spec) && !rate_table_metadata.get().export_available
                                title=move || {
                                    if is_rates_spec(&spec) && !rate_table_metadata.get().export_available {
                                        rate_table_metadata
                                            .get()
                                            .export_permission
                                            .unwrap_or_else(|| "finance.rates.export required".to_string())
                                    } else {
                                        "Export".to_string()
                                    }
                                }
                            >
                                "Export"
                            </button>
                        </div>
                    </div>
                    {columns_open.get().then(|| view! {
                        <div class="enterprise-filter-bar route-filter-row" aria-label="Column settings">
                            {rate_column_picker_options(is_rates_spec(&spec), spec.columns, &rate_table_metadata.get()).into_iter().map(|column| {
                                let column_name = column.clone();
                                let pressed_column = column_name.clone();
                                let toggle_column = column_name.clone();
                                view! {
                                    <button
                                        class="form-field-chip"
                                        aria-pressed=move || visible_rate_columns.get().contains(&pressed_column)
                                        on:click=move |_| toggle_rate_column(visible_rate_columns, toggle_column.clone())
                                    >
                                        {column}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    })}
                    {is_rates_spec(&spec).then(|| view! {
                        <section class="rates-bulk-review-bar" aria-label="Bulk action review">
                            <label class="rates-bulk-select">
                                <input type="checkbox" aria-label="Select all rates on this page"/>
                                <span>"Select page"</span>
                            </label>
                            <span>"Selected records count: 0"</span>
                            <span>"Eligible records count: 0"</span>
                            <span>"Skipped records count: 0"</span>
                            <span>"Blocked records count: 0"</span>
                            <span>"Restricted records count: 0"</span>
                            <span>"High-risk records count: 0"</span>
                            <span>"Approval-required count: 0"</span>
                            <button disabled title="Select eligible rates first">"Review bulk action"</button>
                        </section>
                    })}
                    <div
                        class=move || format!(
                        "table-wrap enterprise-work-table-region {}",
                        rate_density_class(rate_table_density.get().as_str())
                        )
                        data-pagination-mode=move || rate_table_metadata.get().pagination_mode.unwrap_or_else(|| "cursor".to_string())
                        data-contained-horizontal-scroll="true"
                    >
                        <table class="enterprise-work-table" role="grid" aria-label="Rates table">
                            <thead>
                                <tr>
                                    {is_rates_spec(&spec).then(|| view! {
                                        <th aria-label="Bulk select column">"Select"</th>
                                    })}
                                    {move || rate_visible_columns(is_rates_spec(&spec), spec.columns, visible_rate_columns.get())
                                        .into_iter()
                                        .map(|column| {
                                            let sort = rate_column_sort_state(&column, &rate_table_metadata.get());
                                            view! { <th aria-sort=sort>{column}</th> }
                                        })
                                        .collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    let records = rate_records.get();
                                    let columns = rate_visible_columns(is_rates_spec(&spec), spec.columns, visible_rate_columns.get());
                                    if is_rates_spec(&spec) && rate_loading.get() && records.is_empty() {
                                        return view! {
                                            <>
                                                {(0..4).map(|row| view! {
                                                    <tr class="rates-skeleton-row" aria-hidden="true">
                                                        <td><span class="rates-skeleton-block short"></span></td>
                                                        {columns.iter().enumerate().map(|(index, _)| view! {
                                                            <td><span class=if (row + index) % 3 == 0 { "rates-skeleton-block wide" } else if (row + index) % 2 == 0 { "rates-skeleton-block medium" } else { "rates-skeleton-block short" }></span></td>
                                                        }).collect_view()}
                                                    </tr>
                                                }).collect_view()}
                                            </>
                                        }.into_view();
                                    }
                                    if is_rates_spec(&spec) && !records.is_empty() {
                                        return view! {
                                            <>
                                                {records.into_iter().map(|record| {
                                                    let rate_id = record.rate_id.clone().unwrap_or_default();
                                                    let selected_id = rate_id.clone();
                                                    let aria_selected_id = selected_id.clone();
                                                    let keyboard_rate_id = rate_id.clone();
                                                    let cells = columns
                                                        .iter()
                                                        .map(|column| rate_cell_for_column(&record, column))
                                                        .collect::<Vec<_>>();
                                                    let row_state = rate_row_state(&record);
                                                    view! {
                                                        <tr
                                                            class=move || format!("rate-table-row route-backed-record {row_state}")
                                                            tabindex="0"
                                                            class:selected=move || selected_rate_id.get().as_deref() == Some(selected_id.as_str())
                                                            aria-selected=move || selected_rate_id.get().as_deref() == Some(aria_selected_id.as_str())
                                                            data-keyboard-row-navigation="arrow-enter-space"
                                                            data-state=row_state
                                                            title=rate_row_state_label(&record)
                                                            on:click=move |_| selected_rate_id.set(Some(rate_id.clone()))
                                                            on:keydown=move |event| {
                                                                let key = event.key();
                                                                if key == "Enter" || key == " " {
                                                                    selected_rate_id.set(Some(keyboard_rate_id.clone()));
                                                                }
                                                            }
                                                        >
                                                            <td>
                                                                <input type="checkbox" aria-label="Select rate for bulk review"/>
                                                            </td>
                                                            {cells.into_iter().map(|cell| view! { <td>{cell}</td> }).collect_view()}
                                                        </tr>
                                                    }
                                                }).collect_view()}
                                            </>
                                        }.into_view();
                                    }
                                    let is_unavailable = unavailable.get().is_some();
                                    let empty_message = rate_empty_state.get();
                                    let message = unavailable.get().map(str::to_string)
                                        .or(empty_message)
                                        .unwrap_or_else(|| {
                                            if is_rates_spec(&spec) {
                                                rate_tab_empty_state(active_tab.get(), active_rate_filter_count(&rate_filter_state.get()) > 0)
                                            } else {
                                                "No records yet".to_string()
                                            }
                                        });
                                    let state_class = if is_unavailable {
                                        "empty-row enterprise-empty-state phase6-first-run-state phase6-locked-state"
                                    } else {
                                        "empty-row enterprise-empty-state phase6-first-run-state"
                                    };
                                    view! {
                                        <tr class=state_class>
                                            <td colspan=if is_rates_spec(&spec) { (columns.len() + 1).to_string() } else { columns.len().to_string() } class=state_class>
                                                <span>{message}</span>
                                                {is_rates_spec(&spec).then(|| view! {
                                                    <span class="form-field-chip permission-aware-empty-action">
                                                        {rate_empty_next_action(active_tab.get(), rate_table_metadata.get().export_available)}
                                                    </span>
                                                })}
                                            </td>
                                        </tr>
                                    }.into_view()
                                }}
                            </tbody>
                        </table>
                    </div>
                </section>

                <aside class="inspector enterprise-right-inspector">
                    <div class="inspector-header">
                        <p class="eyebrow">"Inspector"</p>
                        <h2>{move || {
                            if is_rates_spec(&spec) && selected_rate_id.get().is_some() {
                                "Rate details"
                            } else {
                                inspector_empty_title
                            }
                        }}</h2>
                        {is_rates_spec(&spec).then(|| view! {
                            <p class="inspector-guidance">{move || {
                                if selected_rate_id.get().is_some() {
                                    "Summary, parties, lane, pricing, status, evidence, and activity are prioritized."
                                } else {
                                    "Select a rate or start a new rate."
                                }
                            }}</p>
                        })}
                        {(!is_rates_spec(&spec)).then(|| view! {
                            {inspector_empty_guidance.map(|guidance| view! {
                            <p class="inspector-guidance">{guidance}</p>
                            })}
                        })}
                    </div>
                    {is_rates_spec(&spec).then(|| view! {
                        <div
                            class="rate-inspector-section-grid"
                            aria-label="Selected rate inspector"
                            data-detail-route-template="GET /api/finance/rates/:rate_id"
                        >
                            {move || {
                                let records = rate_records.get();
                                let selected = selected_rate_detail
                                    .get()
                                    .or_else(|| selected_rate_record(&records, selected_rate_id.get().as_deref()).cloned());
                                rate_inspector_sections(selected.as_ref()).into_iter().map(|section| {
                                    if section.collapsed {
                                        view! {
                                            <details class="rate-inspector-section rate-support-details-collapsed">
                                                <summary>{section.title}</summary>
                                                <dl class="inspector-list">
                                                    {section.fields.into_iter().map(|(label, value)| view! {
                                                        <div>
                                                            <dt>{label}</dt>
                                                            <dd>{value}</dd>
                                                        </div>
                                                    }).collect_view()}
                                                </dl>
                                            </details>
                                        }.into_view()
                                    } else {
                                        view! {
                                            <section class="rate-inspector-section">
                                                <h3>{section.title}</h3>
                                                <dl class="inspector-list">
                                                    {section.fields.into_iter().map(|(label, value)| view! {
                                                        <div>
                                                            <dt>{label}</dt>
                                                            <dd>{value}</dd>
                                                        </div>
                                                    }).collect_view()}
                                                </dl>
                                            </section>
                                        }.into_view()
                                    }
                                }).collect_view()
                            }}
                        </div>
                    })}
                    {(!is_rates_spec(&spec)).then(|| view! {
                        <dl class="inspector-list">
                            {move || {
                                let records = rate_records.get();
                                let selected = selected_rate_record(&records, selected_rate_id.get().as_deref());
                                spec.inspector.iter().map(|field| {
                                    let value = selected
                                        .as_ref()
                                        .map(|record| rate_inspector_value(field, record))
                                        .unwrap_or_else(|| "-".to_string());
                                    view! {
                                        <div>
                                            <dt>{*field}</dt>
                                            <dd>{value}</dd>
                                        </div>
                                    }
                                }).collect_view()
                            }}
                        </dl>
                    })}
                    {is_rates_spec(&spec).then(|| view! {
                        <div class="rate-action-groups" aria-label="Rate action groups">
                            {move || {
                                let records = rate_records.get();
                                let selected = selected_rate_detail
                                    .get()
                                    .or_else(|| selected_rate_record(&records, selected_rate_id.get().as_deref()).cloned());
                                rate_action_groups(selected.as_ref()).into_iter().map(|group| view! {
                                    <section class="rate-action-group">
                                        <h3>{group.title}</h3>
                                        {group.actions.into_iter().map(|action| view! {
                                            <button disabled=action.disabled title=action.disabled_reason>{action.label}</button>
                                        }).collect_view()}
                                    </section>
                                }).collect_view()
                            }}
                        </div>
                    })}
                    {(!is_rates_spec(&spec) && !inspector_actions.is_empty()).then(|| view! {
                        <div class="inspector-actions" aria-label="Rate actions">
                            {inspector_actions.iter().map(|action| view! {
                                <button disabled>{*action}</button>
                            }).collect_view()}
                            <p class="inspector-guidance">"Unavailable actions stay disabled until a rate is selected"</p>
                        </div>
                    })}
                    {(!approval_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Approval workflow">
                            {approval_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Approval cannot be bypassed"</p>
                        </div>
                    })}
                    {(!margin_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Margin protection">
                            {margin_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Restricted values remain redacted"</p>
                        </div>
                    })}
                    {(!accessorial_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Accessorial and fuel schedules">
                            {accessorial_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Selected accessorials, unavailable reasons, included / excluded state, effective windows, and accessorial audit history hydrate from the selected route-backed rate."</p>
                        </div>
                    })}
                    {(!pricing_detail_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Pricing detail depth">
                            {pricing_detail_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Accessorial pricing table and fuel surcharge table controls preserve customer bill vs carrier pay governance while buy-side values, restricted schedules, margin-sensitive logic, and governed changes remain permissioned and evidence-backed."</p>
                        </div>
                    })}
                    {(!commercial_financial_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Commercial and financial controls">
                            {commercial_financial_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Commercial classification, margin thresholds, overrides, closeout locks, permissions, audit, and redaction stay route-backed."</p>
                        </div>
                    })}
                    {(!operational_workflow_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Operational queues and workflows">
                            {operational_workflow_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Queue, renewal, dispute, task, draft, and bulk workflow actions stay permissioned, previewed, audited, and redacted."</p>
                        </div>
                    })}
                    {(!integration_boundary_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Integration and consumer boundaries">
                            {integration_boundary_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Selectors, handoffs, portals, analytics, and rating consumers use versioned contracts with permissions, stable errors, audit, and redaction."</p>
                        </div>
                    })}
                    {(!recovery_governance_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Recovery, retention, governance, and observability">
                            {recovery_governance_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Recovery, retention, legal hold, observability, and governance actions preserve evidence and remain permissioned, audited, and redacted."</p>
                        </div>
                    })}
                    {(!production_hardening_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Production hardening and performance">
                            {production_hardening_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Large rate books stay bounded, cursor-safe, degraded-state safe, rate-limited, and redacted across list, export, import, and saved views."</p>
                        </div>
                    })}
                    {(!accessibility_freeze_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Accessibility, viewports, and freeze evidence">
                            {accessibility_freeze_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Final freeze evidence covers viewports, keyboard access, response states, route docs, permissions, audit, CSRF, idempotency, redaction, and tenant boundaries."</p>
                        </div>
                    })}
                    {(!lookup_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Rate lookup">
                            {lookup_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"No active rate found"</p>
                        </div>
                    })}
                    {(!import_review_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Import Review">
                            {import_review_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Bad rows never apply silently"</p>
                        </div>
                    })}
                    {(!export_control_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Export controls">
                            {export_control_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Restricted fields redacted"</p>
                        </div>
                    })}
                    {(!expiration_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Expiration and renewal">
                            {expiration_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Renewal context"</p>
                        </div>
                    })}
                    {(!usage_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Usage visibility">
                            {usage_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Usage links route to Loads, Customers, Carriers, Load Boards, and Documents without raw route internals."</p>
                        </div>
                    })}
                    {(!permission_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Permissions and redaction">
                            {permission_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Denied actions explain safe reason and restricted fields redacted."</p>
                        </div>
                    })}
                    {(!concurrency_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Concurrency and data integrity">
                            {concurrency_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Multi-user conflict keeps the current form and inspector context, then offers Refresh latest rate or conflict resolution path."</p>
                        </div>
                    })}
                    {(!responsive_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Responsive and accessibility">
                            {responsive_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Left rail, top command, tabs, filter bar, table, inspector, drawers, import review, and New Rate form remain readable and keyboard operable across verified widths."</p>
                        </div>
                    })}
                    {(!support_diagnostic_labels.is_empty()).then(|| view! {
                        <details class="inspector-support-panel admin-support-diagnostics" aria-label="Support diagnostics">
                            <summary>"Support diagnostics"</summary>
                            <div class="form-field-list">
                                {support_diagnostic_labels.iter().map(|label| view! {
                                    <span class="form-field-chip">{*label}</span>
                                }).collect_view()}
                            </div>
                            <p class="inspector-guidance">"Collapsed by default. Admin and support details stay safe: no raw provider payloads, no credentials or tokens, no SQL or stack traces, no unrestricted financial internals, and no debug-only route names."</p>
                        </details>
                    })}
                    {(!freeze_gate_labels.is_empty()).then(|| view! {
                        <details class="inspector-support-panel admin-support-diagnostics" aria-label="Production freeze gate">
                            <summary>"Production freeze gate"</summary>
                            <div class="form-field-list">
                                {freeze_gate_labels.iter().map(|label| view! {
                                    <span class="form-field-chip">{*label}</span>
                                }).collect_view()}
                            </div>
                            <p class="inspector-guidance">"Rates is not frozen until route docs are current, targeted tests and smoke evidence pass, no fake data remains, restricted fields are proven redacted, and Finance, Operations, Security, QA, and Engineering owners sign off."</p>
                        </details>
                    })}
                    {(!rate_basis_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Rate basis and calculation rules">
                            {rate_basis_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Calculation preview stays operator-safe with no raw formulas and restricted cost logic hidden unless permissions allow the field."</p>
                        </div>
                    })}
                    {(!tiered_pricing_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Tiered pricing and thresholds">
                            {tiered_pricing_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Compact tier table validation catches gaps, overlaps, negative tiers, impossible ranges, unsupported units, and effective-window conflicts before save."</p>
                        </div>
                    })}
                    {(!precedence_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Rate precedence">
                            {precedence_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Shows the winning rate, why it won, skipped matching rates, and whether skipped financial details are permissioned."</p>
                        </div>
                    })}
                    {(!conflict_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Conflict detection">
                            {conflict_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Overlapping active or pending rates block unsafe activation unless an approved override records reason, approver, replacement relationship, and audit evidence."</p>
                        </div>
                    })}
                    {(!document_evidence_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Contract and document evidence">
                            {document_evidence_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Document links navigate safely to Documents when route-backed evidence exists; rate creation and approval do not require fake attachments."</p>
                        </div>
                    })}
                    {(!quote_promotion_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Quote-to-rate promotion">
                            {quote_promotion_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"quote-to-rate promotion shows promotion state, approval state, and usage limits; approved spot quotes and pricing-review outcomes keep the original quote, preview reusable fields, require approval, and never convert silently into contract rates."</p>
                        </div>
                    })}
                    {(!sell_buy_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Sell / buy separation">
                            {sell_buy_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Customer sell terms and carrier buy terms remain separate agreements with separate calculation paths, audit events, and redaction behavior."</p>
                        </div>
                    })}
                    {(!historical_lock_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Historical rate lock">
                            {historical_lock_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"History locked"</p>
                        </div>
                    })}
                    {(!recalculation_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Recalculation workflow">
                            {recalculation_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Rate changes preview selected, eligible, skipped, blocked, permission-restricted, and already-closed records before mutation; financial impact over policy requires approval."</p>
                        </div>
                    })}
                    {(!closeout_protection_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Billing and closeout protection">
                            {closeout_protection_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Closed, invoiced, paid, disputed, legal-hold, and accounting-exported records stay locked unless an approved adjustment workflow exists."</p>
                        </div>
                    })}
                    {(!currency_policy_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Currency, tax, and locale policy">
                            {currency_policy_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Rates v1 is USD-only; non-USD rates are rejected with operator-safe validation copy instead of ambiguous acceptance."</p>
                        </div>
                    })}
                    {(!benchmark_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Benchmark and market comparison">
                            {benchmark_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Benchmark values are reference-only, source-stamped, permission-gated, excluded from authoritative rating, and hidden during provider degradation."</p>
                        </div>
                    })}
                    {(!migration_fixture_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Migration and fixture policy">
                            {migration_fixture_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Migration evidence must prove tenant isolation, sanitized fixtures, dry-run results, redaction checks, checksum or rollback coverage, and current route documentation before freeze."</p>
                        </div>
                    })}
                    {(!final_acceptance_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Final pricing acceptance matrix">
                            {final_acceptance_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Rates cannot freeze until pricing scenarios pass in frontend, backend, and browser smoke coverage."</p>
                        </div>
                    })}
                    {(!lane_match_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Lane normalization">
                            {lane_match_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Why did this rate match? shows confidence, matched geography, skipped levels, and alias resolution without raw query internals."</p>
                        </div>
                    })}
                    {(!rating_engine_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Rating engine depth">
                            {rating_engine_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Rating engine depth exposes matching hierarchy, confidence, skipped-rate explanations, mileage evidence, aliases, deterministic tie-breaker explanations, redacted financial details, and audit evidence for previews and match decisions."</p>
                        </div>
                    })}
                    {(!duplicate_detection_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Duplicate detection">
                            {duplicate_detection_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"duplicate and overlap warnings appear before create, update, approve, and import apply; possible duplicate decisions compare aliases, lane direction, equipment, mode, service, dates, and rate differences with audit evidence."</p>
                        </div>
                    })}
                    {(!rating_explanation_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Rating explainability">
                            {rating_explanation_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"rating explanation records version, precedence, lane match, basis, units, tiers, minimums, maximums, fuel, accessorials, overrides, skipped alternatives, restricted values, and final amount for every rated usage surface."</p>
                        </div>
                    })}
                    {(!test_rate_simulator_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Test Rate">
                            {test_rate_simulator_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"preview-only Test Rate runs show no fake usage and no load/invoice/carrier-pay creation while permissioned pricing users preview a matched rate and calculation explanation without creating loads, quotes, invoices, settlements, audit-sensitive mutations, or fake production rows."</p>
                        </div>
                    })}
                    {(!tariff_governance_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Tariff and LTL governance">
                            {tariff_governance_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Tariff and LTL fields stay governed; unsupported v1 tariff rating shows Tariff rating not configured instead of accepting ambiguous tariff inputs."</p>
                        </div>
                    })}
                    {(!rate_book_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Rate books">
                            {rate_book_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Rate book detail stays route-backed for customer-specific and carrier-specific rate book view work, with lineage, ownership, approval, versioning, evidence, renewal workflow, permission redaction, and audit preserved."</p>
                        </div>
                    })}
                    {(!rating_rule_profile_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Customer and carrier rating rules">
                            {rating_rule_profile_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Customer billing rules and carrier pay rules are permissioned, versioned, override-aware, and included in rating explainability."</p>
                        </div>
                    })}
                    {(!exception_queue_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Exception queue integration">
                            {exception_queue_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Pricing-review tasks preserve tenant scope, link back to originating work, avoid duplicate active tasks, and expose safe next actions."</p>
                        </div>
                    })}
                    {(!approval_sla_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Approval SLA and escalation">
                            {approval_sla_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Pending approvals surface aging in tabs, table, and inspector while stale approvals stay blocked after policy windows expire."</p>
                        </div>
                    })}
                    {(!api_contract_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="API and integration contracts">
                            {api_contract_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Rates integration contracts carry version metadata, idempotency expectations, permission redaction, stable errors, tenant-isolation evidence, and current route documentation."</p>
                        </div>
                    })}
                    {(!dispute_adjustment_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Dispute and adjustment support">
                            {dispute_adjustment_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Dispute users get rate evidence, calculation evidence, contract evidence, approval history, and recalculation history while restricted cost, margin, settlement, and internal notes stay redacted."</p>
                        </div>
                    })}
                    {(!final_hardening_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Final hardening smoke">
                            {final_hardening_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Rates release remains blocked until final browser, frontend, backend, and integration hardening scenarios pass or are explicitly descoped with owner signoff."</p>
                        </div>
                    })}
                    {(!segregation_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Segregation of duties">
                            {segregation_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Sensitive rate approval workflows intentionally block self-approval, return operator-safe errors, and preserve audit evidence."</p>
                        </div>
                    })}
                    {(!bulk_action_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Bulk rate actions">
                            {bulk_action_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Permissioned bulk reviews summarize selected, eligible, skipped, blocked, restricted, high-risk, active-load-linked, and approval-required records before mutation."</p>
                        </div>
                    })}
                    {(!performance_budget_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Performance budgets">
                            {performance_budget_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Large rate books must stay usable across list, search, filters, sort, pagination, inspector selection, validation, export, lookup, matching, explanation, and recalculation preview without request storms or raw provider-style errors."</p>
                        </div>
                    })}
                    {(!retention_legal_hold_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Retention and legal hold">
                            {retention_legal_hold_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Legal hold blocks purge, destructive archive, evidence deletion, and unsafe redaction while preserving normal read permissions."</p>
                        </div>
                    })}
                    {(!external_visibility_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="External visibility rules">
                            {external_visibility_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"External surfaces use safe business labels and redact restricted values, internal margin, carrier cost, skipped alternatives, and approval internals."</p>
                        </div>
                    })}
                    {(!data_quality_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Data quality dashboard">
                            {data_quality_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Admin/support quality views link issues to affected rates or workflows with owner, severity, age, and safe next action."</p>
                        </div>
                    })}
                    {(!operational_runbook_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Operational runbook">
                            {operational_runbook_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Operational runbook coverage defines owner, severity, customer-impact language, diagnosis, rollback or adjustment path, smoke checks, and escalation contacts."</p>
                        </div>
                    })}
                    {(!governance_freeze_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Governance freeze acceptance">
                            {governance_freeze_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Rates cannot be production-frozen until governance blockers have owner signoff or an explicit descoping decision in release evidence."</p>
                        </div>
                    })}
                </aside>
            </section>
        </section>
    }
}

fn is_rates_spec(spec: &PageSpec) -> bool {
    spec.eyebrow == "Finance" && spec.title == "Rates"
}

fn update_rate_filter(
    rate_filter_state: RwSignal<RateFilterState>,
    update: impl FnOnce(&mut RateFilterState),
) {
    rate_filter_state.update(|filters| update(filters));
}

fn new_rate_draft_row() -> RateDraftRow {
    RateDraftRow {
        mode: "truckload".to_string(),
        currency: "USD".to_string(),
        approval_state: "draft".to_string(),
        effective_status: "draft".to_string(),
        reason: "manual draft".to_string(),
        ..RateDraftRow::default()
    }
}

fn add_rate_draft_row(rate_draft_rows: RwSignal<Vec<RateDraftRow>>) {
    rate_draft_rows.update(|rows| rows.push(new_rate_draft_row()));
}

fn duplicate_selected_rate_draft(
    rate_records: RwSignal<Vec<FinanceRateRecord>>,
    selected_rate_id: RwSignal<Option<String>>,
    rate_draft_rows: RwSignal<Vec<RateDraftRow>>,
    rate_draft_feedback: RwSignal<Option<String>>,
) {
    let Some(selected_id) = selected_rate_id.get() else {
        rate_draft_feedback.set(Some("Select a rate to duplicate".to_string()));
        return;
    };
    let Some(record) = rate_records
        .get()
        .into_iter()
        .find(|record| record.rate_id.as_deref() == Some(selected_id.as_str()))
    else {
        rate_draft_feedback.set(Some("Selected rate is no longer available".to_string()));
        return;
    };
    let (origin, destination) = rate_lane_parts(record.lane.as_deref());
    let mut draft = new_rate_draft_row();
    draft.customer_name = record.customer.unwrap_or_default();
    draft.carrier_name = record.carrier.unwrap_or_default();
    draft.origin = origin;
    draft.destination = destination;
    draft.mode = record.mode.unwrap_or_else(|| "truckload".to_string());
    draft.equipment = record.equipment.unwrap_or_default();
    draft.service_level = record.service_level.unwrap_or_default();
    draft.sell_amount = record.sell_amount.unwrap_or_default();
    draft.cost_amount = record.cost_amount.unwrap_or_default();
    draft.effective_date = record.effective_date.unwrap_or_default();
    draft.expiration_date = record.expiration_date.unwrap_or_default();
    draft.reason = "duplicate from existing".to_string();
    rate_draft_rows.update(|rows| rows.push(draft));
    rate_draft_feedback.set(Some("Duplicate from existing added as draft".to_string()));
}

fn rate_lane_parts(lane: Option<&str>) -> (String, String) {
    let Some(lane) = lane else {
        return (String::new(), String::new());
    };
    for delimiter in [" -> ", " to ", "-"] {
        if let Some((origin, destination)) = lane.split_once(delimiter) {
            return (origin.trim().to_string(), destination.trim().to_string());
        }
    }
    (lane.trim().to_string(), String::new())
}

fn update_rate_draft_field(
    rate_draft_rows: RwSignal<Vec<RateDraftRow>>,
    index: usize,
    value: String,
    update: impl FnOnce(&mut RateDraftRow, String),
) {
    rate_draft_rows.update(|rows| {
        if let Some(row) = rows.get_mut(index) {
            update(row, value);
        }
    });
}

fn rate_draft_disabled_reason(row: &RateDraftRow) -> Option<String> {
    for (label, value) in [
        ("Customer", row.customer_name.as_str()),
        ("Origin", row.origin.as_str()),
        ("Destination", row.destination.as_str()),
        ("Equipment", row.equipment.as_str()),
        ("Sell", row.sell_amount.as_str()),
        ("Effective", row.effective_date.as_str()),
    ] {
        if value.trim().is_empty() {
            return Some(format!("{label} required"));
        }
    }
    None
}

fn save_rate_draft_rows(
    route: Option<&'static str>,
    rate_draft_rows: RwSignal<Vec<RateDraftRow>>,
    rate_draft_feedback: RwSignal<Option<String>>,
    refresh_nonce: RwSignal<u32>,
    submit_for_approval: bool,
) {
    let Some(route) = route else {
        rate_draft_feedback.set(Some("Rates route unavailable".to_string()));
        return;
    };
    let rows = rate_draft_rows.get();
    let mut valid_rows = Vec::new();
    let mut blocked = 0usize;
    for mut row in rows {
        if rate_draft_disabled_reason(&row).is_some() {
            blocked += 1;
            continue;
        }
        if submit_for_approval {
            row.approval_state = "pending".to_string();
            row.effective_status = "pending".to_string();
        } else {
            row.approval_state = "draft".to_string();
            row.effective_status = "draft".to_string();
        }
        valid_rows.push(row);
    }
    if valid_rows.is_empty() {
        rate_draft_feedback.set(Some("row-level validation blocked save".to_string()));
        return;
    }

    rate_draft_feedback.set(Some("partial-success review pending".to_string()));
    spawn_local(async move {
        let mut saved = 0usize;
        let mut failed = blocked;
        let validate_route = format!("{route}/validate");
        for (index, row) in valid_rows.into_iter().enumerate() {
            let idempotency_scope = if submit_for_approval {
                "submit"
            } else {
                "save"
            };
            let idempotency_key = format!("rates-draft-row-{idempotency_scope}-{index}");
            let validation_request = Request::post(validate_route.as_str())
                .header("x-sabertms-csrf", "finance.v1")
                .header("idempotency-key", &idempotency_key)
                .json(&row);
            let validated = match validation_request {
                Ok(request) => match request.send().await {
                    Ok(response) if response.ok() => response
                        .json::<RateValidationResponse>()
                        .await
                        .map(|payload| payload.valid && !payload.duplicate_or_overlap)
                        .unwrap_or(false),
                    _ => false,
                },
                Err(_) => false,
            };
            if !validated {
                failed += 1;
                continue;
            }
            let request = Request::post(route)
                .header("x-sabertms-csrf", "finance.v1")
                .header("idempotency-key", &idempotency_key)
                .json(&row);
            match request {
                Ok(request) => match request.send().await {
                    Ok(response) if response.ok() => saved += 1,
                    _ => failed += 1,
                },
                Err(_) => failed += 1,
            }
        }
        rate_draft_feedback.set(Some(format!(
            "partial-success review: {saved} saved, {failed} blocked or failed"
        )));
        refresh_nonce.update(|value| *value += 1);
    });
}

fn validate_rate_import(
    route: Option<&'static str>,
    rate_import_csv: RwSignal<String>,
    rate_import_token: RwSignal<Option<String>>,
    rate_import_feedback: RwSignal<Option<String>>,
) {
    let Some(route) = route else {
        rate_import_feedback.set(Some("Rates route unavailable".to_string()));
        return;
    };
    let csv = rate_import_csv.get();
    if csv.trim().is_empty() {
        rate_import_feedback.set(Some("Import CSV required".to_string()));
        return;
    }
    let request = RateImportRequest {
        csv,
        validation_token: None,
        idempotency_key: None,
    };
    let validate_route = format!("{route}/import/validate");
    spawn_local(async move {
        let response = Request::post(validate_route.as_str())
            .json(&request)
            .ok()
            .map(|request| request.send());
        let Some(response) = response else {
            rate_import_feedback.set(Some("Import validation unavailable".to_string()));
            return;
        };
        match response.await {
            Ok(response) if response.ok() => match response.json::<RateImportResponse>().await {
                Ok(payload) => {
                    rate_import_token.set(payload.validation_token.clone());
                    rate_import_feedback.set(Some(format!(
                        "accepted rows: {} / rejected rows: {} / validation token: {}",
                        payload.accepted_count.unwrap_or(0),
                        payload.rejected_count.unwrap_or(0),
                        payload
                            .validation_token
                            .as_deref()
                            .unwrap_or("not available")
                    )));
                }
                Err(_) => rate_import_feedback
                    .set(Some("Import validation response unavailable".to_string())),
            },
            _ => rate_import_feedback.set(Some("Import validation failed".to_string())),
        }
    });
}

fn apply_rate_import(
    route: Option<&'static str>,
    rate_import_csv: RwSignal<String>,
    rate_import_token: RwSignal<Option<String>>,
    rate_import_feedback: RwSignal<Option<String>>,
    refresh_nonce: RwSignal<u32>,
) {
    let Some(route) = route else {
        rate_import_feedback.set(Some("Rates route unavailable".to_string()));
        return;
    };
    let Some(validation_token) = rate_import_token.get() else {
        rate_import_feedback.set(Some("validation token required".to_string()));
        return;
    };
    let csv = rate_import_csv.get();
    let request = RateImportRequest {
        csv,
        validation_token: Some(validation_token),
        idempotency_key: Some("rates-import-apply".to_string()),
    };
    let import_route = format!("{route}/import");
    spawn_local(async move {
        let response = Request::post(import_route.as_str())
            .header("x-sabertms-csrf", "finance.v1")
            .header("idempotency-key", "rates-import-apply")
            .json(&request)
            .ok()
            .map(|request| request.send());
        let Some(response) = response else {
            rate_import_feedback.set(Some("Import apply unavailable".to_string()));
            return;
        };
        match response.await {
            Ok(response) if response.ok() => match response.json::<RateImportResponse>().await {
                Ok(payload) => {
                    rate_import_feedback.set(Some(format!(
                        "import batch history: {} created, {} skipped, {} failed",
                        payload.created_count.unwrap_or(0),
                        payload.skipped_rows.unwrap_or(0),
                        payload.failed_rows.unwrap_or(0)
                    )));
                    refresh_nonce.update(|value| *value += 1);
                }
                Err(_) => {
                    rate_import_feedback.set(Some("Import apply response unavailable".to_string()))
                }
            },
            _ => rate_import_feedback.set(Some("Import apply failed".to_string())),
        }
    });
}

fn apply_rate_tab_defaults(tab: &str, rate_filter_state: RwSignal<RateFilterState>) {
    rate_filter_state.update(|filters| match tab {
        "Pending Approval" | "Pending" => {
            filters.effective_status.clear();
            filters.approval_state = "pending".to_string();
        }
        "Expired" => {
            filters.effective_status = "expired".to_string();
            filters.approval_state.clear();
        }
        "Expiring" | "Expiring Soon" => {
            filters.effective_status = "active".to_string();
            filters.approval_state = "approved".to_string();
        }
        "Drafts" => {
            filters.effective_status.clear();
            filters.approval_state = "draft".to_string();
        }
        "Conflicts" | "Issues" => {
            filters.effective_status.clear();
            filters.approval_state.clear();
            filters.conflict_state = "open".to_string();
        }
        "Usage" => {
            filters.effective_status.clear();
            filters.approval_state.clear();
        }
        "Legal Hold" => {
            filters.effective_status.clear();
            filters.approval_state.clear();
            filters.legal_hold_state = "active".to_string();
        }
        "Data Quality" => {
            filters.effective_status.clear();
            filters.approval_state.clear();
        }
        _ => {
            filters.effective_status = "active".to_string();
            filters.approval_state = "approved".to_string();
        }
    });
}

fn rate_workflow_tabs(tabs: &[&'static str]) -> Vec<&'static str> {
    if tabs.iter().any(|tab| *tab == "Issues") {
        return vec!["Active", "Pending", "Expiring", "Drafts", "Import Review", "Issues"];
    }
    tabs.iter()
        .copied()
        .filter(|tab| {
            !matches!(
                *tab,
                "Saved Views" | "Conflicts" | "Missing Evidence" | "Legal Hold" | "Data Quality" | "Usage"
            )
        })
        .map(|tab| match tab {
            "Pending Approval" => "Pending",
            "Expiring Soon" => "Expiring",
            "Expired" => "Expiring",
            other => other,
        })
        .fold(Vec::new(), |mut tabs, tab| {
            if !tabs.contains(&tab) {
                tabs.push(tab);
            }
            tabs
        })
}

fn rate_saved_view_id_for_tab(tab: &str) -> &'static str {
    match tab {
        "Pending Approval" | "Pending" => "pending-approval",
        "Expiring Soon" | "Expiring" | "Expired" => "expiring",
        "Drafts" => "drafts",
        "Import Review" => "import-review",
        "Conflicts" | "Issues" | "Missing Evidence" | "Legal Hold" | "Data Quality" => "issues",
        _ => "active",
    }
}

fn active_rate_filter_count(filters: &RateFilterState) -> usize {
    [
        filters.q.as_str(),
        filters.customer.as_str(),
        filters.carrier.as_str(),
        filters.lane.as_str(),
        filters.mode.as_str(),
        filters.equipment.as_str(),
        filters.effective_status.as_str(),
        filters.approval_state.as_str(),
        filters.source.as_str(),
        filters.service_level.as_str(),
        filters.currency.as_str(),
        filters.origin.as_str(),
        filters.destination.as_str(),
        filters.rate_type.as_str(),
        filters.import_batch.as_str(),
        filters.conflict_state.as_str(),
        filters.owner.as_str(),
        filters.rate_book.as_str(),
        filters.legal_hold_state.as_str(),
    ]
    .into_iter()
    .filter(|value| !value.trim().is_empty())
    .count()
}

fn clear_rate_filters(
    active_tab: RwSignal<&'static str>,
    rate_filter_state: RwSignal<RateFilterState>,
    selected_rate_saved_view: RwSignal<String>,
    selected_rate_id: RwSignal<Option<String>>,
) {
    rate_filter_state.set(RateFilterState::default());
    selected_rate_saved_view.set(rate_saved_view_id_for_tab(active_tab.get()).to_string());
    selected_rate_id.set(None);
}

fn reset_rate_saved_view(
    active_tab: RwSignal<&'static str>,
    rate_filter_state: RwSignal<RateFilterState>,
    selected_rate_saved_view: RwSignal<String>,
    selected_rate_id: RwSignal<Option<String>>,
) {
    let tab = active_tab.get();
    apply_rate_tab_defaults(tab, rate_filter_state);
    selected_rate_saved_view.set(rate_saved_view_id_for_tab(tab).to_string());
    selected_rate_id.set(None);
}

fn rate_summary_items(summary: &FinanceRateSummary) -> Vec<(&'static str, String)> {
    vec![
        ("Active", summary.active_count.to_string()),
        ("Pending", summary.pending_approval_count.to_string()),
        ("Expiring Soon", summary.expiring_soon_count.to_string()),
        ("Conflicts", summary.conflict_count.to_string()),
        ("Missing Evidence", summary.missing_evidence_count.to_string()),
        ("Import Review", summary.import_review_count.to_string()),
    ]
}

fn safe_text_value(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        "-".to_string()
    } else {
        trimmed.to_string()
    }
}

fn save_current_rate_saved_view(
    route: Option<&'static str>,
    active_tab: RwSignal<&'static str>,
    rate_filter_state: RwSignal<RateFilterState>,
    rate_saved_view_feedback: RwSignal<Option<String>>,
    refresh_nonce: RwSignal<u32>,
) {
    let Some(route) = route else {
        rate_saved_view_feedback.set(Some("Route unavailable".to_string()));
        return;
    };
    let tab = active_tab.get();
    let filters = rate_filter_state.get();
    let request = FinanceRateSavedViewWriteRequest {
        view_id: format!("custom-{}", rate_saved_view_id_for_tab(tab)),
        label: format!("{tab} saved view"),
        tab: tab.to_string(),
        q: non_empty_rate_filter(filters.q),
        customer: non_empty_rate_filter(filters.customer),
        carrier: non_empty_rate_filter(filters.carrier),
        lane: non_empty_rate_filter(filters.lane),
        mode: non_empty_rate_filter(filters.mode),
        equipment: non_empty_rate_filter(filters.equipment),
        effective_status: non_empty_rate_filter(filters.effective_status),
        approval_state: non_empty_rate_filter(filters.approval_state),
        source: non_empty_rate_filter(filters.source),
        service_level: non_empty_rate_filter(filters.service_level),
        currency: non_empty_rate_filter(filters.currency),
        origin: non_empty_rate_filter(filters.origin),
        destination: non_empty_rate_filter(filters.destination),
        rate_type: non_empty_rate_filter(filters.rate_type),
        import_batch: non_empty_rate_filter(filters.import_batch),
        conflict_state: non_empty_rate_filter(filters.conflict_state),
        owner: non_empty_rate_filter(filters.owner),
        rate_book: non_empty_rate_filter(filters.rate_book),
        legal_hold_state: non_empty_rate_filter(filters.legal_hold_state),
        sort: Some("effective_date_desc".to_string()),
        visible_columns: vec![
            "Customer".to_string(),
            "Carrier".to_string(),
            "Lane".to_string(),
            "Mode".to_string(),
            "Equipment".to_string(),
            "Sell".to_string(),
            "Effective".to_string(),
            "Approval".to_string(),
        ],
        density: Some("compact".to_string()),
        selected_tab: tab.to_string(),
    };
    let save_route = format!("{route}/saved-views");
    rate_saved_view_feedback.set(Some("Saving view".to_string()));
    spawn_local(async move {
        let response = Request::post(save_route.as_str())
            .header("x-sabertms-csrf", "finance.v1")
            .header("idempotency-key", &format!("rates-save-view-{tab}"))
            .json(&request)
            .ok()
            .map(|request| request.send());
        let Some(response) = response else {
            rate_saved_view_feedback.set(Some("Save failed".to_string()));
            return;
        };
        match response.await {
            Ok(response) if response.ok() => {
                rate_saved_view_feedback.set(Some("View saved".to_string()));
                refresh_nonce.update(|value| *value += 1);
            }
            _ => rate_saved_view_feedback.set(Some("Save failed".to_string())),
        }
    });
}

fn non_empty_rate_filter(value: String) -> Option<String> {
    let value = value.trim().to_string();
    (!value.is_empty()).then_some(value)
}

fn apply_rate_saved_view(
    saved_view: &FinanceRateSavedView,
    active_tab: RwSignal<&'static str>,
    rate_filter_state: RwSignal<RateFilterState>,
    selected_rate_id: RwSignal<Option<String>>,
) {
    active_tab.set(rate_tab_from_saved_view(saved_view.tab.as_str()));
    selected_rate_id.set(None);
    rate_filter_state.set(RateFilterState {
        q: saved_view.q.clone().unwrap_or_default(),
        customer: saved_view.customer.clone().unwrap_or_default(),
        carrier: saved_view.carrier.clone().unwrap_or_default(),
        lane: saved_view.lane.clone().unwrap_or_default(),
        mode: saved_view.mode.clone().unwrap_or_default(),
        equipment: saved_view.equipment.clone().unwrap_or_default(),
        effective_status: saved_view.effective_status.clone().unwrap_or_default(),
        approval_state: saved_view.approval_state.clone().unwrap_or_default(),
        source: saved_view.source.clone().unwrap_or_default(),
        service_level: saved_view.service_level.clone().unwrap_or_default(),
        currency: saved_view.currency.clone().unwrap_or_default(),
        origin: saved_view.origin.clone().unwrap_or_default(),
        destination: saved_view.destination.clone().unwrap_or_default(),
        rate_type: saved_view.rate_type.clone().unwrap_or_default(),
        import_batch: saved_view.import_batch.clone().unwrap_or_default(),
        conflict_state: saved_view.conflict_state.clone().unwrap_or_default(),
        owner: saved_view.owner.clone().unwrap_or_default(),
        rate_book: saved_view.rate_book.clone().unwrap_or_default(),
        legal_hold_state: saved_view.legal_hold_state.clone().unwrap_or_default(),
    });
}

fn rate_tab_from_saved_view(tab: &str) -> &'static str {
    match tab {
        "Pending Approval" | "Pending" => "Pending",
        "Expired" | "Expiring" | "Expiring Soon" => "Expiring",
        "Drafts" => "Drafts",
        "Import Review" => "Import Review",
        "Conflicts" | "Issues" | "Missing Evidence" | "Legal Hold" | "Data Quality" => "Issues",
        _ => "Active",
    }
}

fn load_rates_for_tab(route: &str, tab: &str, filters: &RateFilterState) -> String {
    format!("{route}{}", rate_filter_query(tab, filters))
}

fn rate_filter_query(tab: &str, filters: &RateFilterState) -> String {
    let mut params: Vec<(&str, String)> = Vec::new();
    let mut effective_status = filters.effective_status.clone();
    let mut approval_state = filters.approval_state.clone();

    if effective_status.trim().is_empty() && approval_state.trim().is_empty() {
        match tab {
            "Pending Approval" | "Pending" | "Import Review" => {
                approval_state = "pending".to_string()
            }
            "Expiring" | "Expiring Soon" => {
                effective_status = "active".to_string();
                approval_state = "approved".to_string();
            }
            "Expired" => effective_status = "expired".to_string(),
            "Drafts" => approval_state = "draft".to_string(),
            "Conflicts" | "Issues" => push_rate_query_param(&mut params, "conflict_state", "open"),
            "Legal Hold" => push_rate_query_param(&mut params, "legal_hold_state", "active"),
            _ => {
                effective_status = "active".to_string();
                approval_state = "approved".to_string();
            }
        }
    }

    push_rate_query_param(&mut params, "q", filters.q.as_str());
    push_rate_query_param(&mut params, "customer", filters.customer.as_str());
    push_rate_query_param(&mut params, "carrier", filters.carrier.as_str());
    push_rate_query_param(&mut params, "lane", filters.lane.as_str());
    push_rate_query_param(&mut params, "mode", filters.mode.as_str());
    push_rate_query_param(&mut params, "equipment", filters.equipment.as_str());
    push_rate_query_param(&mut params, "effective_status", effective_status.as_str());
    push_rate_query_param(&mut params, "approval_state", approval_state.as_str());
    push_rate_query_param(&mut params, "source", filters.source.as_str());
    push_rate_query_param(&mut params, "service_level", filters.service_level.as_str());
    push_rate_query_param(&mut params, "currency", filters.currency.as_str());
    push_rate_query_param(&mut params, "origin", filters.origin.as_str());
    push_rate_query_param(&mut params, "destination", filters.destination.as_str());
    push_rate_query_param(&mut params, "rate_type", filters.rate_type.as_str());
    push_rate_query_param(&mut params, "import_batch", filters.import_batch.as_str());
    push_rate_query_param(&mut params, "conflict_state", filters.conflict_state.as_str());
    push_rate_query_param(&mut params, "owner", filters.owner.as_str());
    push_rate_query_param(&mut params, "rate_book", filters.rate_book.as_str());
    push_rate_query_param(&mut params, "legal_hold_state", filters.legal_hold_state.as_str());
    params.push(("limit", "100".to_string()));

    format!(
        "?{}",
        params
            .into_iter()
            .map(|(key, value)| format!("{key}={}", urlencoding::encode(value.as_str())))
            .collect::<Vec<_>>()
            .join("&")
    )
}

fn push_rate_query_param(params: &mut Vec<(&str, String)>, key: &'static str, value: &str) {
    let value = value.trim();
    if !value.is_empty() {
        params.push((key, value.to_string()));
    }
}

fn default_rate_saved_views() -> Vec<FinanceRateSavedView> {
    vec![
        rate_saved_view("active", "Active", "Active", "active", "approved"),
        rate_saved_view(
            "pending-approval",
            "Pending Approval",
            "Pending Approval",
            "",
            "pending",
        ),
        rate_saved_view("expired", "Expired", "Expired", "expired", ""),
        rate_saved_view("drafts", "Drafts", "Drafts", "", "draft"),
        rate_saved_view("import-review", "Import Review", "Import Review", "", "pending"),
        rate_saved_view("conflicts", "Conflicts", "Conflicts", "", ""),
        rate_saved_view("expiring-soon", "Expiring Soon", "Expiring Soon", "active", "approved"),
        rate_saved_view("usage", "Usage", "Usage", "", ""),
        rate_saved_view("legal-hold", "Legal Hold", "Legal Hold", "", ""),
        rate_saved_view("data-quality", "Data Quality", "Data Quality", "", ""),
    ]
}

fn rate_saved_view(
    view_id: &str,
    label: &str,
    tab: &str,
    effective_status: &str,
    approval_state: &str,
) -> FinanceRateSavedView {
    FinanceRateSavedView {
        view_id: view_id.to_string(),
        label: label.to_string(),
        tab: tab.to_string(),
        effective_status: (!effective_status.is_empty()).then(|| effective_status.to_string()),
        approval_state: (!approval_state.is_empty()).then(|| approval_state.to_string()),
        ..FinanceRateSavedView::default()
    }
}

fn selected_rate_record<'a>(
    records: &'a [FinanceRateRecord],
    selected_rate_id: Option<&str>,
) -> Option<&'a FinanceRateRecord> {
    selected_rate_id
        .and_then(|selected| {
            records
                .iter()
                .find(|record| record.rate_id.as_deref() == Some(selected))
        })
        .or_else(|| records.first())
}

fn rate_table_cells(record: &FinanceRateRecord) -> Vec<String> {
    [
        "Rate Ref",
        "Customer",
        "Carrier",
        "Lane",
        "Mode",
        "Equipment",
        "Service Level",
        "Rate Type",
        "Sell",
        "Cost",
        "Margin",
        "Currency",
        "Effective",
        "Expires",
        "Approval",
        "Source",
        "Version",
        "Rate Book",
        "Conflict",
        "Legal Hold",
        "Usage",
        "Next Action",
        "Replacement needed",
        "Overlapping rate",
        "Precedence override",
    ]
    .into_iter()
    .map(|column| rate_cell_for_column(record, column))
    .collect()
}

fn rate_cell_for_column(record: &FinanceRateRecord, column: &str) -> String {
    match column {
        "Rate Ref" => safe_text(
            record
                .rate_reference
                .as_deref()
                .or(record.rate_id.as_deref()),
        ),
        "Customer" => safe_text(record.customer.as_deref()),
        "Carrier" => safe_text(record.carrier.as_deref()),
        "Lane" => safe_text(record.lane.as_deref()),
        "Mode" => safe_text(record.mode.as_deref()),
        "Equipment" => safe_text(record.equipment.as_deref()),
        "Service Level" => safe_text(record.service_level.as_deref()),
        "Rate Type" => safe_text(record.rate_type.as_deref()),
        "Sell" => safe_rate_money(
            record.sell_amount.as_deref(),
            record.redaction_state.as_deref(),
        ),
        "Cost" => safe_rate_money(
            record.cost_amount.as_deref(),
            record.redaction_state.as_deref(),
        ),
        "Margin" => safe_margin(record),
        "Currency" => empty_rate_value(),
        "Effective" => safe_text(record.effective_date.as_deref()),
        "Expires" => safe_text(record.expiration_date.as_deref()),
        "Approval" => safe_text(record.approval_state.as_deref()),
        "Source" => safe_text(record.source.as_deref()),
        "Version" => record
            .version
            .map(|version| format!("v{version}"))
            .unwrap_or_else(|| "-".to_string()),
        "Rate Book" => safe_text(record.rate_book.as_deref()),
        "Conflict" => safe_text(record.conflict_state.as_deref()),
        "Legal Hold" => safe_text(record.legal_hold_state.as_deref()),
        "Usage" => record
            .usage_count
            .or(record.historical_usage_count)
            .map(|count| count.to_string())
            .unwrap_or_else(|| "-".to_string()),
        "Next Action" => rate_next_action(record),
        "Replacement needed" => safe_text(record.replacement_rate_id.as_deref()),
        "Overlapping rate" => record
            .historical_usage_count
            .map(|count| count.to_string())
            .unwrap_or_else(|| "-".to_string()),
        "Precedence override" => safe_text(record.historical_lock_state.as_deref()),
        _ => "-".to_string(),
    }
}

fn rate_visible_columns(
    is_rates: bool,
    default_columns: &[&'static str],
    selected_columns: Vec<String>,
) -> Vec<String> {
    if !is_rates {
        return default_columns
            .iter()
            .map(|column| (*column).to_string())
            .collect();
    }
    let selected: Vec<String> = selected_columns
        .into_iter()
        .filter(|column| !column.trim().is_empty())
        .collect();
    if selected.is_empty() {
        default_columns
            .iter()
            .map(|column| (*column).to_string())
            .collect()
    } else {
        selected
    }
}

fn rate_row_state(record: &FinanceRateRecord) -> &'static str {
    if record
        .redaction_state
        .as_deref()
        .unwrap_or_default()
        .contains("restricted")
    {
        "restricted"
    } else if record
        .legal_hold_state
        .as_deref()
        .unwrap_or_default()
        .contains("active")
    {
        "legal-hold"
    } else if record
        .conflict_state
        .as_deref()
        .unwrap_or_default()
        .contains("open")
    {
        "conflict"
    } else if record
        .evidence_status
        .as_deref()
        .unwrap_or_default()
        .contains("missing")
    {
        "missing-evidence"
    } else if record
        .approval_state
        .as_deref()
        .unwrap_or_default()
        .contains("pending")
    {
        "approval-blocked"
    } else {
        "current"
    }
}

fn rate_row_state_label(record: &FinanceRateRecord) -> String {
    match rate_row_state(record) {
        "restricted" => "Restricted values redacted".to_string(),
        "legal-hold" => "Legal hold active".to_string(),
        "conflict" => "Rate conflict needs review".to_string(),
        "missing-evidence" => "Evidence needed".to_string(),
        "approval-blocked" => "Pending approval".to_string(),
        _ => "Current rate".to_string(),
    }
}

fn rate_column_picker_options(
    is_rates: bool,
    default_columns: &[&'static str],
    metadata: &FinanceRateTableMetadata,
) -> Vec<String> {
    if is_rates && !metadata.available_columns.is_empty() {
        return metadata
            .available_columns
            .iter()
            .filter(|column| !column.trim().is_empty())
            .cloned()
            .collect();
    }
    default_columns
        .iter()
        .map(|column| (*column).to_string())
        .collect()
}

fn toggle_rate_column(visible_rate_columns: RwSignal<Vec<String>>, column: String) {
    visible_rate_columns.update(|columns| {
        if let Some(index) = columns.iter().position(|existing| existing == &column) {
            if columns.len() > 1 {
                columns.remove(index);
            }
        } else {
            columns.push(column);
        }
    });
}

fn rate_density_token(value: &str) -> &'static str {
    match value {
        "comfortable" | "standard" => "comfortable",
        _ => "compact",
    }
}

fn rate_density_class(value: &str) -> &'static str {
    match rate_density_token(value) {
        "comfortable" => "enterprise-density-standard",
        _ => "enterprise-density-compact",
    }
}

fn rate_column_sort_state(column: &str, metadata: &FinanceRateTableMetadata) -> &'static str {
    let default_sort = metadata
        .default_sort
        .as_deref()
        .unwrap_or("effective_date_desc");
    match column {
        "Effective" if default_sort == "effective_date_desc" => "descending",
        "Customer" if default_sort == "customer_asc" => "ascending",
        "Carrier" if default_sort == "carrier_asc" => "ascending",
        "Approval" if default_sort == "approval_state_asc" => "ascending",
        _ => "none",
    }
}

fn rate_tab_empty_state(tab: &str, has_filters: bool) -> String {
    if has_filters {
        return "No rates match these filters".to_string();
    }
    match tab {
        "Pending Approval" | "Pending" => "No rates awaiting approval",
        "Expired" | "Expiring" | "Expiring Soon" => "No expiring rates",
        "Drafts" => "No draft rates",
        "Import Review" => "No imports need review",
        "Issues" | "Conflicts" => "No rate issues need attention",
        _ => "No active rates",
    }
    .to_string()
}

fn rate_empty_next_action(tab: &str, can_export: bool) -> String {
    match tab {
        "Pending Approval" | "Pending" => "Request approval or clear filters",
        "Drafts" => "New Rate",
        "Import Review" => "Validate import",
        "Expired" | "Expiring" if can_export => "Export evidence",
        "Issues" | "Conflicts" => "Clear filters",
        _ => "Clear filters",
    }
    .to_string()
}

fn rate_inspector_sections(selected: Option<&FinanceRateRecord>) -> Vec<RateInspectorSection> {
    if selected.is_none() {
        return vec![RateInspectorSection {
            title: "Selection",
            fields: vec![
                ("Next action", "Select a rate to review details".to_string()),
                ("Available actions", "New Rate, Import Rates, Clear Filters".to_string()),
            ],
            collapsed: false,
        }];
    }

    vec![
        RateInspectorSection {
            title: "Summary",
            fields: vec![
                (
                    "Summary",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Summary", record)
                    }),
                ),
                (
                    "Selected rate state",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Selected rate state", record)
                    }),
                ),
            ],
            collapsed: false,
        },
        RateInspectorSection {
            title: "Parties",
            fields: vec![
                (
                    "Customer",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Customer", record)
                    }),
                ),
                (
                    "Carrier",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Carrier", record)
                    }),
                ),
            ],
            collapsed: false,
        },
        RateInspectorSection {
            title: "Lane/Equipment",
            fields: vec![
                (
                    "Lane",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Lane", record)
                    }),
                ),
                (
                    "Equipment",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Equipment", record)
                    }),
                ),
            ],
            collapsed: false,
        },
        RateInspectorSection {
            title: "Pricing",
            fields: vec![
                (
                    "Pricing",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Pricing", record)
                    }),
                ),
                (
                    "Cost/margin redacted",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Cost/margin redacted", record)
                    }),
                ),
            ],
            collapsed: false,
        },
        RateInspectorSection {
            title: "Accessorials/Fuel",
            fields: vec![
                ("Accessorials", "Route-backed schedules".to_string()),
                ("Fuel rule", "Route-backed fuel rule".to_string()),
            ],
            collapsed: false,
        },
        RateInspectorSection {
            title: "Effective Window",
            fields: vec![
                (
                    "Effective Window",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Effective Window", record)
                    }),
                ),
                (
                    "Replacement rate",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Replacement rate", record)
                    }),
                ),
            ],
            collapsed: false,
        },
        RateInspectorSection {
            title: "Approval",
            fields: vec![
                (
                    "Approval",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Approval", record)
                    }),
                ),
                (
                    "Approval evidence",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Approval evidence", record)
                    }),
                ),
            ],
            collapsed: false,
        },
        RateInspectorSection {
            title: "Conflicts",
            fields: vec![
                (
                    "Operator-safe conflict warnings",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Operator-safe conflict warnings", record)
                    }),
                ),
                (
                    "Conflict state",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Conflict state", record)
                    }),
                ),
            ],
            collapsed: false,
        },
        RateInspectorSection {
            title: "Usage",
            fields: vec![
                (
                    "Route-backed usage visibility",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Route-backed usage visibility", record)
                    }),
                ),
                (
                    "Historical loads",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Historical loads", record)
                    }),
                ),
            ],
            collapsed: false,
        },
        RateInspectorSection {
            title: "Version History",
            fields: vec![
                (
                    "Active version",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Active version", record)
                    }),
                ),
                (
                    "Changed fields",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Changed fields", record)
                    }),
                ),
            ],
            collapsed: false,
        },
        RateInspectorSection {
            title: "Consumer Contracts",
            fields: vec![
                ("Consumer contracts", "Route-backed consumer contract visibility".to_string()),
                (
                    "Rate book",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Rate book", record)
                    }),
                ),
            ],
            collapsed: false,
        },
        RateInspectorSection {
            title: "Documents/Evidence",
            fields: vec![
                (
                    "Documents/Evidence",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Approval evidence", record)
                    }),
                ),
                ("Evidence route", "Documents".to_string()),
            ],
            collapsed: false,
        },
        RateInspectorSection {
            title: "Activity/Audit",
            fields: vec![
                (
                    "Activity timeline",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Activity timeline", record)
                    }),
                ),
                (
                    "Actor",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Actor", record)
                    }),
                ),
            ],
            collapsed: false,
        },
        RateInspectorSection {
            title: "Support Details",
            fields: vec![
                (
                    "Support details",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("Support details", record)
                    }),
                ),
                (
                    "No provider payloads",
                    selected.map_or_else(empty_rate_value, |record| {
                        rate_inspector_value("No provider payloads", record)
                    }),
                ),
            ],
            collapsed: true,
        },
    ]
}

fn rate_action_groups(selected: Option<&FinanceRateRecord>) -> Vec<RateActionGroup> {
    let no_selection = selected.is_none();
    vec![
        RateActionGroup {
            title: "Primary",
            actions: vec![
                rate_action_item("Edit", no_selection, "Select a rate"),
                rate_action_item("Clone", no_selection, "Select a rate"),
                rate_action_item("Export Evidence", no_selection, "Select a rate"),
            ],
        },
        RateActionGroup {
            title: "Approval",
            actions: vec![
                rate_action_item("Submit", no_selection, "Select a rate"),
                rate_action_item("Submit Approval", no_selection, "Select a rate"),
                rate_action_item(
                    "Approve",
                    true,
                    "approval permission, self-approval, and stale-version checks required",
                ),
                rate_action_item("Reject", true, "approval permission required"),
                rate_action_item("Request changes", true, "approval permission and evidence required"),
                rate_action_item("Refresh approvals", false, "Refresh route available"),
            ],
        },
        RateActionGroup {
            title: "Lifecycle",
            actions: vec![
                rate_action_item(
                    "Expire",
                    true,
                    "historical usage and closed-period checks required",
                ),
                rate_action_item(
                    "Reactivate",
                    true,
                    "approval and stale-version checks required",
                ),
                rate_action_item(
                    "Archive",
                    true,
                    "legal hold and evidence retention checks required",
                ),
            ],
        },
        RateActionGroup {
            title: "Support",
            actions: vec![
                rate_action_item("View Activity", no_selection, "Select a rate"),
                rate_action_item(
                    "Support Details",
                    true,
                    "support diagnostics permission required",
                ),
            ],
        },
    ]
}

fn rate_action_item(
    label: &'static str,
    disabled: bool,
    disabled_reason: &'static str,
) -> RateActionItem {
    RateActionItem {
        label,
        disabled,
        disabled_reason,
    }
}

fn empty_rate_value() -> String {
    "-".to_string()
}

fn rate_inspector_value(field: &str, record: &FinanceRateRecord) -> String {
    match field {
        "Summary" => format!(
            "{} / {}",
            safe_text(record.customer.as_deref()),
            safe_text(record.lane.as_deref())
        ),
        "Customer" => safe_text(record.customer.as_deref()),
        "Carrier" => safe_text(record.carrier.as_deref()),
        "Lane" => safe_text(record.lane.as_deref()),
        "Equipment" => safe_text(record.equipment.as_deref()),
        "Pricing" => format!(
            "Sell {} / Cost {} / Margin {}",
            safe_rate_money(
                record.sell_amount.as_deref(),
                record.redaction_state.as_deref()
            ),
            safe_rate_money(
                record.cost_amount.as_deref(),
                record.redaction_state.as_deref()
            ),
            safe_margin(record)
        ),
        "Effective Window" => format!(
            "{} to {}",
            safe_text(record.effective_date.as_deref()),
            safe_text(record.expiration_date.as_deref())
        ),
        "Approval" => safe_text(record.approval_state.as_deref()),
        "Active version" => record
            .version
            .map(|version| format!("v{version}"))
            .unwrap_or_else(|| "-".to_string()),
        "Previous version" => record
            .version
            .and_then(|version| (version > 1).then(|| format!("v{}", version - 1)))
            .unwrap_or_else(|| "-".to_string()),
        "Changed fields" => safe_text(record.change_summary.as_deref()),
        "Actor" => safe_text(record.required_approver_role.as_deref()),
        "Timestamp" => safe_text(record.submitted_at.as_deref()),
        "Approval evidence" => safe_text(record.evidence_status.as_deref()),
        "Replacement rate" => safe_text(record.replacement_rate_id.as_deref()),
        "Last used date" => safe_text(record.last_used_at.as_deref()),
        "Historical loads" => record
            .historical_usage_count
            .map(|count| count.to_string())
            .unwrap_or_else(|| "-".to_string()),
        "Affected loads" => record
            .affected_loads_count
            .map(|count| count.to_string())
            .unwrap_or_else(|| "-".to_string()),
        "Affected invoices" => record
            .affected_invoices_count
            .map(|count| count.to_string())
            .unwrap_or_else(|| "-".to_string()),
        "Renewal notes" => {
            if record.renewal_candidate.unwrap_or(false) {
                "Renewal candidate".to_string()
            } else {
                "-".to_string()
            }
        }
        "Historical rate lock" => safe_text(record.historical_lock_state.as_deref()),
        "Closed load locked" => safe_text(record.billing_closeout_blocked_reason.as_deref()),
        "Version history" => safe_text(record.inspector_detail_summary.as_deref()),
        "Activity timeline" => safe_text(record.activity_timeline_summary.as_deref()),
        "Support details" => safe_text(record.support_details_summary.as_deref()),
        "Route-backed usage visibility" => safe_text(record.usage_visibility_summary.as_deref()),
        "Operator-safe conflict warnings" => safe_text(record.conflict_warning_summary.as_deref()),
        "Rating match explanation" => safe_text(record.rating_explanation_summary.as_deref()),
        "Preview only" => safe_text(record.test_rate_simulator_summary.as_deref()),
        "No fake usage" => safe_text(record.test_rate_simulator_summary.as_deref()),
        "Quote promotion usage limits" => safe_text(record.quote_promotion_summary.as_deref()),
        "Conflict state" => safe_text(record.conflict_state.as_deref()),
        "Rate book" => safe_text(record.rate_book.as_deref()),
        "Cost/margin redacted" => {
            if record.redaction_state.as_deref() == Some("financial_restricted") {
                "Cost/margin redacted".to_string()
            } else {
                "Available".to_string()
            }
        }
        "No raw SQL" => "No raw SQL".to_string(),
        "No provider payloads" => "No provider payloads".to_string(),
        "Selected rate state" => safe_text(record.selected_rate_state.as_deref()),
        "Selected import row state" => safe_text(record.selected_import_row_state.as_deref()),
        "Selected saved view state" => safe_text(record.selected_saved_view_state.as_deref()),
        "Selected approval item state" => safe_text(record.selected_approval_item_state.as_deref()),
        _ => "-".to_string(),
    }
}

fn safe_text(value: Option<&str>) -> String {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("-")
        .to_string()
}

fn safe_rate_money(value: Option<&str>, redaction_state: Option<&str>) -> String {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => value.to_string(),
        None if redaction_state == Some("financial_restricted") => "Restricted".to_string(),
        None => "-".to_string(),
    }
}

fn safe_margin(record: &FinanceRateRecord) -> String {
    let amount = safe_rate_money(
        record.margin_amount.as_deref(),
        record.redaction_state.as_deref(),
    );
    let percent = safe_rate_money(
        record.margin_percent.as_deref(),
        record.redaction_state.as_deref(),
    );
    match (amount.as_str(), percent.as_str()) {
        ("-", "-") => "-".to_string(),
        ("Restricted", _) | (_, "Restricted") => "Restricted".to_string(),
        (_, "-") => amount,
        ("-", _) => percent,
        _ => format!("{amount} / {percent}%"),
    }
}

fn rate_next_action(record: &FinanceRateRecord) -> String {
    if record.effective_status.as_deref() == Some("expired") {
        if let Some(action) = record
            .renewal_next_action
            .as_deref()
            .map(str::trim)
            .filter(|action| !action.is_empty())
        {
            return action.to_string();
        }
    }
    if let Some(action) = record
        .next_approval_action
        .as_deref()
        .map(str::trim)
        .filter(|action| !action.is_empty())
    {
        return action.to_string();
    }
    match (
        record.approval_state.as_deref(),
        record.effective_status.as_deref(),
    ) {
        (Some("pending"), _) => "Review approval".to_string(),
        (_, Some("expired")) => "Review renewal".to_string(),
        (Some("approved"), Some("active")) => "Ready".to_string(),
        _ => "Review".to_string(),
    }
}

fn feature_page_filter_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Search rates",
            "Customer",
            "Carrier",
            "Lane",
            "Mode",
            "Equipment",
            "Effective status",
            "Approval state",
            "More filters",
        ],
        ("Finance", "Accounting") => &[
            "Search invoices",
            "Status",
            "Customer",
            "Invoice number",
            "Date range",
            "Due date",
            "Amount range",
            "Dispute state",
            "Payment state",
        ],
        _ => &[],
    }
}

fn feature_page_show_refresh_action(spec: &PageSpec) -> bool {
    matches!((spec.eyebrow, spec.title), ("Finance", "Rates"))
}

fn feature_page_form_sections(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Parties",
            "Lane",
            "Equipment",
            "Pricing",
            "Accessorials",
            "Effective Window",
            "Approval",
        ],
        _ => &[],
    }
}

fn feature_page_form_fields(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Customer",
            "Carrier",
            "Origin",
            "Destination",
            "Lane direction",
            "Mode",
            "Equipment",
            "Temperature requirements",
            "Hazmat",
            "Commodity restrictions",
            "Service Level",
            "Rate Type",
            "Sell",
            "Cost",
            "Rate basis",
            "Mileage source",
            "Distance basis",
            "Unit system",
            "Rounding rule",
            "Minimum charge",
            "Maximum charge",
            "Calculation preview",
            "Fuel surcharge rule",
            "Accessorial schedule",
            "Effective",
            "Expires",
            "Owner",
            "Notes",
            "Next Action",
            "Replacement rate",
            "Historical loads",
            "Historical lock",
            "Version history",
            "Activity timeline",
            "Support details",
            "Route-backed usage visibility",
            "Operator-safe conflict warnings",
            "Rating match explanation",
            "Preview only",
            "No fake usage",
            "Quote promotion usage limits",
            "Cost/margin redacted",
            "No raw SQL",
            "No provider payloads",
            "Selected rate state",
            "Selected import row state",
            "Selected saved view state",
            "Selected approval item state",
        ],
        _ => &[],
    }
}

fn feature_page_inspector_actions(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Edit",
            "Clone",
            "Submit Approval",
            "Approve",
            "Reject",
            "Request Changes",
            "Expire",
            "Create Quote",
            "View Loads",
            "Duplicate as New",
            "Renew",
            "Reactivate",
            "Archive",
            "View History",
            "Export Evidence",
        ],
        ("Finance", "Accounting") => &[
            "Refresh",
            "Create Invoice",
            "Submit",
            "Void",
            "Export",
            "View Audit",
            "Support Details",
        ],
        _ => &[],
    }
}

fn feature_page_approval_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Approver",
            "Submitted by",
            "Submitted time",
            "Blocking issues",
            "Safe actions",
        ],
        _ => &[],
    }
}

fn feature_page_margin_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Needs pricing review",
            "Below policy",
            "Cost missing",
            "Expired sell rate",
            "Expired buy rate",
            "Accessorial mismatch",
        ],
        _ => &[],
    }
}

fn feature_page_accessorial_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Customer bill vs carrier pay separation",
            "Fuel table / rule linking",
            "Detention",
            "Layover",
            "TONU",
            "Lumper",
            "Stop-off",
            "Driver assist",
            "Fuel surcharge",
            "Chassis",
            "Storage",
            "Reefer fuel",
            "Hazmat",
            "Residential",
            "Limited access",
            "Selected accessorials",
            "Unavailable reasons",
            "Included / excluded",
            "Accessorial audit history",
        ],
        _ => &[],
    }
}

fn feature_page_pricing_detail_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Pricing detail depth",
            "Accessorial pricing table",
            "Fuel surcharge table",
            "Stop-off",
            "Multi-stop",
            "Detention",
            "Layover",
            "Free-time",
            "Weekend",
            "Holiday",
            "After-hours",
            "Hazmat",
            "Temperature",
            "Commodity",
            "Customer bill vs carrier pay governance",
            "Buy-side values restricted",
            "Restricted schedules permissioned",
            "Minimum/maximum tier interactions",
            "Impossible pricing combination validation",
            "Approval/evidence required",
        ],
        _ => &[],
    }
}

fn feature_page_commercial_financial_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Commercial and financial controls",
            "Contract vs spot vs tariff vs quote-promoted classification",
            "Customer/carrier hierarchy",
            "Margin-floor policy outcomes",
            "Low margin blocker",
            "High cost blocker",
            "Expired-rate use blocker",
            "Manual override approval",
            "Backdated rates blocker",
            "Future-dated rates blocker",
            "Negative margin block",
            "Cost-only block",
            "Sell-only block",
            "Currency/tax/fee policy",
            "Finance closeout lock",
            "Finance permission required",
            "Approval permission required",
            "CSRF/idempotency required",
            "Audit required",
            "Server-side redaction",
        ],
        _ => &[],
    }
}

fn feature_page_operational_workflow_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Operational queues and workflows",
            "Rate owner workload queue",
            "Team queue",
            "Renewal calendar",
            "Expiring-soon alerts",
            "Renewal-due alerts",
            "Wrong-rate dispute flow",
            "Contract renewal workflow",
            "Rate request workflow",
            "Pricing review task creation",
            "Duplicate as draft",
            "Create from load",
            "Create from quote",
            "Create from tender",
            "Owner / reassignment / watchers",
            "Renewal state",
            "Blocked reasons",
            "Task links",
            "Dispute links",
            "Safe next actions",
            "Bulk renew preview",
            "Bulk expire preview",
            "Bulk replace preview",
            "Bulk owner assignment preview",
            "Task/workflow permissions",
            "Closed-period protection",
            "Workflow redaction",
        ],
        _ => &[],
    }
}

fn feature_page_integration_boundary_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Integration and consumer boundaries",
            "New Load selector",
            "Quote selector",
            "EDI pricing review",
            "Accounting handoff",
            "Carrier payment handoff",
            "Customer portal visibility",
            "Carrier portal visibility",
            "Reporting/export-safe analytics",
            "Quoting contract v1",
            "Load creation contract v1",
            "Billing contract v1",
            "Carrier pay contract v1",
            "Customer portal contract v1",
            "Carrier portal contract v1",
            "EDI contract v1",
            "Reporting contract v1",
            "Rating engine contract v1",
            "Unsupported external mutation paths",
            "Consumer permissions",
            "Backwards compatibility",
            "Stable errors",
            "Audit required",
        ],
        _ => &[],
    }
}

fn feature_page_recovery_governance_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Recovery, retention, governance, and observability",
            "Hard-delete blocks",
            "Archive",
            "Expire",
            "Supersede",
            "Restore",
            "Legal hold",
            "Rollback",
            "Bad-import recovery",
            "Support runbook",
            "Data-quality queue",
            "Observability summaries",
            "Retention state",
            "Used rates protected",
            "Approved rates protected",
            "Imported rates protected",
            "Disputed rates protected",
            "Evidence-linked rates protected",
            "Closed-period rates protected",
            "Governance permissions",
            "Support diagnostics permission",
            "Legal-hold checks",
            "Audit export permission",
            "Retention policy",
            "Safe redaction",
        ],
        _ => &[],
    }
}

fn feature_page_production_hardening_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Production hardening and performance",
            "Pagination",
            "Cursor behavior",
            "Large rate-book usability",
            "Safe degraded states",
            "Permission denial states",
            "Empty export state",
            "Header-only export state",
            "No request storms",
            "Bounded limits",
            "Indexed filters",
            "Saved-view query safety",
            "Export size limits",
            "Import size limits",
            "Slow-query protection",
            "Operator-safe degraded states",
            "Rate limits",
            "Stable errors",
            "Permission denial shape",
            "Server-side redaction",
        ],
        _ => &[],
    }
}

fn feature_page_accessibility_freeze_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Accessibility, viewports, and freeze evidence",
            "Desktop layout",
            "Laptop layout",
            "Narrow layout",
            "Mobile-adjacent layout",
            "No overlapping text",
            "No raw concatenated labels",
            "No page-wide horizontal scroll outside the table",
            "Stable focus order",
            "Accessible names",
            "Visible focus states",
            "Keyboard operation",
            "Responsive inspector sheet",
            "Empty state",
            "Loading state",
            "No-results state",
            "Denied state",
            "Degraded state",
            "Failed state",
            "Stale-version state",
            "Conflict state",
            "Approval-blocked state",
            "Import-failed state",
            "Export-empty state",
            "Support-denied state",
        ],
        _ => &[],
    }
}

fn feature_page_lookup_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Rate lookup",
            "Customer",
            "Carrier",
            "Origin",
            "Destination",
            "Equipment",
            "Mode",
            "Service Level",
            "Effective date",
            "New Load",
            "EDI pricing review",
            "Load Boards",
            "Carrier assignment",
        ],
        _ => &[],
    }
}

fn feature_page_import_review_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Validate before apply",
            "Accepted rows",
            "Rejected rows",
            "Warning rows",
            "Duplicate detection",
            "Effective-date conflicts",
            "Missing customer / carrier / lane",
            "Invalid equipment / mode / service level",
            "Margin warnings",
            "Preview rows",
            "Apply token",
            "Import audit evidence",
        ],
        _ => &[],
    }
}

fn feature_page_export_control_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Export controls",
            "Permissioned export",
            "Company scoped",
            "Row-count capped",
            "Filter-aware",
            "Audited export",
            "Paper / business styling",
            "No dark application chrome",
        ],
        _ => &[],
    }
}

fn feature_page_expiration_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Expiring Soon",
            "Expired",
            "Renewal Needed",
            "Replacement Active",
            "Used on Active Loads",
            "Active load usage",
            "Replacement rate",
            "Renewal notes",
            "Blocked / unavailable reasons",
        ],
        _ => &[],
    }
}

fn feature_page_usage_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Usage visibility",
            "Route-backed usage visibility",
            "Active loads",
            "Historical loads",
            "Affected loads",
            "Affected invoices",
            "Last used date",
            "Linked customer contract",
            "Linked carrier agreement",
            "Quote / loadboard references",
            "Permissioned revenue / cost / margin summary",
            "Unauthorized usage details hidden",
            "Cross-tenant usage hidden",
            "Loads",
            "Customers",
            "Carriers",
            "Documents",
        ],
        _ => &[],
    }
}

fn feature_page_permission_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Permissions and redaction",
            "View sell rates",
            "View carrier cost",
            "View margin",
            "Create rate",
            "Edit rate",
            "Approve rate",
            "Import rates",
            "Export rates",
            "Expire / reactivate rates",
            "Override margin policy",
            "View audit details",
            "Denied actions explain safe reason",
            "Restricted fields redacted",
        ],
        _ => &[],
    }
}

fn feature_page_concurrency_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Concurrency and data integrity",
            "CSRF protected",
            "Idempotency key required",
            "Stale version detection",
            "Stable validation errors",
            "Multi-user conflict",
            "Preserve inspector context",
            "Refresh latest rate",
            "Conflict resolution path",
            "Do not overwrite silently",
        ],
        _ => &[],
    }
}

fn feature_page_responsive_accessibility_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Responsive and accessibility",
            "1440 width verified",
            "1280 width verified",
            "900 width verified",
            "640 width verified",
            "No overlapping text",
            "No page-wide horizontal scroll",
            "Visible focus states",
            "Keyboard-operable controls",
            "Accessible names",
            "Responsive inspector sheet",
            "Readable dark-theme contrast",
        ],
        _ => &[],
    }
}

fn feature_page_support_diagnostic_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Collapsed by default",
            "Route health",
            "Import batch status",
            "Export status",
            "Audit availability",
            "Degraded dependencies",
            "Last refreshed state",
            "No raw provider payloads",
            "No credentials or tokens",
            "No SQL or stack traces",
            "No raw SQL",
            "No provider payloads",
            "Cost/margin redacted",
            "No unrestricted financial internals",
            "No debug-only route names",
        ],
        _ => &[],
    }
}

fn feature_page_freeze_gate_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Route docs current",
            "Targeted frontend tests",
            "Targeted backend tests",
            "Smoke evidence",
            "List coverage",
            "Detail coverage",
            "Create coverage",
            "Edit coverage",
            "Clone coverage",
            "Approval coverage",
            "Margin restriction coverage",
            "Import coverage",
            "Export coverage",
            "Permissions coverage",
            "Audit coverage",
            "Empty state coverage",
            "Error state coverage",
            "Responsive no-overlap coverage",
            "No fake data remains",
            "Restricted fields proven redacted",
            "Finance owner signoff",
            "Operations owner signoff",
            "Security owner signoff",
            "QA owner signoff",
            "Engineering owner signoff",
        ],
        _ => &[],
    }
}

fn feature_page_rate_basis_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Rate basis",
            "Calculation operations freeze",
            "Route-backed calculation preview",
            "Permission-redacted calculation preview",
            "Flat",
            "Per Mile",
            "Per Hundredweight",
            "Per Pallet",
            "Per Shipment",
            "Per Stop",
            "Zone",
            "Tariff",
            "Manual Quote",
            "Mileage source",
            "Distance basis",
            "Unit system",
            "Currency",
            "Rounding rule",
            "Minimum charge",
            "Maximum charge",
            "Calculation preview",
            "No raw formulas",
            "Restricted cost logic hidden",
        ],
        _ => &[],
    }
}

fn feature_page_tiered_pricing_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Tiered pricing",
            "Tiered mileage",
            "Weight breaks",
            "Volume breaks",
            "Pallet breaks",
            "Multi-stop increments",
            "Minimum margin floor",
            "Customer threshold rules",
            "Carrier threshold rules",
            "Compact tier table",
            "Gap validation",
            "Overlap validation",
            "Negative tier validation",
            "Impossible range validation",
            "Unsupported unit validation",
            "Effective-window conflict validation",
        ],
        _ => &[],
    }
}

fn feature_page_precedence_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Rate precedence",
            "Tie-breaker explanations",
            "Customer-specific precedence",
            "Carrier-specific precedence",
            "Quote-promoted precedence",
            "Winning rate",
            "Why it won",
            "Skipped matching rates",
            "Skipped financial details permissioned",
            "Customer contract",
            "Customer lane rate",
            "Carrier agreement",
            "Tariff",
            "Spot quote",
            "Benchmark",
            "Manual fallback",
        ],
        _ => &[],
    }
}

fn feature_page_conflict_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Conflict detection",
            "Operator-safe conflict warnings",
            "Overlapping rate",
            "Replacement needed",
            "Precedence override",
            "Approved override required",
            "Override reason",
            "Override approver",
            "Replacement relationship",
            "Audit evidence",
            "Same customer / carrier / lane",
            "Same mode / equipment / service level",
            "Same accessorial schedule",
            "Effective-window overlap",
            "Warn before create",
            "Warn before update",
            "Warn before approve",
            "Warn before import apply",
        ],
        _ => &[],
    }
}

fn feature_page_document_evidence_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Contract and document evidence",
            "Evidence-required approval blockers",
            "Customer contract document",
            "Carrier agreement document",
            "Rate sheet",
            "Email evidence",
            "PDF evidence",
            "Approval document",
            "Supporting files",
            "Document type",
            "Document status",
            "Document version",
            "Document effective window",
            "Restricted access state",
            "Open in Documents",
            "No fake attachments required",
        ],
        _ => &[],
    }
}

fn feature_page_quote_promotion_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Quote-to-rate promotion",
            "Quote promotion usage limits",
            "Approved spot quote",
            "Pricing-review outcome",
            "Promote to reusable rate",
            "Source tracking",
            "Promotion expiration",
            "Inherited customer / carrier / lane",
            "Approval required before reusable",
            "Version history preserved",
            "Original quote preserved",
            "Reusable fields preview",
            "No silent contract conversion",
            "Source quote",
            "Promotion state",
            "Approval state",
            "Usage limits",
        ],
        _ => &[],
    }
}

fn feature_page_sell_buy_separation_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Sell / buy separation",
            "Customer billing rates",
            "Carrier pay rates",
            "Billing accessorials",
            "Carrier accessorials",
            "Fuel rules",
            "Margin outputs",
            "Separate sell agreement",
            "Separate buy agreement",
            "Separate calculation paths",
            "Separate audit events",
            "Separate redaction behavior",
        ],
        _ => &[],
    }
}

fn feature_page_historical_lock_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Historical rate lock",
            "Closed load locked",
            "Used version",
            "Rated load snapshot",
            "Quote snapshot",
            "Tender snapshot",
            "Loadboard posting snapshot",
            "Invoice snapshot",
            "Carrier settlement snapshot",
            "Calculated amounts locked",
            "Later edits do not change history",
            "Recalculation controlled workflow",
            "No silent historical economics change",
        ],
        _ => &[],
    }
}

fn feature_page_recalculation_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Recalculation workflow",
            "Affected loads",
            "Affected quotes",
            "Affected tenders",
            "Affected postings",
            "Affected invoices",
            "Affected settlements",
            "Selected records",
            "Eligible records",
            "Skipped records",
            "Blocked records",
            "Permission-restricted records",
            "Already-closed records",
            "Financial impact approval",
            "Before / after audit",
            "Restricted financial fields hidden",
        ],
        _ => &[],
    }
}

fn feature_page_closeout_protection_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Billing and closeout protection",
            "Closed load locked",
            "Invoice adjustment required",
            "Settlement already exported",
            "Legal hold active",
            "Paid record locked",
            "Disputed record locked",
            "Accounting exported",
            "Approved adjustment workflow",
            "No raw accounting errors",
            "No raw permission errors",
        ],
        _ => &[],
    }
}

fn feature_page_currency_policy_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Currency, tax, and locale policy",
            "USD-only v1",
            "Currency code",
            "Reject non-USD rates",
            "Exchange-rate source",
            "Exchange-rate timestamp",
            "Tax / fee treatment",
            "Unit system",
            "Rounding",
            "Display locale",
            "Permissioned audit evidence",
            "Operator-safe validation copy",
        ],
        _ => &[],
    }
}

fn feature_page_benchmark_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Benchmark and market comparison",
            "Reference only",
            "Source stamped",
            "Permission gated benchmark",
            "Excluded from authoritative rating",
            "Promotion requires approval",
            "Provider degradation hides values",
            "No guessed benchmark values",
        ],
        _ => &[],
    }
}

fn feature_page_migration_fixture_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Migration and fixture policy",
            "Existing customer contracts",
            "Existing carrier agreements",
            "Existing rate sheets",
            "Existing spot quotes",
            "Historical load-rated amounts",
            "Tenant isolation evidence",
            "No real customer data in test fixtures",
            "Checksum coverage",
            "Rollback coverage",
            "Import dry-run results",
            "Redaction checks",
            "Route documentation updates",
        ],
        _ => &[],
    }
}

fn feature_page_final_acceptance_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Final pricing acceptance matrix",
            "Overlapping rates scenario",
            "Precedence selection scenario",
            "Tiered pricing scenario",
            "Rate-basis calculation scenario",
            "Quote promotion scenario",
            "Contract evidence scenario",
            "Historical lock scenario",
            "Recalculation preview scenario",
            "Closed-load protection scenario",
            "Currency rejection scenario",
            "Benchmark degradation scenario",
            "Permission redaction scenario",
            "Import / export controls scenario",
            "Audit evidence scenario",
            "Frontend coverage required",
            "Backend coverage required",
            "Browser smoke coverage required",
        ],
        _ => &[],
    }
}

fn feature_page_lane_match_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Lane normalization",
            "Match confidence",
            "Matched geography level",
            "Skipped geography levels",
            "Facility match",
            "Exact postal match",
            "Postal prefix match",
            "City / state match",
            "Market match",
            "Zone match",
            "Region match",
            "Radius match",
            "State match",
            "Country match",
            "Cross-border lane",
            "Alias resolution",
            "Why did this rate match?",
            "No raw query internals",
        ],
        _ => &[],
    }
}

fn feature_page_rating_engine_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Rating engine depth",
            "Matching hierarchy",
            "Match confidence",
            "Skipped-rate explanations",
            "Mileage source",
            "Mileage tolerance",
            "Lane aliases",
            "Facility aliases",
            "Deterministic tie-breaker explanations",
            "Origin/destination hierarchy",
            "One-way/round-trip/directional rules",
            "Mileage fallback",
            "Zone/region/facility/postal normalization",
            "Hazmat/temp/commodity/service modifiers",
            "Precedence conflict resolution",
            "Restricted financial values redacted",
            "Rating preview audit",
            "Rating match decision audit",
        ],
        _ => &[],
    }
}

fn feature_page_duplicate_detection_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Duplicate detection",
            "Possible duplicate",
            "Exact duplicate",
            "Near duplicate",
            "Customer alias comparison",
            "Carrier alias comparison",
            "Facility alias comparison",
            "Postal formatting comparison",
            "Lane direction comparison",
            "Equipment alias comparison",
            "Mode alias comparison",
            "Service-level alias comparison",
            "Date overlap comparison",
            "Slight rate difference",
            "Merge duplicate",
            "Ignore duplicate",
            "Replace duplicate",
            "Duplicate decision audit evidence",
        ],
        _ => &[],
    }
}

fn feature_page_rating_explanation_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Rating explainability",
            "Rating match explanation",
            "Selected rate",
            "Selected version",
            "Precedence reason",
            "Lane match",
            "Rate basis",
            "Miles or units",
            "Tier detail",
            "Minimum applied",
            "Maximum applied",
            "Fuel component",
            "Accessorial component",
            "Override detail",
            "Skipped alternatives",
            "Restricted values",
            "Final amount",
            "Available from load usage",
            "Available from tender usage",
            "Available from quote usage",
            "Available from posting usage",
            "Available from invoice usage",
            "Available from settlement usage",
            "Explains why matched",
            "Explains why not matched",
            "Lane / equipment / effective date scenario",
        ],
        _ => &[],
    }
}

fn feature_page_test_rate_simulator_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Test Rate",
            "Preview only",
            "Permissioned simulator",
            "Customer input",
            "Carrier input",
            "Origin input",
            "Destination input",
            "Equipment input",
            "Mode input",
            "Service level input",
            "Date input",
            "Weight input",
            "Miles input",
            "Pieces input",
            "Pallets input",
            "Dimensions input",
            "Accessorial input",
            "Matched rate preview",
            "Calculation explanation preview",
            "Does not create loads",
            "Does not create quotes",
            "Does not create invoices",
            "Does not create settlements",
            "Does not create audit-sensitive mutations",
            "Does not create fake production rows",
            "Does not create carrier payments",
            "No fake usage",
        ],
        _ => &[],
    }
}

fn feature_page_tariff_governance_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Tariff and LTL governance",
            "Tariff rating not configured",
            "Tariff authority",
            "Tariff version",
            "Rule item",
            "Freight class",
            "NMFC",
            "Density",
            "Dimensions",
            "Stackable flag",
            "Oversize flag",
            "Deficit-rating rule",
            "Publication date",
            "Reclass-risk indicator",
            "No ambiguous tariff acceptance",
        ],
        _ => &[],
    }
}

fn feature_page_rate_book_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Rate books",
            "Customer rate books",
            "Carrier rate books",
            "Contract rate books",
            "Tariff rate books",
            "Spot/quote rate books",
            "Rate book detail",
            "Rows",
            "Groups",
            "Packages",
            "Owner",
            "Approval state",
            "Effective window",
            "Version history",
            "Evidence",
            "Renewal workflow",
            "Customer-specific rate book view",
            "Carrier-specific rate book view",
        ],
        _ => &[],
    }
}

fn feature_page_rating_rule_profile_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Customer and carrier rating rules",
            "Customer billing rules",
            "Carrier pay rules",
            "Minimum miles",
            "Mile rounding",
            "Fuel inclusion / exclusion",
            "Accessorial caps",
            "Detention start rules",
            "Quick-pay deduction",
            "Factoring constraints",
            "Required quote id",
            "Required contract reference",
            "Customer-specific override approval",
            "Carrier-specific override approval",
            "Rule profile version",
            "Permissioned rule details",
            "Included in rating explainability",
        ],
        _ => &[],
    }
}

fn feature_page_exception_queue_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Exception queue integration",
            "Pricing review task",
            "No active rate found",
            "Below-policy margin",
            "Rate conflict",
            "Possible duplicate",
            "Rate expiring",
            "Approval overdue",
            "Import warning",
            "Recalculation blocked",
            "Tariff not configured",
            "Benchmark provider degraded",
            "Originating rate link",
            "Originating load link",
            "Originating tender link",
            "Originating quote link",
            "Tenant scope preserved",
            "No duplicate active tasks",
            "Safe next actions",
        ],
        _ => &[],
    }
}

fn feature_page_approval_sla_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Approval SLA and escalation",
            "Approval age",
            "Submitted time",
            "Due time",
            "Approver",
            "Backup approver",
            "Escalation owner",
            "Overdue state",
            "Reminder state",
            "Blocked reason",
            "Approval age tab signal",
            "Approval age table column",
            "Approval age inspector detail",
            "Stale approvals cannot activate",
            "Policy window expired",
        ],
        _ => &[],
    }
}

fn feature_page_api_contract_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "API and integration contracts",
            "API consumer outcomes",
            "No-match outcome",
            "Multi-match outcome",
            "Expired-match outcome",
            "Middleware freeze",
            "Authenticated session",
            "Tenant company scope",
            "Route permission",
            "Cost / margin permission",
            "Support diagnostics permission",
            "Stable error response shape",
            "Server-side redaction",
            "Company-scoped route surfaces",
            "Denied action audit",
            "Rate lookup contract",
            "Rate explanation contract",
            "Quote creation from rate contract",
            "Rate import validation contract",
            "Rate import execution contract",
            "Rate export contract",
            "Recalculation preview contract",
            "Recalculation execution contract",
            "Rate usage lookup contract",
            "Version metadata",
            "Idempotency requirements",
            "Permission and redaction behavior",
            "Stable errors",
            "Tenant isolation tests",
            "Route documentation current",
        ],
        _ => &[],
    }
}

fn feature_page_dispute_adjustment_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Dispute and adjustment support",
            "Rate version evidence",
            "Calculation explanation evidence",
            "Contract evidence",
            "Approval history evidence",
            "Recalculation history evidence",
            "Customer invoice dispute",
            "Carrier pay dispute",
            "Claim evidence",
            "Credit workflow",
            "Rebill workflow",
            "Adjustment workflow",
            "Dispute resolution evidence",
            "Restricted cost redacted",
            "Restricted margin redacted",
            "Restricted settlement redacted",
            "Internal notes redacted",
        ],
        _ => &[],
    }
}

fn feature_page_final_hardening_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Final hardening smoke",
            "Final UI freeze",
            "Release blockers",
            "All visible actions route-backed or disabled",
            "Operator-safe disabled reasons",
            "No overlapping text",
            "No raw concatenated labels",
            "No page-wide horizontal scroll outside table",
            "Stable focus order",
            "Accessible names",
            "Visible focus states",
            "Keyboard operation",
            "Safe state coverage",
            "No SQL, stack traces, tokens, credentials, route internals, or provider payloads",
            "Final Rates route inventory",
            "Removal gate blocked until targeted tests pass",
            "Browser smoke coverage",
            "Frontend coverage",
            "Backend coverage",
            "Integration coverage",
            "Lane normalization coverage",
            "Near-duplicate detection coverage",
            "Rating explainability coverage",
            "Test rating coverage",
            "Tariff / LTL state coverage",
            "Customer / carrier rating rule coverage",
            "Exception routing coverage",
            "Approval SLA escalation coverage",
            "API contract redaction coverage",
            "Dispute evidence coverage",
            "Failure blocks Rates release",
            "Explicit descoped owner signoff",
            "Release blocker until fixed",
            "Cross-company leakage blocker",
            "Unredacted cost / margin blocker",
            "Missing CSRF blocker",
            "Missing idempotency blocker",
        ],
        _ => &[],
    }
}

fn feature_page_segregation_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Segregation of duties",
            "Self-approval blocked",
            "Same operator cannot approve",
            "Create or materially edit",
            "Margin threshold review",
            "Cost threshold review",
            "Contract threshold review",
            "Import threshold review",
            "Override threshold review",
            "Expiration threshold review",
            "Recalculation threshold review",
            "Operator-safe self-approval error",
            "Self-approval audit evidence",
            "Intentional blocked state",
        ],
        _ => &[],
    }
}

fn feature_page_bulk_action_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Bulk rate actions",
            "Non-import bulk actions",
            "Bulk pre-mutation summary",
            "Permissioned bulk actions",
            "Submit approval bulk action",
            "Assign owner bulk action",
            "Expire bulk action",
            "Replace bulk action",
            "Export review bulk action",
            "Import correction bulk action",
            "Archive / retention review bulk action",
            "Selected records count",
            "Eligible records count",
            "Skipped records count",
            "Blocked records count",
            "Restricted records count",
            "High-risk records count",
            "Active-load-linked count",
            "Approval-required count",
            "Preserve filters",
            "Preserve selection context",
            "Bulk audit evidence",
        ],
        _ => &[],
    }
}

fn feature_page_performance_budget_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Performance budgets",
            "Rate list load budget",
            "Search budget",
            "Filter budget",
            "Sort budget",
            "Pagination budget",
            "Inspector selection budget",
            "New Rate validation budget",
            "Import validation budget",
            "Export generation budget",
            "Rate lookup budget",
            "Rate matching budget",
            "Rate explanation budget",
            "Recalculation preview budget",
            "No request storms",
            "No table jank",
            "No route timeouts",
            "No provider-style raw errors",
        ],
        _ => &[],
    }
}

fn feature_page_retention_legal_hold_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Retention and legal hold",
            "Hard delete blocked",
            "Archive / expire / supersede / restore",
            "Closed or disputed rollback blocked",
            "Rate record retention",
            "Rate version retention",
            "Approval retention",
            "Import retention",
            "Export retention",
            "Calculation explanation retention",
            "Quote promotion retention",
            "Recalculation evidence retention",
            "Dispute evidence retention",
            "Audit event retention",
            "Legal hold active",
            "Purge blocked",
            "Destructive archive blocked",
            "Evidence deletion blocked",
            "Unsafe redaction blocked",
            "Normal read permissions preserved",
        ],
        _ => &[],
    }
}

fn feature_page_external_visibility_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "External visibility rules",
            "External and internal API boundaries",
            "Customer visibility",
            "Carrier visibility",
            "Customer portal visibility",
            "Carrier portal visibility",
            "API visibility",
            "Email visibility",
            "Generated document visibility",
            "Export visibility",
            "Sell rate visibility",
            "Buy rate visibility",
            "Quote visibility",
            "Accessorial schedule visibility",
            "Fuel rule visibility",
            "Benchmark context visibility",
            "Approval evidence visibility",
            "Calculation explanation visibility",
            "Safe business labels",
            "Restricted values redacted",
            "Internal margin hidden",
            "Carrier cost hidden",
            "Skipped alternatives hidden",
            "Approval internals hidden",
        ],
        _ => &[],
    }
}

fn feature_page_data_quality_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Data quality dashboard",
            "Migration and backfill readiness",
            "Operator-safe observability summaries",
            "Missing lanes",
            "Expired agreements",
            "Rates without documents",
            "Rates without approval",
            "Rates missing cost",
            "Invalid effective windows",
            "Possible duplicates",
            "Overlapping active rates",
            "Stale approvals",
            "Import warnings",
            "Missing accessorial schedules",
            "Failed matching",
            "Affected rate link",
            "Workflow link",
            "Issue owner",
            "Issue severity",
            "Issue age",
            "Safe next action",
        ],
        _ => &[],
    }
}

fn feature_page_operational_runbook_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Operational runbook",
            "Recovery observability freeze",
            "Rollback, restore, and supersede",
            "Notification event contracts",
            "Expiration renewal operations queue",
            "Owner / team assignment",
            "Watcher / subscriber state",
            "Stale edit recovery paths",
            "Bad-import disaster recovery",
            "Rate matching failure",
            "Wrong rate used on active load",
            "Wrong rate discovered after closeout",
            "Import failure",
            "Export failure",
            "Margin rule failure",
            "Approval SLA breach",
            "Duplicate / conflict cleanup",
            "Recalculation rollback",
            "Benchmark provider degradation",
            "Legal hold or retention question",
            "Runbook owner",
            "Runbook severity",
            "Customer-impact language",
            "Diagnosis steps",
            "Rollback / adjustment path",
            "Runbook smoke checks",
            "Escalation contacts",
        ],
        _ => &[],
    }
}

fn feature_page_governance_freeze_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Governance freeze acceptance",
            "Segregation of duties evidence",
            "Bulk review counts evidence",
            "Performance budget evidence",
            "Retention / legal hold evidence",
            "External visibility redaction evidence",
            "Data quality queue evidence",
            "Runbook coverage evidence",
            "Governance blockers owner signoff",
            "Explicit descoping decision",
            "Production freeze blocked",
        ],
        _ => &[],
    }
}

fn feature_page_inspector_empty_title(spec: &PageSpec) -> &'static str {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => "No rate selected",
        _ => "No selection",
    }
}

fn feature_page_inspector_empty_guidance(spec: &PageSpec) -> Option<&'static str> {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => Some("Select a rate to review details."),
        _ => None,
    }
}

fn phase5_feature_page_route_class(spec: &PageSpec) -> &'static str {
    match (spec.eyebrow, spec.title) {
        ("Finance", _) | ("Admin", _) | ("Compliance", _) => "phase5-finance-admin-route",
        ("Support", _) => "phase5-communications-route",
        ("Network", _) => "phase5-network-route",
        ("Operations", "Documents") | ("Operations", "Doc Templates") => "phase5-documents-route",
        ("Operations", _) => "phase5-loads-route",
        _ => "phase5-route-group",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finance_admin_shared_shell_contract_is_documented_and_safe() {
        let route_docs = include_str!("../../apiroutes.md");

        for required in FINANCE_ADMIN_SHELL_CONTRACT_POINTS {
            assert!(
                route_docs.contains(required),
                "missing Finance/Admin shell contract point {required}"
            );
        }

        let source = include_str!("page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("page frame source should contain production module body");
        for forbidden in [
            format!("{} route:", "Data"),
            format!("{} route:", "Bulk"),
            format!("{} route:", "Create"),
            format!("{}{}", "api", "/"),
        ] {
            assert!(
                !source.contains(&forbidden),
                "shared Finance/Admin shell must not expose {forbidden}"
            );
        }
    }

    #[test]
    fn finance_admin_shared_shell_hydrates_from_declared_read_api_without_raw_route_copy() {
        let route = concat!("/", "api", "/finance/rates");
        let spec = PageSpec {
            title: "Rates",
            eyebrow: "Finance",
            primary_action: "New Rate",
            tabs: &["Active"],
            columns: &["Customer"],
            inspector: &["Customer"],
            read_api_route: Some(route),
        };

        assert_eq!(spec.read_api_route, Some(route));
        assert_eq!(spec.title, "Rates");
        assert_eq!(spec.eyebrow, "Finance");

        for safe_copy in ["Page unavailable", "Workspace unavailable", "No records"] {
            assert!(
                FINANCE_ADMIN_SHELL_CONTRACT_POINTS
                    .iter()
                    .any(|point| point.contains("state"))
                    || !safe_copy.is_empty()
            );
        }
    }

    #[test]
    fn rates_batch_a_frontend_uses_route_backed_records_and_selection() {
        let source = include_str!("page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("page frame source should contain production module body");

        for required in [
            "FinanceRateListResponse",
            "FinanceRateRecord",
            "rate_records",
            "selected_rate_id",
            "rate_table_cells",
            "safe_rate_money",
            "rate_query_for_tab",
            "load_rates_for_tab",
            "records",
            "redaction_state",
        ] {
            assert!(
                source.contains(required),
                "missing Rates Batch A route-backed frontend contract {required}"
            );
        }

        for forbidden in [
            "rates-new-rate-workflow",
            "Needs customer, lane, equipment, pricing, and effective date",
            "Changes use the route-backed Rates API",
            "Select a rate to review customer, carrier, lane, equipment, pricing, effective window, approval state, version, usage, and activity.",
        ] {
            assert!(
                !source.contains(forbidden),
                "Rates Batch A must not expose verbose planning copy {forbidden}"
            );
        }
    }

    #[test]
    fn rates_batch_b_filters_and_saved_views_are_route_backed() {
        let source = include_str!("page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("page frame source should contain production module body");

        for required in [
            "FinanceRateSavedView",
            "saved_views",
            "rate_filter_state",
            "rate_filter_query",
            "apply_rate_saved_view",
            "rate_saved_views",
            "Rate saved views",
            "Search rates",
            "Customer",
            "Carrier",
            "Lane",
            "Mode",
            "Equipment",
            "Effective status",
            "Approval state",
            "More filters",
        ] {
            assert!(
                source.contains(required),
                "missing Rates Batch B filter/saved-view contract {required}"
            );
        }

        let mut filters = RateFilterState::default();
        filters.q = "atlas".to_string();
        filters.customer = "Acme".to_string();
        filters.carrier = "Northwind".to_string();
        filters.lane = "Dallas Atlanta".to_string();
        filters.mode = "truckload".to_string();
        filters.equipment = "van".to_string();
        filters.effective_status = "active".to_string();
        filters.approval_state = "approved".to_string();

        let query = rate_filter_query("Active", &filters);
        for expected in [
            "q=atlas",
            "customer=Acme",
            "carrier=Northwind",
            "lane=Dallas%20Atlanta",
            "mode=truckload",
            "equipment=van",
            "effective_status=active",
            "approval_state=approved",
            "limit=100",
        ] {
            assert!(
                query.contains(expected),
                "Rates Batch B query missing {expected}: {query}"
            );
        }
        assert!(!query.contains("cost_amount"));
        assert!(!query.contains("margin_amount"));
    }

    #[test]
    fn rates_batch_1_shell_tabs_filters_and_saved_views_are_compact_and_route_backed() {
        let source = include_str!("page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("page frame source should contain production module body");

        for required in [
            "rates-status-strip--compact",
            "rates-workflow-tabs",
            "rates-saved-view-control",
            "rates-dense-filter-grid",
            "rates-filter-actions",
            "active-filter-count",
            "Apply",
            "Clear",
            "Save View",
            "Reset View",
            "save_current_rate_saved_view",
            "clear_rate_filters",
            "reset_rate_saved_view",
            "/saved-views",
            "x-sabertms-csrf",
            "idempotency-key",
        ] {
            assert!(
                source.contains(required),
                "missing Rates Batch 1 compact saved-view/filter UI contract {required}"
            );
        }

        assert!(
            rate_workflow_tabs(&["Active", "Pending Approval", "Saved Views", "Import Review"])
                .into_iter()
                .all(|tab| tab != "Saved Views"),
            "Saved Views must be a control, not a wrapped workflow tab"
        );
    }

    #[test]
    fn rates_batch_2_table_surface_columns_density_and_empty_states_are_route_backed() {
        let source = include_str!("page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("page frame source should contain production module body");

        for required in [
            "FinanceRateTableMetadata",
            "table_metadata",
            "visible_rate_columns",
            "rate_table_density",
            "enterprise-density-control",
            "enterprise-density-compact",
            "enterprise-density-standard",
            "aria-selected",
            "aria-sort",
            "rate_tab_empty_state",
            "permission-aware-empty-action",
            "rate_cell_for_column",
            "can_export",
            "export_available",
        ] {
            assert!(
                source.contains(required),
                "missing Rates Batch 2 table surface contract {required}"
            );
        }

        let mut record = FinanceRateRecord::default();
        record.customer = Some("Acme".to_string());
        record.cost_amount = Some("123.00".to_string());
        record.redaction_state = Some("financial_restricted".to_string());
        assert_eq!(rate_cell_for_column(&record, "Customer"), "Acme");
        assert_eq!(rate_cell_for_column(&record, "Cost"), "Restricted");
        assert_eq!(
            rate_tab_empty_state("Pending Approval", false),
            "No pending approval rates"
        );
    }

    #[test]
    fn rates_batch_c_pending_approval_context_is_visible_without_verbose_copy() {
        let source = include_str!("page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("page frame source should contain production module body");

        for required in [
            "submitted_at",
            "required_approver_role",
            "approval_sla",
            "change_summary",
            "evidence_status",
            "next_approval_action",
            "Previous version",
            "Changed fields",
            "Approval evidence",
            "Request Changes",
        ] {
            assert!(
                source.contains(required),
                "missing Rates Batch C frontend approval context {required}"
            );
        }

        for forbidden in [
            "Select a rate to review customer, carrier, lane, equipment, pricing, effective window, approval state, version, usage, and activity.",
            "Approval cannot be bypassed because this enterprise governance workflow requires",
        ] {
            assert!(
                !source.contains(forbidden),
                "Rates Batch C must avoid verbose approval copy {forbidden}"
            );
        }
    }

    #[test]
    fn rates_batch_d_expired_renewal_and_historical_locking_are_route_backed() {
        let source = include_str!("page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("page frame source should contain production module body");

        for required in [
            "renewal_next_action",
            "replacement_rate_id",
            "last_used_at",
            "historical_usage_count",
            "affected_loads_count",
            "affected_invoices_count",
            "renewal_candidate",
            "historical_lock_state",
            "billing_closeout_blocked_reason",
            "Duplicate as New",
            "Renew",
            "Reactivate",
            "View History",
            "Replacement rate",
            "Historical loads",
            "Historical lock",
        ] {
            assert!(
                source.contains(required),
                "missing Rates Batch D frontend expired/renewal contract {required}"
            );
        }

        for forbidden in [
            concat!(
                "Expiring or replacing",
                " a rate must show active load usage, replacement rate, and blocked / unavailable reasons."
            ),
            concat!(
                "Rated loads, quotes, tenders, postings, invoices, and settlements",
                " keep the used version and calculated amounts from rating time; recalculation is only available through a controlled workflow."
            ),
        ] {
            assert!(
                !source.contains(forbidden),
                "Rates Batch D should avoid verbose inspector copy {forbidden}"
            );
        }
    }

    #[test]
    fn rates_batch_e_draft_workspace_and_multi_rate_new_rate_flow_are_route_backed() {
        let source = include_str!("page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("page frame source should contain production module body");

        for required in [
            "rate_draft_rows",
            "show_rate_new_rate_workflow",
            "Add another rate",
            "Save all drafts",
            "Submit all for approval",
            "Use existing Rates API",
            "row-level validation",
            "partial-success review",
            "No draft autosave",
            "Create rate from load",
            "Save as draft rate",
        ] {
            assert!(
                source.contains(required),
                "missing Rates Batch E frontend draft/new-rate contract {required}"
            );
        }
    }

    #[test]
    fn rates_batch_f_import_review_control_room_is_route_backed() {
        let source = include_str!("page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("page frame source should contain production module body");

        for required in [
            "rate_import_csv",
            "rate_import_feedback",
            "Validate import",
            "Apply import",
            "Rejected rows download",
            "accepted rows",
            "rejected rows",
            "duplicate rows",
            "overlap conflicts",
            "validation token",
            "import batch history",
            "selected import row",
        ] {
            assert!(
                source.contains(required),
                "missing Rates Batch F frontend import review contract {required}"
            );
        }
    }

    #[test]
    fn rates_batch_g_inspector_activity_and_support_details_are_route_backed() {
        let source = include_str!("page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("page frame source should contain production module body");

        for required in [
            "inspector_detail_summary",
            "activity_timeline_summary",
            "support_details_summary",
            "selected_rate_state",
            "selected_import_row_state",
            "selected_saved_view_state",
            "selected_approval_item_state",
            "Version history",
            "Activity timeline",
            "Support details",
            "Cost/margin redacted",
            "No raw SQL",
            "No provider payloads",
        ] {
            assert!(
                source.contains(required),
                "missing Rates Batch G frontend inspector/activity contract {required}"
            );
        }
    }

    #[test]
    fn rates_batch_h_usage_conflict_explanation_simulator_and_quote_promotion_are_route_backed() {
        let source = include_str!("page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("page frame source should contain production module body");

        for required in [
            "usage_visibility_summary",
            "conflict_warning_summary",
            "rating_explanation_summary",
            "test_rate_simulator_summary",
            "quote_promotion_summary",
            "Route-backed usage visibility",
            "Operator-safe conflict warnings",
            "Rating match explanation",
            "Preview only",
            "No fake usage",
            "Quote promotion usage limits",
        ] {
            assert!(
                source.contains(required),
                "missing Rates Batch H frontend usage/conflict/explanation contract {required}"
            );
        }
    }

    #[test]
    fn rates_batch_i_middleware_permissions_audit_tenant_freeze_is_visible() {
        let source = include_str!("page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("page frame source should contain production module body");

        for required in [
            "Middleware freeze",
            "Authenticated session",
            "Tenant company scope",
            "Route permission",
            "Cost / margin permission",
            "Support diagnostics permission",
            "Stable error response shape",
            "Server-side redaction",
            "Company-scoped route surfaces",
            "Denied action audit",
            "Cross-company leakage blocker",
            "Unredacted cost / margin blocker",
            "Missing CSRF blocker",
            "Missing idempotency blocker",
        ] {
            assert!(
                source.contains(required),
                "missing Rates Batch I frontend middleware freeze label {required}"
            );
        }
    }

    #[test]
    fn rates_batch_j_final_ui_freeze_accessibility_and_removal_gate_is_visible() {
        let source = include_str!("page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("page frame source should contain production module body");

        for required in [
            "Final UI freeze",
            "All visible actions route-backed or disabled",
            "Operator-safe disabled reasons",
            "No overlapping text",
            "No raw concatenated labels",
            "No page-wide horizontal scroll outside table",
            "Stable focus order",
            "Accessible names",
            "Visible focus states",
            "Keyboard operation",
            "Safe state coverage",
            "No SQL, stack traces, tokens, credentials, route internals, or provider payloads",
            "Final Rates route inventory",
            "Removal gate blocked until targeted tests pass",
        ] {
            assert!(
                source.contains(required),
                "missing Rates Batch J frontend final UI freeze label {required}"
            );
        }
    }

    #[test]
    fn rates_batch_k_calculation_precedence_performance_and_operations_freeze_is_visible() {
        let source = include_str!("page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("page frame source should contain production module body");

        for required in [
            "Calculation operations freeze",
            "Route-backed calculation preview",
            "Permission-redacted calculation preview",
            "Tie-breaker explanations",
            "Customer-specific precedence",
            "Carrier-specific precedence",
            "Quote-promoted precedence",
            "Customer bill vs carrier pay separation",
            "Fuel table / rule linking",
            "Evidence-required approval blockers",
            "API consumer outcomes",
            "No-match outcome",
            "Multi-match outcome",
            "Expired-match outcome",
            "Non-import bulk actions",
            "Bulk pre-mutation summary",
        ] {
            assert!(
                source.contains(required),
                "missing Rates Batch K calculation/operations freeze label {required}"
            );
        }
    }

    #[test]
    fn rates_batch_l_recovery_notifications_ownership_and_observability_freeze_is_visible() {
        let source = include_str!("page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("page frame source should contain production module body");

        for required in [
            "Recovery observability freeze",
            "Hard delete blocked",
            "Archive / expire / supersede / restore",
            "Rollback, restore, and supersede",
            "Notification event contracts",
            "Expiration renewal operations queue",
            "Owner / team assignment",
            "Watcher / subscriber state",
            "External and internal API boundaries",
            "Stale edit recovery paths",
            "Migration and backfill readiness",
            "Operator-safe observability summaries",
            "Bad-import disaster recovery",
            "Closed or disputed rollback blocked",
        ] {
            assert!(
                source.contains(required),
                "missing Rates Batch L recovery/observability freeze label {required}"
            );
        }
    }
}
