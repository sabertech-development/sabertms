use gloo_timers::callback::Timeout;
use leptos::*;
use leptos_router::use_navigate;

pub fn splash_asset_path() -> &'static str {
    "/sabertms.png"
}

pub fn splash_duration_ms() -> u32 {
    10_000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splash_uses_root_brand_asset_for_ten_seconds() {
        assert_eq!(splash_asset_path(), "/sabertms.png");
        assert_eq!(splash_duration_ms(), 10_000);
    }
}

#[component]
pub fn SplashPage() -> impl IntoView {
    let navigate = use_navigate();

    Timeout::new(splash_duration_ms(), move || {
        navigate("/login", Default::default());
    })
    .forget();

    view! {
        <section class="splash-screen">
            <img src=splash_asset_path() alt="Saber TMS"/>
            <div class="splash-progress" aria-hidden="true">
                <span></span>
            </div>
        </section>
    }
}
