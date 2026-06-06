use crate::features::{visible_features_for_group, FeatureGroup};
use gloo_net::http::Request;
use leptos::*;
use leptos_router::*;
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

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
        "Command Center" => "OC",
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
        "Search Quality" => "SQ",
        "Saber Admin" => "SA",
        "Help" => "HE",
        "Messages" => "MS",
        "Contact Log" => "CL",
        _ => "--",
    }
}

fn has_badge(label: &str) -> bool {
    matches!(
        label,
        "Command Center" | "Tasks" | "Documents" | "Messages" | "Compliance" | "Audit"
    )
}

fn rail_company_label(company_name: Option<&str>) -> String {
    company_name
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Workspace")
        .to_string()
}

#[derive(Clone, Debug, Deserialize)]
struct SessionResponse {
    authenticated: bool,
    user: Option<SessionUser>,
}

#[derive(Clone, Debug, Deserialize)]
struct SessionUser {
    company_name: Option<String>,
    #[serde(default)]
    permissions: Vec<String>,
}

#[component]
pub fn SideNav() -> impl IntoView {
    let company_name = create_rw_signal(None::<String>);
    let permissions = create_rw_signal(Vec::<String>::new());

    create_effect(move |_| {
        spawn_local(async move {
            let Ok(response) = Request::get("/api/auth/session").send().await else {
                return;
            };
            if !response.ok() {
                return;
            }
            let Ok(session) = response.json::<SessionResponse>().await else {
                return;
            };
            if session.authenticated {
                if let Some(user) = session.user {
                    company_name.set(user.company_name);
                    permissions.set(user.permissions);
                }
            }
        });
    });

    view! {
        <aside class="side-nav">
            <div class="brand">
                <div class="brand-mark">"ST"</div>
                <div>
                    <strong>{move || rail_company_label(company_name.get().as_deref())}</strong>
                    <span><i></i>"Operations"</span>
                </div>
            </div>
            {GROUPS.into_iter().map(|group| view! {
                <section class="nav-group">
                    <div class="nav-group-heading">
                        <p>{group_label(group)}</p>
                    </div>
                    {move || visible_features_for_group(group, &permissions.get()).into_iter().map(|feature| view! {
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
        assert_eq!(module_code("Command Center"), "OC");
        assert_eq!(module_code("Accounting"), "AR");
        assert_eq!(module_code("Contact Log"), "CL");
        assert_eq!(module_code("Search Quality"), "SQ");
        assert_eq!(module_code("Saber Admin"), "SA");
    }

    #[test]
    fn badges_are_reserved_for_count_driven_modules() {
        assert!(has_badge("Tasks"));
        assert!(has_badge("Messages"));
        assert!(!has_badge("Loads"));
    }

    #[test]
    fn company_label_uses_session_company_with_workspace_fallback() {
        assert_eq!(
            rail_company_label(Some(" Saber Logistics ")),
            "Saber Logistics"
        );
        assert_eq!(rail_company_label(Some("")), "Workspace");
        assert_eq!(rail_company_label(None), "Workspace");
    }
}
