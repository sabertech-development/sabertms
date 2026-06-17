use crate::features::{Feature, FEATURES};
use gloo_net::http::Request;
use leptos::*;
use leptos_router::use_navigate;
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

pub const TMS_SHELL_READY_MESSAGE: &str =
    "Start a customer-safe load draft from the starter TMS shell.";
pub const STARTER_BUILD_LOAD_TITLE: &str = "Build Load / New Load";
const TMS_CUSTOMER_ROUTE: &str = "/tms";
const STARTER_BUILD_LOAD_FEATURE_ID: &str = "loads";
const TMS_SHELL_SESSION_ROUTE: &str = "/api/auth/session";
const TMS_SHELL_LOGOUT_ROUTE: &str = "/api/auth/logout";

#[derive(Clone, Debug, Deserialize)]
struct TmsShellSessionResponse {
    authenticated: bool,
    #[serde(default)]
    user: Option<TmsShellUser>,
}

#[derive(Clone, Debug, Deserialize)]
struct TmsShellUser {
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default)]
    company_name: Option<String>,
}

fn trimmed_or_none(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn company_identity(user: Option<&TmsShellUser>) -> String {
    user.and_then(|user| trimmed_or_none(user.company_name.as_deref()))
        .unwrap_or_else(|| "Workspace".to_string())
}

fn account_identity(user: Option<&TmsShellUser>) -> String {
    user.and_then(|user| {
        trimmed_or_none(user.display_name.as_deref())
            .or_else(|| trimmed_or_none(user.email.as_deref()))
    })
    .unwrap_or_else(|| "Signed in".to_string())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterTmsSection {
    BuildLoad,
    Route,
    Freight,
    Review,
}

impl StarterTmsSection {
    fn id(self) -> &'static str {
        match self {
            Self::BuildLoad => "build-load",
            Self::Route => "route",
            Self::Freight => "freight",
            Self::Review => "review",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StarterTmsNavItem {
    section: StarterTmsSection,
    label: &'static str,
    summary: &'static str,
    source_feature_id: &'static str,
    customer_route: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StarterBuildLoadField {
    section: StarterTmsSection,
    id: &'static str,
    label: &'static str,
    input_type: &'static str,
    placeholder: &'static str,
    customer_route: &'static str,
}

fn starter_tms_feature_library_source() -> &'static Feature {
    FEATURES
        .iter()
        .find(|feature| feature.id == STARTER_BUILD_LOAD_FEATURE_ID)
        .expect("starter TMS Build Load must be backed by the Loads Feature Library entry")
}

fn starter_tms_nav_items() -> Vec<StarterTmsNavItem> {
    let source = starter_tms_feature_library_source();

    vec![
        StarterTmsNavItem {
            section: StarterTmsSection::BuildLoad,
            label: "Build Load",
            summary: "Customer and reference",
            source_feature_id: source.id,
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterTmsNavItem {
            section: StarterTmsSection::Route,
            label: "Route",
            summary: "Pickup and delivery",
            source_feature_id: source.id,
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterTmsNavItem {
            section: StarterTmsSection::Freight,
            label: "Freight",
            summary: "Equipment and cargo",
            source_feature_id: source.id,
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterTmsNavItem {
            section: StarterTmsSection::Review,
            label: "Review",
            summary: "Check the draft",
            source_feature_id: source.id,
            customer_route: TMS_CUSTOMER_ROUTE,
        },
    ]
}

fn starter_nav_button_class(active: bool) -> &'static str {
    if active {
        "starter-nav-button starter-nav-button-active"
    } else {
        "starter-nav-button"
    }
}

fn starter_build_load_fields() -> Vec<StarterBuildLoadField> {
    vec![
        StarterBuildLoadField {
            section: StarterTmsSection::BuildLoad,
            id: "customer_name",
            label: "Customer",
            input_type: "text",
            placeholder: "Customer name",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::BuildLoad,
            id: "load_reference",
            label: "Reference",
            input_type: "text",
            placeholder: "PO, BOL, or load reference",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Route,
            id: "pickup_location",
            label: "Pickup",
            input_type: "text",
            placeholder: "City, state, or facility",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Route,
            id: "pickup_date",
            label: "Pickup date",
            input_type: "date",
            placeholder: "",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Route,
            id: "delivery_location",
            label: "Delivery",
            input_type: "text",
            placeholder: "City, state, or facility",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Route,
            id: "delivery_date",
            label: "Delivery date",
            input_type: "date",
            placeholder: "",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Freight,
            id: "equipment",
            label: "Equipment",
            input_type: "text",
            placeholder: "Van, reefer, flatbed",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Freight,
            id: "commodity",
            label: "Commodity",
            input_type: "text",
            placeholder: "What is moving",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Freight,
            id: "weight",
            label: "Weight",
            input_type: "text",
            placeholder: "Total weight",
            customer_route: TMS_CUSTOMER_ROUTE,
        },
    ]
}

fn starter_section_heading(section: StarterTmsSection) -> &'static str {
    match section {
        StarterTmsSection::BuildLoad => STARTER_BUILD_LOAD_TITLE,
        StarterTmsSection::Route => "Route",
        StarterTmsSection::Freight => "Freight",
        StarterTmsSection::Review => "Review Draft",
    }
}

fn starter_section_summary(section: StarterTmsSection) -> &'static str {
    match section {
        StarterTmsSection::BuildLoad => TMS_SHELL_READY_MESSAGE,
        StarterTmsSection::Route => "Add the first pickup and delivery details.",
        StarterTmsSection::Freight => "Capture the equipment and freight basics.",
        StarterTmsSection::Review => "Check the draft before the load workspace is enabled.",
    }
}

fn starter_fields_for_section(section: StarterTmsSection) -> Vec<StarterBuildLoadField> {
    starter_build_load_fields()
        .into_iter()
        .filter(|field| field.section == section)
        .collect()
}

fn starter_section_view(section: StarterTmsSection) -> View {
    let fields = starter_fields_for_section(section);

    view! {
        <div class="starter-build-load-panel">
            <div class="starter-build-load-header">
                <span>"Starter TMS"</span>
                <h1>{starter_section_heading(section)}</h1>
                <p>{starter_section_summary(section)}</p>
            </div>
            <form
                class="starter-build-load-form"
                on:submit=move |event: leptos::ev::SubmitEvent| {
                    event.prevent_default();
                }
            >
                {if fields.is_empty() {
                    view! {
                        <div class="starter-review-card">
                            <div>
                                <span>"Ready"</span>
                                <strong>"Customer, route, and freight basics"</strong>
                            </div>
                            <p>"The draft stays in this starter shell until load creation is connected to the production load workflow."</p>
                        </div>
                    }
                    .into_view()
                } else {
                    view! {
                        <div class="starter-build-load-grid">
                            {fields
                                .into_iter()
                                .map(|field| {
                                    view! {
                                        <label class="starter-field" for=field.id>
                                            <span>{field.label}</span>
                                            <input
                                                id=field.id
                                                name=field.id
                                                type=field.input_type
                                                placeholder=field.placeholder
                                                autocomplete="off"
                                            />
                                        </label>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                    .into_view()
                }}
                <div class="starter-new-load-actions">
                    <button type="submit">"Save draft"</button>
                    <button type="button">"Clear"</button>
                </div>
            </form>
        </div>
    }
    .into_view()
}

#[component]
pub fn TmsShellPage() -> impl IntoView {
    let navigate = use_navigate();
    let company = create_rw_signal("Workspace".to_string());
    let account = create_rw_signal("Signed in".to_string());
    let loading = create_rw_signal(true);
    let active_section = create_rw_signal(StarterTmsSection::BuildLoad);
    let session_navigate = navigate.clone();

    create_effect(move |_| {
        let navigate = session_navigate.clone();
        spawn_local(async move {
            let Ok(response) = Request::get(TMS_SHELL_SESSION_ROUTE).send().await else {
                loading.set(false);
                return;
            };
            if !response.ok() {
                loading.set(false);
                return;
            }
            let Ok(session) = response.json::<TmsShellSessionResponse>().await else {
                loading.set(false);
                return;
            };
            if !session.authenticated {
                navigate("/login", Default::default());
                return;
            }

            let user = session.user.as_ref();
            company.set(company_identity(user));
            account.set(account_identity(user));
            loading.set(false);
        });
    });

    let sign_out = move |_| {
        let navigate = navigate.clone();
        spawn_local(async move {
            let _ = Request::post(TMS_SHELL_LOGOUT_ROUTE).send().await;
            navigate("/login", Default::default());
        });
    };

    view! {
        <main class="tms-shell-page" aria-label="Saber TMS">
            <header class="tms-shell-topbar">
                <div>
                    <span>"SABER TMS"</span>
                    <strong>{move || company.get()}</strong>
                </div>
                <div class="tms-shell-account">
                    <span>{move || if loading.get() { "Opening".to_string() } else { account.get() }}</span>
                    <button type="button" on:click=sign_out>"Sign out"</button>
                </div>
            </header>
            <section class="tms-shell-workspace starter-tms-workspace">
                <aside class="starter-tms-rail" aria-label="Build load workflow">
                    {starter_tms_nav_items()
                        .into_iter()
                        .map(|item| {
                            let section = item.section;
                            view! {
                                <button
                                    type="button"
                                    class=move || starter_nav_button_class(active_section.get() == section)
                                    aria-pressed=move || (active_section.get() == section).to_string()
                                    data-section=section.id()
                                    on:click=move |_| active_section.set(section)
                                >
                                    <strong>{item.label}</strong>
                                    <span>{item.summary}</span>
                                </button>
                            }
                        })
                        .collect_view()}
                </aside>
                <section class="starter-tms-panel" aria-live="polite">
                    {move || starter_section_view(active_section.get())}
                </section>
            </section>
        </main>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_uses_session_company_and_account_with_safe_fallbacks() {
        let user = TmsShellUser {
            email: Some("operator@saber.example".to_string()),
            display_name: Some(" Operator One ".to_string()),
            company_name: Some(" Saber Logistics ".to_string()),
        };

        assert_eq!(company_identity(Some(&user)), "Saber Logistics");
        assert_eq!(account_identity(Some(&user)), "Operator One");
        assert_eq!(company_identity(None), "Workspace");
        assert_eq!(account_identity(None), "Signed in");

        let email_only = TmsShellUser {
            email: Some("operator@saber.example".to_string()),
            display_name: Some(" ".to_string()),
            company_name: Some(" ".to_string()),
        };
        assert_eq!(company_identity(Some(&email_only)), "Workspace");
        assert_eq!(
            account_identity(Some(&email_only)),
            "operator@saber.example"
        );
    }

    #[test]
    fn customer_shell_contract_uses_existing_session_and_logout_routes() {
        let source = include_str!("tms_shell.rs");

        assert!(source.contains(TMS_SHELL_SESSION_ROUTE));
        assert!(source.contains(TMS_SHELL_LOGOUT_ROUTE));
        assert!(source.contains(TMS_SHELL_READY_MESSAGE));
    }

    #[test]
    fn starter_build_load_workflow_is_sourced_from_feature_library() {
        let source_feature = starter_tms_feature_library_source();
        let nav_items = starter_tms_nav_items();

        assert_eq!(source_feature.id, "loads");
        assert_eq!(source_feature.label, "Loads");
        assert_eq!(source_feature.browser_route, "/loads");
        assert_eq!(source_feature.read_api_route, Some("/api/loadboard/loads"));
        assert_eq!(
            nav_items.iter().map(|item| item.label).collect::<Vec<_>>(),
            vec!["Build Load", "Route", "Freight", "Review"]
        );
        assert!(nav_items
            .iter()
            .all(|item| item.source_feature_id == source_feature.id));
        assert!(nav_items.iter().all(|item| item.customer_route == "/tms"));
        assert!(nav_items
            .iter()
            .all(|item| item.customer_route != source_feature.browser_route));
    }

    #[test]
    fn starter_build_load_rail_buttons_have_active_light_state() {
        assert_eq!(starter_nav_button_class(false), "starter-nav-button");
        assert_eq!(
            starter_nav_button_class(true),
            "starter-nav-button starter-nav-button-active"
        );
        assert_eq!(StarterTmsSection::BuildLoad.id(), "build-load");
        assert_eq!(StarterTmsSection::Review.id(), "review");
    }

    #[test]
    fn starter_build_load_fields_are_plain_customer_draft_inputs() {
        let fields = starter_build_load_fields();
        let field_ids: Vec<_> = fields.iter().map(|field| field.id).collect();

        for required in [
            "customer_name",
            "load_reference",
            "pickup_location",
            "pickup_date",
            "delivery_location",
            "delivery_date",
            "equipment",
            "commodity",
            "weight",
        ] {
            assert!(
                field_ids.contains(&required),
                "starter Build Load field missing {required}"
            );
        }

        assert!(fields.iter().all(|field| field.input_type != "hidden"));
        assert!(fields.iter().all(|field| field.customer_route == "/tms"));
    }

    #[test]
    fn customer_shell_production_source_excludes_feature_heavy_content() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);

        for forbidden in [
            "Load Boards",
            "Tracking",
            "LTL Orders",
            "EDI",
            "Documents",
            "Customers",
            "Carriers",
            "Assets",
            "Rates",
            "Accounting",
            "Factoring",
            "Carrier Payments",
            "IFTA",
            "Integrations",
            "Compliance",
            "Audit",
            "Search Quality",
            "sabertech.admin.access",
        ] {
            assert!(
                !production_source.contains(forbidden),
                "clean customer shell must not expose {forbidden}"
            );
        }
        assert!(!TMS_SHELL_READY_MESSAGE.contains("/api/"));
    }
}
