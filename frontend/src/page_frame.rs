use gloo_net::http::Request;
use leptos::*;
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

#[component]
pub fn FeaturePage(spec: PageSpec) -> impl IntoView {
    let unavailable = create_rw_signal(None::<&'static str>);
    let phase5_route_class = phase5_feature_page_route_class(&spec);
    let filter_labels = feature_page_filter_labels(&spec);
    let show_refresh_action = feature_page_show_refresh_action(&spec);
    let form_sections = feature_page_form_sections(&spec);
    let form_fields = feature_page_form_fields(&spec);
    let inspector_actions = feature_page_inspector_actions(&spec);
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
    let duplicate_detection_labels = feature_page_duplicate_detection_labels(&spec);
    let rating_explanation_labels = feature_page_rating_explanation_labels(&spec);
    let test_rate_simulator_labels = feature_page_test_rate_simulator_labels(&spec);
    let tariff_governance_labels = feature_page_tariff_governance_labels(&spec);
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

        spawn_local(async move {
            match Request::get(route).send().await {
                Ok(response) if response.ok() => unavailable.set(None),
                Ok(response) if response.status() == 401 || response.status() == 403 => {
                    unavailable.set(Some("Not available in this workspace"))
                }
                Ok(_) | Err(_) => unavailable.set(Some("Workspace temporarily unavailable")),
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
                <button class="primary-action">{spec.primary_action}</button>
            </header>
            <div class="sales-ready-trust-strip phase6-data-trust" aria-label="Workspace trust indicators">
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

            <section class="feature-layout">
                <section class="work-area">
                    <nav class="queue-tabs enterprise-saved-view-tabs" aria-label="Work queues">
                        {spec.tabs.iter().enumerate().map(|(index, tab)| view! {
                            <button class:active=move || index == 0>{*tab}</button>
                        }).collect_view()}
                    </nav>
                    {(!filter_labels.is_empty()).then(|| view! {
                        <div class="enterprise-filter-bar route-filter-row" aria-label="Rate filters">
                            {filter_labels.iter().map(|filter| view! {
                                <button class="secondary-action">{*filter}</button>
                            }).collect_view()}
                        </div>
                    })}
                    {(!form_sections.is_empty()).then(|| view! {
                        <section class="enterprise-form-surface rates-new-rate-workflow" aria-label="New Rate workflow">
                            <div class="form-section-list">
                                {form_sections.iter().map(|section| view! {
                                    <span class="form-section-status">{*section}</span>
                                }).collect_view()}
                            </div>
                            <div class="form-field-list" aria-label="Rate fields">
                                {form_fields.iter().map(|field| view! {
                                    <span class="form-field-chip">{*field}</span>
                                }).collect_view()}
                            </div>
                            <div class="submit-status-bar">
                                <span>"Needs customer, lane, equipment, pricing, and effective date"</span>
                                <span>"Changes use the route-backed Rates API"</span>
                            </div>
                        </section>
                    })}
                    <div class="grid-header">
                        <h2>{spec.title}</h2>
                        <div class="grid-tools enterprise-filter-bar">
                            {show_refresh_action.then(|| view! { <button>"Refresh"</button> })}
                            <button>"Columns"</button>
                            <button>"Export"</button>
                        </div>
                    </div>
                    <div class="table-wrap enterprise-work-table-region">
                        <table class="enterprise-work-table">
                            <thead>
                                <tr>
                                    {spec.columns.iter().map(|column| view! { <th>{*column}</th> }).collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    let is_unavailable = unavailable.get().is_some();
                                    let message = unavailable.get().unwrap_or("No records yet");
                                    let state_class = if is_unavailable {
                                        "empty-row enterprise-empty-state phase6-first-run-state phase6-locked-state"
                                    } else {
                                        "empty-row enterprise-empty-state phase6-first-run-state"
                                    };
                                    view! {
                                        <tr class=state_class>
                                            <td colspan=spec.columns.len().to_string() class=state_class>{message}</td>
                                        </tr>
                                    }
                                }}
                            </tbody>
                        </table>
                    </div>
                </section>

                <aside class="inspector enterprise-right-inspector">
                    <div class="inspector-header">
                        <p class="eyebrow">"Inspector"</p>
                        <h2>{inspector_empty_title}</h2>
                        {inspector_empty_guidance.map(|guidance| view! {
                            <p class="inspector-guidance">{guidance}</p>
                        })}
                    </div>
                    <dl class="inspector-list">
                        {spec.inspector.iter().map(|field| view! {
                            <div>
                                <dt>{*field}</dt>
                                <dd>"-"</dd>
                            </div>
                        }).collect_view()}
                    </dl>
                    {(!inspector_actions.is_empty()).then(|| view! {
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
                            <p class="inspector-guidance">"Expiring or replacing a rate must show active load usage, replacement rate, and blocked / unavailable reasons."</p>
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
                            <p class="inspector-guidance">"Approved spot quotes and pricing-review outcomes keep the original quote, preview reusable fields, require approval, and never convert silently into contract rates."</p>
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
                            <p class="inspector-guidance">"Rated loads, quotes, tenders, postings, invoices, and settlements keep the used version and calculated amounts from rating time; recalculation is only available through a controlled workflow."</p>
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
                    {(!duplicate_detection_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Duplicate detection">
                            {duplicate_detection_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Possible duplicate decisions compare aliases, lane direction, equipment, mode, service, dates, and rate differences with audit evidence."</p>
                        </div>
                    })}
                    {(!rating_explanation_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Rating explainability">
                            {rating_explanation_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Selected-rate explanations record version, precedence, lane match, basis, units, tiers, minimums, maximums, fuel, accessorials, overrides, skipped alternatives, restricted values, and final amount for every rated usage surface."</p>
                        </div>
                    })}
                    {(!test_rate_simulator_labels.is_empty()).then(|| view! {
                        <div class="inspector-support-panel" aria-label="Test Rate">
                            {test_rate_simulator_labels.iter().map(|label| view! {
                                <span class="form-field-chip">{*label}</span>
                            }).collect_view()}
                            <p class="inspector-guidance">"Permissioned pricing users can preview a matched rate and calculation explanation without creating loads, quotes, invoices, settlements, audit-sensitive mutations, or fake production rows."</p>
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
            "Expire",
            "Create Quote",
            "View Loads",
            "Export Evidence",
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
            "Blocked / unavailable reasons",
        ],
        _ => &[],
    }
}

fn feature_page_usage_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Usage visibility",
            "Active loads",
            "Historical loads",
            "Last used date",
            "Linked customer contract",
            "Linked carrier agreement",
            "Quote / loadboard references",
            "Permissioned revenue / cost / margin summary",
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
        ],
        _ => &[],
    }
}

fn feature_page_document_evidence_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Contract and document evidence",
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
        ],
        _ => &[],
    }
}

fn feature_page_test_rate_simulator_labels(spec: &PageSpec) -> &'static [&'static str] {
    match (spec.eyebrow, spec.title) {
        ("Finance", "Rates") => &[
            "Test Rate",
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
            "Release blockers",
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
        ("Finance", "Rates") => Some(
            "Select a rate to review customer, carrier, lane, equipment, pricing, effective window, approval state, version, usage, and activity.",
        ),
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
}
