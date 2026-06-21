use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &[
    "Company Profile",
    "Business Rules",
    "Numbering",
    "Timezones",
    "Document Defaults",
    "Notifications",
    "Feature Flags",
];
const COLUMNS: &[&str] = &[
    "Setting",
    "Section",
    "Current Value",
    "Validation",
    "Updated",
    "Owner",
];
const INSPECTOR: &[&str] = &[
    "Setting",
    "Change Reason",
    "Unsaved Changes",
    "Reset to Current",
    "Audit Preview",
    "Permissions",
    "Audit",
];
const PRIMARY_ACTION: &str = "Save Changes";
#[allow(dead_code)]
const PHASE5_ROUTE_ALIGNMENT_CLASS: &str = "phase5-finance-admin-route";

#[component]
pub fn SettingsPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Settings", eyebrow: "Admin", primary_action: PRIMARY_ACTION, tabs: TABS, columns: COLUMNS, inspector: INSPECTOR, read_api_route: Some("/api/admin/settings") }/> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_workspace_surfaces_supported_configuration_and_audit_controls() {
        for required in [
            "Company Profile",
            "Business Rules",
            "Numbering",
            "Timezones",
            "Document Defaults",
            "Notifications",
            "Feature Flags",
            "Validation",
            "Unsaved Changes",
            "Reset to Current",
            "Audit Preview",
            "Save Changes",
        ] {
            assert!(
                TABS.contains(&required)
                    || COLUMNS.contains(&required)
                    || INSPECTOR.contains(&required)
                    || PRIMARY_ACTION == required,
                "missing Settings UI control {required}"
            );
        }
    }
}
