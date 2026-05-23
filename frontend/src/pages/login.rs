use leptos::*;

#[component]
pub fn LoginPage() -> impl IntoView {
    view! {
        <section class="login-shell">
            <form class="login-panel">
                <div>
                    <p class="eyebrow">"Secure Access"</p>
                    <h1>"Sign in"</h1>
                </div>
                <label>
                    <span>"Email"</span>
                    <input name="email" type="email" autocomplete="username"/>
                </label>
                <label>
                    <span>"Password"</span>
                    <input name="password" type="password" autocomplete="current-password"/>
                </label>
                <button class="primary-action" type="button">"Sign in"</button>
            </form>
        </section>
    }
}
