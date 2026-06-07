use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_location, use_navigate};
use serde::Serialize;
use wasm_bindgen_futures::spawn_local;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AuthMode {
    Login,
    Signup,
    SaberAdmin,
}

fn auth_mode_from_path(path: &str) -> AuthMode {
    let path = path.split('?').next().unwrap_or(path);
    match path {
        "/signup" => AuthMode::Signup,
        "/saber-admin/login" => AuthMode::SaberAdmin,
        _ => AuthMode::Login,
    }
}

fn post_auth_destination(mode: AuthMode) -> &'static str {
    match mode {
        AuthMode::SaberAdmin => "/saber-admin",
        AuthMode::Login | AuthMode::Signup => "/dashboard",
    }
}

fn signup_privacy_policy_version() -> &'static str {
    "2026-06"
}

fn auth_access_links(mode: AuthMode) -> Vec<(&'static str, &'static str, bool)> {
    vec![
        ("Sign in", "/login", mode == AuthMode::Login),
        ("Start trial", "/signup", mode == AuthMode::Signup),
        (
            "Saber Tech Admin",
            "/saber-admin/login",
            mode == AuthMode::SaberAdmin,
        ),
    ]
}

fn auth_eyebrow(mode: AuthMode) -> &'static str {
    match mode {
        AuthMode::Signup => "7 day free trial",
        AuthMode::SaberAdmin => "Saber Tech access",
        AuthMode::Login => "Secure access",
    }
}

fn auth_heading(mode: AuthMode) -> &'static str {
    match mode {
        AuthMode::Signup => "Create account",
        AuthMode::SaberAdmin => "Admin sign in",
        AuthMode::Login => "Sign in",
    }
}

fn auth_email_label(mode: AuthMode) -> &'static str {
    match mode {
        AuthMode::Signup => "Work email",
        AuthMode::SaberAdmin => "Saber Tech email or username",
        AuthMode::Login => "Email or username",
    }
}

fn auth_submit_label(mode: AuthMode, loading: bool) -> &'static str {
    if loading {
        return "Working";
    }

    match mode {
        AuthMode::Signup => "Start trial",
        AuthMode::SaberAdmin => "Enter admin portal",
        AuthMode::Login => "Sign in",
    }
}

fn optional_signup_text(value: String) -> Option<String> {
    let trimmed = value.trim().to_string();
    (!trimmed.is_empty()).then_some(trimmed)
}

#[derive(Serialize)]
struct LoginPayload {
    email: String,
    password: String,
}

#[derive(Serialize)]
struct RegisterPayload {
    email: String,
    display_name: String,
    company_name: String,
    phone: String,
    role_title: Option<String>,
    source_route: String,
    marketing_contact_consent: bool,
    phone_contact_consent: bool,
    privacy_policy_version: Option<String>,
    password: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_mode_follows_route_path() {
        assert_eq!(auth_mode_from_path("/login"), AuthMode::Login);
        assert_eq!(auth_mode_from_path("/signup"), AuthMode::Signup);
        assert_eq!(auth_mode_from_path("/signup?plan=trial"), AuthMode::Signup);
        assert_eq!(
            auth_mode_from_path("/saber-admin/login"),
            AuthMode::SaberAdmin
        );
        assert_eq!(
            auth_mode_from_path("/saber-admin/login?source=auth"),
            AuthMode::SaberAdmin
        );
    }

    #[test]
    fn successful_auth_destinations_are_separate_for_operator_and_saber_admin() {
        assert_eq!(post_auth_destination(AuthMode::Login), "/dashboard");
        assert_eq!(post_auth_destination(AuthMode::Signup), "/dashboard");
        assert_eq!(post_auth_destination(AuthMode::SaberAdmin), "/saber-admin");
    }

