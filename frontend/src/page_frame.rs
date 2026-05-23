use leptos::*;

#[derive(Clone, Copy)]
pub struct PageSpec {
    pub title: &'static str,
    pub eyebrow: &'static str,
    pub primary_action: &'static str,
    pub tabs: &'static [&'static str],
    pub columns: &'static [&'static str],
    pub inspector: &'static [&'static str],
}

#[component]
pub fn FeaturePage(spec: PageSpec) -> impl IntoView {
    view! {
        <section class="feature-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">{spec.eyebrow}</p>
                    <h1>{spec.title}</h1>
                </div>
                <button class="primary-action">{spec.primary_action}</button>
            </header>

            <section class="feature-layout">
                <section class="work-area">
                    <nav class="queue-tabs" aria-label="Work queues">
                        {spec.tabs.iter().enumerate().map(|(index, tab)| view! {
                            <button class:active=move || index == 0>{*tab}</button>
                        }).collect_view()}
                    </nav>
                    <div class="grid-header">
                        <h2>{spec.title}</h2>
                        <div class="grid-tools">
                            <button>"Columns"</button>
                            <button>"Export"</button>
                        </div>
                    </div>
                    <div class="table-wrap">
                        <table>
                            <thead>
                                <tr>
                                    {spec.columns.iter().map(|column| view! { <th>{*column}</th> }).collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                <tr>
                                    <td colspan=spec.columns.len().to_string() class="empty-row">"No records"</td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                </section>

                <aside class="inspector">
                    <div class="inspector-header">
                        <p class="eyebrow">"Inspector"</p>
                        <h2>"No selection"</h2>
                    </div>
                    <dl class="inspector-list">
                        {spec.inspector.iter().map(|field| view! {
                            <div>
                                <dt>{*field}</dt>
                                <dd>"-"</dd>
                            </div>
                        }).collect_view()}
                    </dl>
                </aside>
            </section>
        </section>
    }
}
