use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &[
    "Health",
    "STLoads",
    "EDI",
    "Email",
    "Documents",
    "Tracking",
    "Accounting",
    "Factoring",
    "Events",
];
const COLUMNS: &[&str] = &[
    "Integration",
    "Provider",
    "Status",
    "Credential",
    "Last Test",
    "Owner",
];
const INSPECTOR: &[&str] = &[
    "Integration",
    "Health",
    "Redacted Credentials",
    "Configuration",
    "Test Connection",
    "Rotate Secret",
    "Event Log",
    "Degraded State",
    "Next Actions",
    "Audit",
];
const PRIMARY_ACTION: &str = "Test Connection";
#[allow(dead_code)]
const PHASE5_ROUTE_ALIGNMENT_CLASS: &str = "phase5-finance-admin-route";

#[component]
pub fn IntegrationsPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Integrations", eyebrow: "Admin", primary_action: PRIMARY_ACTION, tabs: TABS, columns: COLUMNS, inspector: INSPECTOR, read_api_route: Some("/api/admin/integrations") }/> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integrations_workspace_surfaces_health_secret_rotation_and_events() {
        for required in [
            "Health",
            "STLoads",
            "EDI",
            "Email",
            "Documents",
            "Tracking",
            "Accounting",
            "Factoring",
            "Redacted Credentials",
            "Test Connection",
            "Rotate Secret",
            "Event Log",
            "Degraded State",
            "Next Actions",
        ] {
            assert!(
                TABS.contains(&required)
                    || COLUMNS.contains(&required)
                    || INSPECTOR.contains(&required)
                    || PRIMARY_ACTION == required,
                "missing Integrations UI control {required}"
            );
        }
    }
}