    #[test]
    fn public_auth_screen_exposes_separate_saber_tech_admin_entry() {
        let login_links = auth_access_links(AuthMode::Login);
        assert!(login_links.contains(&("Saber Tech Admin", "/saber-admin/login", false)));

        let admin_links = auth_access_links(AuthMode::SaberAdmin);
        assert!(admin_links.contains(&("Saber Tech Admin", "/saber-admin/login", true)));
        assert_eq!(auth_eyebrow(AuthMode::SaberAdmin), "Saber Tech access");
        assert_eq!(auth_heading(AuthMode::SaberAdmin), "Admin sign in");
        assert_eq!(
            auth_email_label(AuthMode::SaberAdmin),
            "Saber Tech email or username"
        );
        assert_eq!(
            auth_submit_label(AuthMode::SaberAdmin, false),
            "Enter admin portal"
        );
    }

    #[test]
    fn signup_payload_includes_lead_capture_fields() {
        let payload = RegisterPayload {
            email: "lead@example.com".to_string(),
            display_name: "Lead User".to_string(),
            company_name: "XYZ Xpress LTD".to_string(),
            phone: "555-0100".to_string(),
            role_title: Some("Dispatcher".to_string()),
            source_route: "/signup".to_string(),
            marketing_contact_consent: true,
            phone_contact_consent: false,
            privacy_policy_version: Some("2026-06".to_string()),
            password: "correct-horse-battery".to_string(),
        };

        let json = serde_json::to_value(payload).unwrap();

        assert_eq!(json["role_title"], "Dispatcher");
        assert_eq!(json["source_route"], "/signup");
        assert_eq!(json["marketing_contact_consent"], true);
        assert_eq!(json["phone_contact_consent"], false);
        assert_eq!(json["privacy_policy_version"], "2026-06");
    }
}

