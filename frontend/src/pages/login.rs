use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_location, use_navigate};
use serde::Serialize;
use wasm_bindgen_futures::spawn_local;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AuthMode {
    Login,
    Signup,
}

fn auth_mode_from_path(path: &str) -> AuthMode {
    let path = path.split('?').next().unwrap_or(path);
    if path == "/signup" {
        AuthMode::Signup
    } else {
        AuthMode::Login
    }
}

fn post_auth_destination() -> &'static str {
    "/dashboard"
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
    }

    #[test]
    fn successful_auth_lands_on_dashboard_not_splash() {
        assert_eq!(post_auth_destination(), "/dashboard");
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
                    #[cfg(target_arch = "wasm32")]
                    {
                        if let Some(window) = web_sys::window() {
                            if window.location().assign(post_auth_destination()).is_ok() {
                                return;
                            }
                        }
                    }
                    navigate(post_auth_destination(), Default::default());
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
                    <a
                        class:active=move || mode() == AuthMode::Login
                        href="/login"
                        aria-selected=move || (mode() == AuthMode::Login).to_string()
                    >
                        "Sign in"
                    </a>
                    <a
                        class:active=move || mode() == AuthMode::Signup
                        href="/signup"
                        aria-selected=move || (mode() == AuthMode::Signup).to_string()
                    >
                        "Start trial"
                    </a>
                </div>

                <div>
                    <p class="eyebrow">{move || if mode() == AuthMode::Signup { "7 day free trial" } else { "Secure access" }}</p>
                    <h1>{move || if mode() == AuthMode::Signup { "Create account" } else { "Sign in" }}</h1>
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
                })}

                <label>
                    <span>{move || if mode() == AuthMode::Signup { "Work email" } else { "Email or username" }}</span>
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
                    {move || {
                        if loading.get() {
                            "Working"
                        } else if mode() == AuthMode::Signup {
                            "Start trial"
                        } else {
                            "Sign in"
                        }
                    }}
                </button>
            </form>
        </section>
    }
}
