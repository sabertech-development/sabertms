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
const STARTER_PLACE_AUTOCOMPLETE_ROUTE: &str = "/api/places/autocomplete";
const STARTER_PLACE_AUTOCOMPLETE_LIMIT: usize = 5;
const STARTER_PICKUP_DATALIST_ID: &str = "starter-pickup-place-options";
const STARTER_DROPOFF_DATALIST_ID: &str = "starter-dropoff-place-options";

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
    Docs,
    Review,
}

impl StarterTmsSection {
    fn id(self) -> &'static str {
        match self {
            Self::BuildLoad => "build-load",
            Self::Route => "route",
            Self::Freight => "freight",
            Self::Docs => "docs",
            Self::Review => "review",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StarterAutocompleteKind {
    None,
    Place,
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
    autocomplete_kind: StarterAutocompleteKind,
    lookup_route: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StarterSectionCard {
    section: StarterTmsSection,
    label: &'static str,
    detail: &'static str,
    source_feature_id: &'static str,
    customer_route: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct StarterPlaceSuggestion {
    #[serde(default)]
    place_id: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    main_text: String,
    #[serde(default)]
    secondary_text: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
struct StarterPlaceAutocompleteResponse {
    #[serde(default)]
    suggestions: Vec<StarterPlaceSuggestion>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StarterMileageStatus {
    label: &'static str,
    detail: &'static str,
    ready_for_estimate: bool,
    uses_fake_mileage: bool,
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
            section: StarterTmsSection::Docs,
            label: "Docs",
            summary: "Required paperwork",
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
            autocomplete_kind: StarterAutocompleteKind::None,
            lookup_route: None,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::BuildLoad,
            id: "load_reference",
            label: "Reference",
            input_type: "text",
            placeholder: "PO, BOL, or load reference",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::None,
            lookup_route: None,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Route,
            id: "pickup_location",
            label: "Pickup",
            input_type: "text",
            placeholder: "City, state, or facility",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::Place,
            lookup_route: Some(STARTER_PLACE_AUTOCOMPLETE_ROUTE),
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Route,
            id: "pickup_date",
            label: "Pickup date",
            input_type: "date",
            placeholder: "",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::None,
            lookup_route: None,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Route,
            id: "dropoff_location",
            label: "Drop-off",
            input_type: "text",
            placeholder: "City, state, or facility",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::Place,
            lookup_route: Some(STARTER_PLACE_AUTOCOMPLETE_ROUTE),
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Route,
            id: "delivery_date",
            label: "Delivery date",
            input_type: "date",
            placeholder: "",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::None,
            lookup_route: None,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Freight,
            id: "equipment",
            label: "Equipment",
            input_type: "text",
            placeholder: "Van, reefer, flatbed",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::None,
            lookup_route: None,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Freight,
            id: "commodity",
            label: "Commodity",
            input_type: "text",
            placeholder: "What is moving",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::None,
            lookup_route: None,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Freight,
            id: "weight",
            label: "Weight",
            input_type: "text",
            placeholder: "Total weight",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::None,
            lookup_route: None,
        },
        StarterBuildLoadField {
            section: StarterTmsSection::Docs,
            id: "required_docs",
            label: "Required docs",
            input_type: "text",
            placeholder: "BOL, rate con, POD",
            customer_route: TMS_CUSTOMER_ROUTE,
            autocomplete_kind: StarterAutocompleteKind::None,
            lookup_route: None,
        },
    ]
}

fn starter_section_heading(section: StarterTmsSection) -> &'static str {
    match section {
        StarterTmsSection::BuildLoad => STARTER_BUILD_LOAD_TITLE,
        StarterTmsSection::Route => "Route",
        StarterTmsSection::Freight => "Freight",
        StarterTmsSection::Docs => "Docs",
        StarterTmsSection::Review => "Review Draft",
    }
}

fn starter_section_summary(section: StarterTmsSection) -> &'static str {
    match section {
        StarterTmsSection::BuildLoad => TMS_SHELL_READY_MESSAGE,
        StarterTmsSection::Route => "Add pickup and drop-off details with place lookup.",
        StarterTmsSection::Freight => "Capture the equipment and freight basics.",
        StarterTmsSection::Docs => "Name the paperwork this load needs.",
        StarterTmsSection::Review => "Check the draft before the load workspace is enabled.",
    }
}

fn starter_section_cards(section: StarterTmsSection) -> Vec<StarterSectionCard> {
    let source = starter_tms_feature_library_source();
    let card = |label, detail| StarterSectionCard {
        section,
        label,
        detail,
        source_feature_id: source.id,
        customer_route: TMS_CUSTOMER_ROUTE,
    };

    match section {
        StarterTmsSection::BuildLoad => vec![
            card("Customer", "Who this shipment belongs to."),
            card("Reference", "PO, BOL, or load reference."),
            card("Starter draft", "Customer-safe load intake only."),
        ],
        StarterTmsSection::Route => vec![
            card("Pickup autocomplete", "Type two characters to find a place."),
            card("Drop-off autocomplete", "Use the same lookup for destination."),
            card("Mileage readiness", "Prepare selected locations for miles."),
        ],
        StarterTmsSection::Freight => vec![
            card("Equipment", "Capture the trailer need."),
            card("Cargo", "Record commodity and weight."),
        ],
        StarterTmsSection::Docs => vec![
            card("Required docs", "List paperwork before review."),
            card("Draft only", "No production load is created here."),
        ],
        StarterTmsSection::Review => vec![card(
            "Final check",
            "Confirm basics before load creation is connected.",
        )],
    }
}

fn starter_place_autocomplete_route(query: &str) -> Option<String> {
    let query = query.trim();
    if query.chars().count() < 2 {
        return None;
    }
    Some(format!(
        "{STARTER_PLACE_AUTOCOMPLETE_ROUTE}?input={}&limit={STARTER_PLACE_AUTOCOMPLETE_LIMIT}",
        urlencoding::encode(query)
    ))
}

fn starter_place_suggestion_label(suggestion: &StarterPlaceSuggestion) -> String {
    let main = suggestion.main_text.trim();
    let secondary = suggestion.secondary_text.trim();

    if !main.is_empty() && !secondary.is_empty() {
        format!("{main} - {secondary}")
    } else if !main.is_empty() {
        main.to_string()
    } else {
        suggestion.description.trim().to_string()
    }
}

fn fetch_starter_place_suggestions(
    query: String,
    suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
) {
    spawn_local(async move {
        let Some(route) = starter_place_autocomplete_route(&query) else {
            suggestions.set(Vec::new());
            return;
        };
        let Ok(response) = Request::get(&route).send().await else {
            suggestions.set(Vec::new());
            return;
        };
        if !response.ok() {
            suggestions.set(Vec::new());
            return;
        }
        let Ok(body) = response.json::<StarterPlaceAutocompleteResponse>().await else {
            suggestions.set(Vec::new());
            return;
        };
        suggestions.set(body.suggestions);
    });
}

fn starter_mileage_status(pickup: &str, dropoff: &str) -> StarterMileageStatus {
    if pickup.trim().is_empty() || dropoff.trim().is_empty() {
        StarterMileageStatus {
            label: "Mileage pending",
            detail: "Choose pickup and drop-off to prepare mileage.",
            ready_for_estimate: false,
            uses_fake_mileage: false,
        }
    } else {
        StarterMileageStatus {
            label: "Ready for mileage estimate",
            detail: "Selected pickup and drop-off are ready for mileage estimation when the distance service is connected.",
            ready_for_estimate: true,
            uses_fake_mileage: false,
        }
    }
}

fn starter_fields_for_section(section: StarterTmsSection) -> Vec<StarterBuildLoadField> {
    starter_build_load_fields()
        .into_iter()
        .filter(|field| field.section == section)
        .collect()
}

fn starter_place_datalist_view(
    datalist_id: &'static str,
    suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
) -> View {
    view! {
        <datalist id=datalist_id>
            {move || suggestions
                .get()
                .into_iter()
                .filter(|suggestion| !suggestion.description.trim().is_empty())
                .map(|suggestion| {
                    let label = starter_place_suggestion_label(&suggestion);
                    view! {
                        <option value=suggestion.description>{label}</option>
                    }
                })
                .collect_view()}
        </datalist>
    }
    .into_view()
}

fn starter_field_view(
    field: StarterBuildLoadField,
    pickup_query: RwSignal<String>,
    dropoff_query: RwSignal<String>,
    pickup_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    dropoff_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
) -> View {
    match field.autocomplete_kind {
        StarterAutocompleteKind::Place if field.id == "pickup_location" => view! {
            <label class="starter-field" for=field.id>
                <span>{field.label}</span>
                <input
                    id=field.id
                    name=field.id
                    type=field.input_type
                    placeholder=field.placeholder
                    autocomplete="off"
                    list=STARTER_PICKUP_DATALIST_ID
                    prop:value=move || pickup_query.get()
                    on:input=move |event| {
                        let value = event_target_value(&event);
                        pickup_query.set(value.clone());
                        fetch_starter_place_suggestions(value, pickup_suggestions);
                    }
                />
                {starter_place_datalist_view(STARTER_PICKUP_DATALIST_ID, pickup_suggestions)}
            </label>
        }
        .into_view(),
        StarterAutocompleteKind::Place if field.id == "dropoff_location" => view! {
            <label class="starter-field" for=field.id>
                <span>{field.label}</span>
                <input
                    id=field.id
                    name=field.id
                    type=field.input_type
                    placeholder=field.placeholder
                    autocomplete="off"
                    list=STARTER_DROPOFF_DATALIST_ID
                    prop:value=move || dropoff_query.get()
                    on:input=move |event| {
                        let value = event_target_value(&event);
                        dropoff_query.set(value.clone());
                        fetch_starter_place_suggestions(value, dropoff_suggestions);
                    }
                />
                {starter_place_datalist_view(STARTER_DROPOFF_DATALIST_ID, dropoff_suggestions)}
            </label>
        }
        .into_view(),
        _ => view! {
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
        .into_view(),
    }
}

fn starter_mileage_card_view(
    pickup_query: RwSignal<String>,
    dropoff_query: RwSignal<String>,
) -> View {
    view! {
        <div
            class="starter-mileage-card"
            data-ready=move || {
                starter_mileage_status(&pickup_query.get(), &dropoff_query.get())
                    .ready_for_estimate
                    .to_string()
            }
        >
            <div>
                <span>"Mileage"</span>
                <strong>{move || starter_mileage_status(&pickup_query.get(), &dropoff_query.get()).label}</strong>
            </div>
            <p>{move || starter_mileage_status(&pickup_query.get(), &dropoff_query.get()).detail}</p>
        </div>
    }
    .into_view()
}

fn starter_section_view(
    section: StarterTmsSection,
    pickup_query: RwSignal<String>,
    dropoff_query: RwSignal<String>,
    pickup_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
    dropoff_suggestions: RwSignal<Vec<StarterPlaceSuggestion>>,
) -> View {
    let fields = starter_fields_for_section(section);
    let cards = starter_section_cards(section);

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
                <div class="starter-section-card-grid">
                    {cards
                        .into_iter()
                        .map(|card| {
                            view! {
                                <div
                                    class="starter-section-card"
                                    data-section=card.section.id()
                                    data-route=card.customer_route
                                >
                                    <span>{card.label}</span>
                                    <p>{card.detail}</p>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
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
                                .map(|field| starter_field_view(
                                    field,
                                    pickup_query,
                                    dropoff_query,
                                    pickup_suggestions,
                                    dropoff_suggestions,
                                ))
                                .collect_view()}
                        </div>
                        {if section == StarterTmsSection::Route {
                            starter_mileage_card_view(pickup_query, dropoff_query)
                        } else {
                            view! {}.into_view()
                        }}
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
    let pickup_query = create_rw_signal(String::new());
    let dropoff_query = create_rw_signal(String::new());
    let pickup_suggestions = create_rw_signal(Vec::<StarterPlaceSuggestion>::new());
    let dropoff_suggestions = create_rw_signal(Vec::<StarterPlaceSuggestion>::new());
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
                    {move || starter_section_view(
                        active_section.get(),
                        pickup_query,
                        dropoff_query,
                        pickup_suggestions,
                        dropoff_suggestions,
                    )}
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
            vec!["Build Load", "Route", "Freight", "Docs", "Review"]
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
        assert_eq!(StarterTmsSection::Docs.id(), "docs");
        assert_eq!(StarterTmsSection::Review.id(), "review");
    }

    #[test]
    fn starter_new_load_sections_keep_simple_guided_cards() {
        let route_cards = starter_section_cards(StarterTmsSection::Route);
        let card_labels: Vec<_> = route_cards.iter().map(|card| card.label).collect();

        assert_eq!(
            card_labels,
            vec![
                "Pickup autocomplete",
                "Drop-off autocomplete",
                "Mileage readiness"
            ]
        );
        assert!(route_cards
            .iter()
            .all(|card| card.customer_route == TMS_CUSTOMER_ROUTE));
        assert!(route_cards.iter().all(|card| card.source_feature_id == "loads"));
    }

    #[test]
    fn starter_route_fields_use_places_autocomplete_proxy_without_browser_key() {
        let route = starter_place_autocomplete_route(" Dallas yard ").unwrap();

        assert_eq!(
            route,
            "/api/places/autocomplete?input=Dallas%20yard&limit=5"
        );
        assert!(!route.contains("key="));
        assert!(starter_place_autocomplete_route("D").is_none());

        let fields = starter_fields_for_section(StarterTmsSection::Route);
        let pickup = fields
            .iter()
            .find(|field| field.id == "pickup_location")
            .expect("pickup field must be present");
        let dropoff = fields
            .iter()
            .find(|field| field.id == "dropoff_location")
            .expect("drop-off field must be present");

        assert_eq!(pickup.autocomplete_kind, StarterAutocompleteKind::Place);
        assert_eq!(dropoff.autocomplete_kind, StarterAutocompleteKind::Place);
        assert_eq!(pickup.lookup_route, Some(STARTER_PLACE_AUTOCOMPLETE_ROUTE));
        assert_eq!(dropoff.lookup_route, Some(STARTER_PLACE_AUTOCOMPLETE_ROUTE));
    }

    #[test]
    fn starter_mileage_status_waits_for_selected_lane_without_fake_miles() {
        let waiting = starter_mileage_status("", "Austin, TX");

        assert_eq!(waiting.label, "Mileage pending");
        assert!(!waiting.ready_for_estimate);
        assert!(!waiting.uses_fake_mileage);

        let ready = starter_mileage_status("Dallas, TX", "Austin, TX");

        assert_eq!(ready.label, "Ready for mileage estimate");
        assert!(ready.ready_for_estimate);
        assert!(!ready.uses_fake_mileage);
        assert!(ready.detail.contains("pickup and drop-off"));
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
            "dropoff_location",
            "delivery_date",
            "equipment",
            "commodity",
            "weight",
            "required_docs",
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
