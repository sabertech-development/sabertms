use gloo_net::http::Request;
use leptos::*;
use leptos_router::use_navigate;
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

pub const TMS_SHELL_READY_MESSAGE: &str =
    "Saber TMS is ready. Features will be added here as they are enabled.";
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

#[component]
pub fn TmsShellPage() -> impl IntoView {
    let navigate = use_navigate();
    let company = create_rw_signal("Workspace".to_string());
    let account = create_rw_signal("Signed in".to_string());
    let loading = create_rw_signal(true);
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
            <section class="tms-shell-workspace">
                <p>{TMS_SHELL_READY_MESSAGE}</p>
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
        assert_eq!(account_identity(Some(&email_only)), "operator@saber.example");
    }

    #[test]
    fn customer_shell_contract_uses_existing_session_and_logout_routes() {
        let source = include_str!("tms_shell.rs");

        assert!(source.contains(TMS_SHELL_SESSION_ROUTE));
        assert!(source.contains(TMS_SHELL_LOGOUT_ROUTE));
        assert!(source.contains(TMS_SHELL_READY_MESSAGE));
    }

    #[test]
    fn customer_shell_production_source_excludes_feature_heavy_content() {
        let source = include_str!("tms_shell.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);

        for forbidden in [
            "New Load",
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