#[component]
pub fn LoginPage() -> impl IntoView {
    let navigate = use_navigate();
    let location = use_location();
    let email = create_rw_signal(String::new());
    let password = create_rw_signal(String::new());
    let display_name = create_rw_signal(String::new());
    let company_name = create_rw_signal(String::new());
    let phone = create_rw_signal(String::new());
    let role_title = create_rw_signal(String::new());
    let marketing_contact_consent = create_rw_signal(false);
    let phone_contact_consent = create_rw_signal(false);
    let loading = create_rw_signal(false);
    let error = create_rw_signal(None::<String>);
    let mode = move || auth_mode_from_path(&location.pathname.get());

    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if loading.get_untracked() {
            return;
        }

        loading.set(true);
        error.set(None);
        let navigate = navigate.clone();
        let current_mode = mode();
        let endpoint = if current_mode == AuthMode::Signup {
            "/api/auth/register"
        } else {
            "/api/auth/login"
        };
        let body = if current_mode == AuthMode::Signup {
            serde_json::to_string(&RegisterPayload {
                email: email.get_untracked(),
                display_name: display_name.get_untracked(),
                company_name: company_name.get_untracked(),
                phone: phone.get_untracked(),
                role_title: optional_signup_text(role_title.get_untracked()),
                source_route: location.pathname.get_untracked(),
                marketing_contact_consent: marketing_contact_consent.get_untracked(),
                phone_contact_consent: phone_contact_consent.get_untracked(),
                privacy_policy_version: Some(signup_privacy_policy_version().to_string()),
                password: password.get_untracked(),
            })
        } else {
            serde_json::to_string(&LoginPayload {
                email: email.get_untracked(),
                password: password.get_untracked(),
            })
        };

        spawn_local(async move {
            let request_body = match body {
                Ok(body) => body,
                Err(_) => {
                    loading.set(false);
                    error.set(Some("Unable to prepare request".to_string()));
                    return;
                }
            };

            let request = match Request::post(endpoint)
                .header("Content-Type", "application/json")
                .body(request_body)
            {
                Ok(request) => request,
                Err(_) => {
                    loading.set(false);
                    error.set(Some("Unable to prepare request".to_string()));
                    return;
                }
            };

            match request.send().await {
                Ok(response) if response.ok() => {
                    loading.set(false);
                    let destination = post_auth_destination(current_mode);
                    #[cfg(target_arch = "wasm32")]
                    {
                        if let Some(window) = web_sys::window() {
                            if window.location().assign(destination).is_ok() {
                                return;
                            }
                        }
                    }
                    navigate(destination, Default::default());
                    return;
                }
                Ok(response) if response.status() == 409 => {
                    error.set(Some("Account already exists".to_string()))
                }
                Ok(response) if response.status() == 400 => {
                    error.set(Some("Check the required fields".to_string()))
                }
                Ok(_) | Err(_) => error.set(Some("Authentication unavailable".to_string())),
            }

            loading.set(false);
        });
    };

    view! {
        <section class="login-shell">
            <div class="auth-brand">
                <p>"SABER TMS"</p>
                <span>"Saber TMS is part of the ATMP-os Ecosystem."</span>
            </div>

            <form class="login-panel" on:submit=submit>
                <div class="auth-tabs" role="tablist" aria-label="Authentication mode">
                    {move || auth_access_links(mode()).into_iter().map(|(label, href, active)| view! {
                        <a
                            class:active=active
                            class:admin-access=href == "/saber-admin/login"
                            href=href
                            aria-selected=active.to_string()
                        >
                            {label}
                        </a>
                    }).collect_view()}
                </div>

                <div>
                    <p class="eyebrow">{move || auth_eyebrow(mode())}</p>
                    <h1>{move || auth_heading(mode())}</h1>
                </div>

                {move || (mode() == AuthMode::Signup).then(|| view! {
                    <label>
                        <span>"Name"</span>
                        <input
                            name="display_name"
                            type="text"
                            autocomplete="name"
                            required=true
                            prop:value=move || display_name.get()
                            on:input=move |event| display_name.set(event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Company"</span>
                        <input
                            name="company_name"
                            type="text"
                            autocomplete="organization"
                            required=true
                            prop:value=move || company_name.get()
                            on:input=move |event| company_name.set(event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Role / title"</span>
                        <input
                            name="role_title"
                            type="text"
                            autocomplete="organization-title"
                            prop:value=move || role_title.get()
                            on:input=move |event| role_title.set(event_target_value(&event))
                        />
                    </label>
                })}

                <label>
                    <span>{move || auth_email_label(mode())}</span>
                    <input
                        name="email"
                        type="text"
                        autocomplete="username"
                        required=true
                        prop:value=move || email.get()
                        on:input=move |event| email.set(event_target_value(&event))
                    />
                </label>

                {move || (mode() == AuthMode::Signup).then(|| view! {
                    <label>
                        <span>"Phone"</span>
                        <input
                            name="phone"
                            type="tel"
                            autocomplete="tel"
                            prop:value=move || phone.get()
                            on:input=move |event| phone.set(event_target_value(&event))
                        />
                    </label>
                    <label class="auth-check">
                        <input
                            name="marketing_contact_consent"
                            type="checkbox"
                            prop:checked=move || marketing_contact_consent.get()
                            on:change=move |event| marketing_contact_consent.set(event_target_checked(&event))
                        />
                        <span>"Email updates"</span>
                    </label>
                    <label class="auth-check">
                        <input
                            name="phone_contact_consent"
                            type="checkbox"
                            prop:checked=move || phone_contact_consent.get()
                            on:change=move |event| phone_contact_consent.set(event_target_checked(&event))
                        />
                        <span>"Phone follow-up"</span>
                    </label>
                })}

                <label>
                    <span>"Password"</span>
                    <input
                        name="password"
                        type="password"
                        autocomplete=move || if mode() == AuthMode::Signup { "new-password" } else { "current-password" }
                        required=true
                        minlength=8
                        prop:value=move || password.get()
                        on:input=move |event| password.set(event_target_value(&event))
                    />
                </label>

                {move || error.get().map(|message| view! {
                    <p class="auth-error" role="alert">{message}</p>
                })}

                <button class="primary-action" type="submit" disabled=move || loading.get()>
                    {move || auth_submit_label(mode(), loading.get())}
                </button>
            </form>
        </section>
    }
}
