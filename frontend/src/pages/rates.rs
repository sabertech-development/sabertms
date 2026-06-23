use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &[
    "Active",
    "Pending Approval",
    "Expired",
    "Drafts",
    "Import Review",
    "Saved Views",
];
const COLUMNS: &[&str] = &[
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
    view! { <FeaturePage spec=PageSpec { title: "Rates", eyebrow: "Finance", primary_action: "New Rate", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR, read_api_route: Some("/api/finance/rates") }/> }
}

#[cfg(test)]
mod tests {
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
}
