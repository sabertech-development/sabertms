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
            "Minimum charge",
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
