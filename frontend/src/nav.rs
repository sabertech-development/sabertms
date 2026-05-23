use crate::features::{FeatureGroup, FEATURES};
use leptos::*;
use leptos_router::*;

const GROUPS: [FeatureGroup; 5] = [
    FeatureGroup::Operations,
    FeatureGroup::Network,
    FeatureGroup::Finance,
    FeatureGroup::Admin,
    FeatureGroup::Support,
];

fn group_label(group: FeatureGroup) -> &'static str {
    match group {
        FeatureGroup::Operations => "Operations",
        FeatureGroup::Network => "Network",
        FeatureGroup::Finance => "Finance",
        FeatureGroup::Admin => "Admin",
        FeatureGroup::Support => "Support",
    }
}

fn module_code(label: &str) -> &'static str {
    match label {
        "Search" => "SE",
        "Dashboard" => "DB",
        "Loads" => "LD",
        "Tasks" => "TK",
        "Load Boards" => "LB",
        "Tracking" => "TR",
        "LTL Orders" => "LT",
        "EDI / Tenders" => "ED",
        "Documents" => "DO",
        "Doc Templates" => "DT",
        "Customers" => "CU",
        "Shippers" => "SH",
        "Assets" => "AS",
        "Carriers" => "CA",
        "Locations" => "LO",
        "Rates" => "RA",
        "Reporting" => "RP",
        "Accounting" => "AR",
        "Factoring" => "FA",
        "Carrier Payments" => "CP",
        "IFTA" => "IF",
        "Fuel" => "FU",
        "Settings" => "ST",
        "Integrations" => "IN",
        "Compliance" => "CO",
        "Audit" => "AU",
        "Help" => "HE",
        "Messages" => "MS",
        "Contact Log" => "CL",
        _ => "--",
    }
}

fn has_badge(label: &str) -> bool {
    matches!(
        label,
        "Tasks" | "Documents" | "Messages" | "Compliance" | "Audit"
    )
}

#[component]
pub fn SideNav() -> impl IntoView {
    view! {
        <aside class="side-nav">
            <div class="brand">
                <div class="brand-mark">"ST"</div>
                <div>
                    <strong>"Workspace"</strong>
                    <span><i></i>"Operations"</span>
                </div>
            </div>
            {GROUPS.into_iter().map(|group| view! {
                <section class="nav-group">
                    <div class="nav-group-heading">
                        <p>{group_label(group)}</p>
                    </div>
                    {FEATURES.iter().filter(move |feature| feature.group == group).map(|feature| view! {
                        <A href=feature.path active_class="active">
                            <span class="module-code">{module_code(feature.label)}</span>
                            <span class="nav-label">{feature.label}</span>
                            {has_badge(feature.label).then(|| view! { <span class="nav-badge">"0"</span> })}
                        </A>
                    }).collect_view()}
                </section>
            }).collect_view()}
        </aside>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_labels_are_concise() {
        assert_eq!(group_label(FeatureGroup::Operations), "Operations");
        assert_eq!(group_label(FeatureGroup::Finance), "Finance");
    }

    #[test]
    fn module_codes_are_short() {
        assert_eq!(module_code("Loads"), "LD");
        assert_eq!(module_code("Accounting"), "AR");
        assert_eq!(module_code("Contact Log"), "CL");
    }

    #[test]
    fn badges_are_reserved_for_count_driven_modules() {
        assert!(has_badge("Tasks"));
        assert!(has_badge("Messages"));
        assert!(!has_badge("Loads"));
    }
}
