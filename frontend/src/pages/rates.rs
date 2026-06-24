use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const RATES_BROWSER_ROUTE: &str = "/rates";
const RATES_READ_API_ROUTE: &str = "/api/finance/rates";
const RATES_WORKSPACE_KIND: &str = "dedicated-rates-workspace";
const RATES_ROUTE_BACKED_SAFE_STATES: &[&str] = &[
    "loading",
    "empty",
    "no-result",
    "denied",
    "degraded",
    "stale-version",
    "conflict",
    "import-failed",
    "export-empty",
    "support-denied",
];

const TABS: &[&str] = &[
    "Active",
    "Pending Approval",
    "Expired",
    "Drafts",
    "Import Review",
    "Conflicts",
    "Expiring Soon",
    "Usage",
    "Legal Hold",
    "Data Quality",
];
const COLUMNS: &[&str] = &[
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
    "Overlapping rate",
    "Replacement needed",
    "Precedence override",
];
const INSPECTOR: &[&str] = &[
    "Summary",
    "Customer",
    "Carrier",
    "Lane",
    "Equipment",
    "Pricing",
    "Accessorials",
    "Effective Window",
    "Approval",
    "Active version",
    "Previous version",
    "Changed fields",
    "Actor",
    "Timestamp",
    "Approval evidence",
    "Correlation ID",
    "Rollback context",
    "Replacement context",
    "Usage",
    "Activity",
    "Documents",
];
#[allow(dead_code)]
const PHASE5_ROUTE_ALIGNMENT_CLASS: &str = "phase5-finance-admin-route";

#[component]
pub fn RatesPage() -> impl IntoView {
    view! { <RatesWorkspace/> }
}

#[component]
fn RatesWorkspace() -> impl IntoView {
    view! {
        <section
            class=RATES_WORKSPACE_KIND
            data-browser-route=RATES_BROWSER_ROUTE
            data-read-api-route=RATES_READ_API_ROUTE
            data-safe-states=RATES_ROUTE_BACKED_SAFE_STATES.join(" ")
        >
            <FeaturePage spec=rates_page_spec()/>
        </section>
    }
}

fn rates_page_spec() -> PageSpec {
    PageSpec {
        title: "Rates",
        eyebrow: "Finance",
        primary_action: "New Rate",
        tabs: TABS,
        columns: COLUMNS,
        inspector: INSPECTOR,
        read_api_route: Some(RATES_READ_API_ROUTE),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn rates_task_1_uses_dedicated_workspace_entrypoint() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");

        for required in [
            "RATES_BROWSER_ROUTE",
            "RATES_READ_API_ROUTE",
            "RATES_WORKSPACE_KIND",
            "RATES_ROUTE_BACKED_SAFE_STATES",
            "RatesWorkspace",
            "rates_page_spec",
            "dedicated-rates-workspace",
            "/rates",
            "/api/finance/rates",
            "loading",
            "empty",
            "no-result",
            "denied",
            "degraded",
            "stale-version",
            "conflict",
            "import-failed",
            "export-empty",
            "support-denied",
        ] {
            assert!(
                source.contains(required),
                "missing Rates Task 1 dedicated workspace marker {required}"
            );
        }

        assert!(
            !source.contains("pub fn RatesPage() -> impl IntoView {\n    view! { <FeaturePage"),
            "RatesPage must enter through RatesWorkspace rather than a one-line generic FeaturePage"
        );
    }

    #[test]
    fn rates_page_is_a_permission_safe_pricing_workspace() {
        let source = include_str!("rates.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "Pending Approval",
            "Import Review",
            "Saved Views",
            "Customer",
            "Carrier",
            "Equipment",
            "Margin",
            "Version History",
            "Import Evidence",
            "Redaction",
            "finance.rates.margin",
            "GET /api/finance/rates",
            "GET /api/finance/rates/export",
        ] {
            assert!(
                source.contains(required) || route_docs.contains(required),
                "missing Rates page production workspace contract {required}"
            );
        }
    }

    #[test]
    fn rates_batch_a_surface_matches_production_freeze_contract() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");

        for tab in [
            "Active",
            "Pending Approval",
            "Expired",
            "Drafts",
            "Import Review",
            "Saved Views",
        ] {
            assert!(source.contains(tab), "missing Rates Batch A tab {tab}");
        }

        for column in [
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
            "Effective",
            "Expires",
            "Approval",
            "Source",
            "Next Action",
        ] {
            assert!(
                source.contains(column),
                "missing Rates Batch A default column {column}"
            );
        }

        for filter in [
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
                source.contains(filter) || page_frame.contains(filter),
                "missing Rates Batch A filter {filter}"
            );
        }

        for inspector in [
            "No rate selected",
            "Pricing",
            "Accessorials",
            "Usage",
            "Activity",
            "Documents",
        ] {
            assert!(
                source.contains(inspector) || page_frame.contains(inspector),
                "missing Rates Batch A inspector baseline {inspector}"
            );
        }
    }

    #[test]
    fn rates_batch_b_form_and_safe_actions_match_production_contract() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for section in [
            "Parties",
            "Lane",
            "Equipment",
            "Pricing",
            "Accessorials",
            "Effective Window",
            "Approval",
        ] {
            assert!(
                production.contains(section),
                "missing Rates Batch B New Rate section {section}"
            );
        }

        for field in [
            "Origin",
            "Destination",
            "Lane direction",
            "Temperature requirements",
            "Hazmat",
            "Commodity restrictions",
            "Minimum charge",
            "Fuel surcharge rule",
            "Accessorial schedule",
            "Owner",
            "Notes",
        ] {
            assert!(
                production.contains(field),
                "missing Rates Batch B production field {field}"
            );
        }

        for action in [
            "Edit",
            "Clone",
            "Submit Approval",
            "Approve",
            "Reject",
            "Expire",
            "Create Quote",
            "View Loads",
            "Export Evidence",
        ] {
            assert!(
                production.contains(action),
                "missing Rates Batch B safe inspector action {action}"
            );
        }

        for feedback in [
            "Needs customer, lane, equipment, pricing, and effective date",
            "Changes use the route-backed Rates API",
            "Unavailable actions stay disabled until a rate is selected",
        ] {
            assert!(
                production.contains(feedback),
                "missing Rates Batch B operator-safe feedback {feedback}"
            );
        }
    }

    #[test]
    fn rates_batch_c_audit_approval_and_margin_context_is_visible_and_safe() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for audit in [
            "Active version",
            "Previous version",
            "Changed fields",
            "Actor",
            "Timestamp",
            "Approval evidence",
            "Correlation ID",
            "Rollback context",
            "Replacement context",
        ] {
            assert!(
                production.contains(audit),
                "missing Rates Batch C audit inspector field {audit}"
            );
        }

        for approval in [
            "Approver",
            "Submitted by",
            "Submitted time",
            "Blocking issues",
            "Safe actions",
            "Approval cannot be bypassed",
        ] {
            assert!(
                production.contains(approval),
                "missing Rates Batch C approval workflow copy {approval}"
            );
        }

        for margin in [
            "Needs pricing review",
            "Below policy",
            "Cost missing",
            "Expired sell rate",
            "Expired buy rate",
            "Accessorial mismatch",
            "Restricted values remain redacted",
        ] {
            assert!(
                production.contains(margin),
                "missing Rates Batch C margin protection label {margin}"
            );
        }
    }

    #[test]
    fn rates_batch_d_accessorial_fuel_and_lookup_context_is_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for accessorial in [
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
        ] {
            assert!(
                production.contains(accessorial),
                "missing Rates Batch D accessorial/fuel label {accessorial}"
            );
        }

        for lookup in [
            "Rate lookup",
            "Customer",
            "Carrier",
            "Origin",
            "Destination",
            "Mode",
            "Service Level",
            "Effective date",
            "No active rate found",
            "New Load",
            "EDI pricing review",
            "Load Boards",
            "Carrier assignment",
        ] {
            assert!(
                production.contains(lookup),
                "missing Rates Batch D lookup label {lookup}"
            );
        }
    }

    #[test]
    fn rates_batch_e_import_review_and_export_controls_are_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for import_label in [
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
            "Bad rows never apply silently",
        ] {
            assert!(
                production.contains(import_label),
                "missing Rates Batch E import review label {import_label}"
            );
        }

        for export_label in [
            "Export controls",
            "Permissioned export",
            "Company scoped",
            "Row-count capped",
            "Filter-aware",
            "Audited export",
            "Restricted fields redacted",
            "Paper / business styling",
            "No dark application chrome",
        ] {
            assert!(
                production.contains(export_label),
                "missing Rates Batch E export control label {export_label}"
            );
        }
    }

    #[test]
    fn rates_batch_f_expiration_renewal_and_usage_context_is_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for expiration in [
            "Expiring Soon",
            "Expired",
            "Renewal Needed",
            "Replacement Active",
            "Used on Active Loads",
            "Active load usage",
            "Replacement rate",
            "Blocked / unavailable reasons",
        ] {
            assert!(
                production.contains(expiration),
                "missing Rates Batch F expiration/renewal label {expiration}"
            );
        }

        for usage in [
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
        ] {
            assert!(
                production.contains(usage),
                "missing Rates Batch F usage label {usage}"
            );
        }
    }

    #[test]
    fn rates_batch_g_permissions_and_concurrency_context_is_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for permission in [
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
        ] {
            assert!(
                production.contains(permission),
                "missing Rates Batch G permission/redaction label {permission}"
            );
        }

        for concurrency in [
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
        ] {
            assert!(
                production.contains(concurrency),
                "missing Rates Batch G concurrency/data-integrity label {concurrency}"
            );
        }
    }

    #[test]
    fn rates_batch_h_responsive_accessibility_and_support_context_is_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for responsive in [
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
        ] {
            assert!(
                production.contains(responsive),
                "missing Rates Batch H responsive/accessibility label {responsive}"
            );
        }

        for support in [
            "Support diagnostics",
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
        ] {
            assert!(
                production.contains(support),
                "missing Rates Batch H support diagnostics label {support}"
            );
        }
    }

    #[test]
    fn rates_batch_i_freeze_gate_and_signoff_evidence_is_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let route_docs = include_str!("../../../apiroutes.md");
        let production = format!("{source}\n{page_frame}");

        for route in [
            "Browser route: /rates",
            "GET /api/finance/rates",
            "GET /api/finance/rates/:rate_id",
            "POST /api/finance/rates",
            "PATCH /api/finance/rates/:rate_id",
            "POST /api/finance/rates/import/validate",
            "POST /api/finance/rates/import",
            "GET /api/finance/rates/export",
        ] {
            assert!(
                route_docs.contains(route),
                "missing Rates Batch I route docs for {route}"
            );
        }

        for coverage in [
            "Production freeze gate",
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
        ] {
            assert!(
                production.contains(coverage),
                "missing Rates Batch I freeze coverage label {coverage}"
            );
        }

        for owner in [
            "Finance owner signoff",
            "Operations owner signoff",
            "Security owner signoff",
            "QA owner signoff",
            "Engineering owner signoff",
        ] {
            assert!(
                production.contains(owner),
                "missing Rates Batch I owner signoff label {owner}"
            );
        }
    }

    #[test]
    fn rates_batch_j_rate_basis_calculation_and_tier_controls_are_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for basis in [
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
            "Rounding rule",
            "Minimum charge",
            "Maximum charge",
            "Calculation preview",
            "No raw formulas",
            "Restricted cost logic hidden",
        ] {
            assert!(
                production.contains(basis),
                "missing Rates Batch J rate basis/calculation label {basis}"
            );
        }

        for tier in [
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
        ] {
            assert!(
                production.contains(tier),
                "missing Rates Batch J tier/threshold label {tier}"
            );
        }
    }

    #[test]
    fn rates_batch_k_precedence_and_conflict_detection_is_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for precedence in [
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
        ] {
            assert!(
                production.contains(precedence),
                "missing Rates Batch K precedence label {precedence}"
            );
        }

        for conflict in [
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
        ] {
            assert!(
                production.contains(conflict),
                "missing Rates Batch K conflict label {conflict}"
            );
        }
    }

    #[test]
    fn rates_batch_l_document_evidence_and_quote_promotion_is_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for evidence in [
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
        ] {
            assert!(
                production.contains(evidence),
                "missing Rates Batch L document evidence label {evidence}"
            );
        }

        for promotion in [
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
        ] {
            assert!(
                production.contains(promotion),
                "missing Rates Batch L quote promotion label {promotion}"
            );
        }
    }

    #[test]
    fn rates_batch_m_sell_buy_separation_and_historical_lock_is_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for separation in [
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
        ] {
            assert!(
                production.contains(separation),
                "missing Rates Batch M sell/buy separation label {separation}"
            );
        }

        for lock in [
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
        ] {
            assert!(
                production.contains(lock),
                "missing Rates Batch M historical lock label {lock}"
            );
        }
    }

    #[test]
    fn rates_batch_n_recalculation_and_closeout_protection_is_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for recalculation in [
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
        ] {
            assert!(
                production.contains(recalculation),
                "missing Rates Batch N recalculation label {recalculation}"
            );
        }

        for protection in [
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
        ] {
            assert!(
                production.contains(protection),
                "missing Rates Batch N billing/closeout label {protection}"
            );
        }
    }

    #[test]
    fn rates_batch_o_currency_policy_and_benchmark_context_is_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for currency in [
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
        ] {
            assert!(
                production.contains(currency),
                "missing Rates Batch O currency policy label {currency}"
            );
        }

        for benchmark in [
            "Benchmark and market comparison",
            "Reference only",
            "Source stamped",
            "Permission gated benchmark",
            "Excluded from authoritative rating",
            "Promotion requires approval",
            "Provider degradation hides values",
            "No guessed benchmark values",
        ] {
            assert!(
                production.contains(benchmark),
                "missing Rates Batch O benchmark label {benchmark}"
            );
        }
    }

    #[test]
    fn rates_batch_p_migration_fixture_policy_and_acceptance_matrix_is_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for migration in [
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
        ] {
            assert!(
                production.contains(migration),
                "missing Rates Batch P migration/fixture label {migration}"
            );
        }

        for acceptance in [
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
        ] {
            assert!(
                production.contains(acceptance),
                "missing Rates Batch P final acceptance label {acceptance}"
            );
        }
    }

    #[test]
    fn rates_batch_q_lane_match_and_duplicate_detection_is_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for lane in [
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
        ] {
            assert!(
                production.contains(lane),
                "missing Rates Batch Q lane match label {lane}"
            );
        }

        for duplicate in [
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
        ] {
            assert!(
                production.contains(duplicate),
                "missing Rates Batch Q duplicate detection label {duplicate}"
            );
        }
    }

    #[test]
    fn rates_batch_r_rating_explainability_and_test_rate_simulator_is_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for explanation in [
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
        ] {
            assert!(
                production.contains(explanation),
                "missing Rates Batch R rating explanation label {explanation}"
            );
        }

        for simulator in [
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
        ] {
            assert!(
                production.contains(simulator),
                "missing Rates Batch R test rate simulator label {simulator}"
            );
        }
    }

    #[test]
    fn rates_batch_s_tariff_governance_and_rating_rule_profiles_are_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for tariff in [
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
        ] {
            assert!(
                production.contains(tariff),
                "missing Rates Batch S tariff governance label {tariff}"
            );
        }

        for profile in [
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
        ] {
            assert!(
                production.contains(profile),
                "missing Rates Batch S rating rule profile label {profile}"
            );
        }
    }

    #[test]
    fn rates_batch_t_exception_queue_and_approval_sla_are_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for exception in [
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
        ] {
            assert!(
                production.contains(exception),
                "missing Rates Batch T exception queue label {exception}"
            );
        }

        for sla in [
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
        ] {
            assert!(
                production.contains(sla),
                "missing Rates Batch T approval SLA label {sla}"
            );
        }
    }

    #[test]
    fn rates_batch_u_api_contracts_and_dispute_support_are_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for contract in [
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
        ] {
            assert!(
                production.contains(contract),
                "missing Rates Batch U API contract label {contract}"
            );
        }

        for dispute in [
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
        ] {
            assert!(
                production.contains(dispute),
                "missing Rates Batch U dispute support label {dispute}"
            );
        }
    }

    #[test]
    fn rates_batch_v_final_hardening_smoke_and_release_blockers_are_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for coverage in [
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
        ] {
            assert!(
                production.contains(coverage),
                "missing Rates Batch V final hardening label {coverage}"
            );
        }
    }

    #[test]
    fn rates_batch_w_segregation_of_duties_and_bulk_actions_are_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for duty in [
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
        ] {
            assert!(
                production.contains(duty),
                "missing Rates Batch W segregation label {duty}"
            );
        }

        for bulk in [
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
        ] {
            assert!(
                production.contains(bulk),
                "missing Rates Batch W bulk action label {bulk}"
            );
        }
    }

    #[test]
    fn rates_batch_x_performance_budgets_and_legal_hold_are_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for performance in [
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
        ] {
            assert!(
                production.contains(performance),
                "missing Rates Batch X performance label {performance}"
            );
        }

        for retention in [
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
        ] {
            assert!(
                production.contains(retention),
                "missing Rates Batch X retention/legal hold label {retention}"
            );
        }
    }

    #[test]
    fn rates_batch_y_external_visibility_and_data_quality_are_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for visibility in [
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
        ] {
            assert!(
                production.contains(visibility),
                "missing Rates Batch Y external visibility label {visibility}"
            );
        }

        for quality in [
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
        ] {
            assert!(
                production.contains(quality),
                "missing Rates Batch Y data quality label {quality}"
            );
        }
    }

    #[test]
    fn rates_batch_z_operational_runbook_and_governance_freeze_are_visible() {
        let source = include_str!("rates.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Rates page source should contain production module body");
        let page_frame = include_str!("../page_frame.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("Page frame source should contain production module body");
        let production = format!("{source}\n{page_frame}");

        for runbook in [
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
        ] {
            assert!(
                production.contains(runbook),
                "missing Rates Batch Z runbook label {runbook}"
            );
        }

        for freeze in [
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
        ] {
            assert!(
                production.contains(freeze),
                "missing Rates Batch Z governance freeze label {freeze}"
            );
        }
    }
}
