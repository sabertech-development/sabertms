use crate::nav::SideNav;
use crate::pages::*;
use leptos::*;
use leptos_router::*;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <main class="app-shell">
                <SideNav/>
                <section class="app-main">
                    <TopCommand/>
                    <Routes>
                        <Route path="/login" view=login::LoginPage/>
                        <Route path="/" view=dashboard::DashboardPage/>
                        <Route path="/search" view=search::SearchPage/>
                        <Route path="/loads" view=loads::LoadsPage/>
                        <Route path="/tasks" view=tasks::TasksPage/>
                        <Route path="/load-boards" view=load_boards::LoadBoardsPage/>
                        <Route path="/tracking" view=tracking::TrackingPage/>
                        <Route path="/ltl-orders" view=ltl_orders::LtlOrdersPage/>
                        <Route path="/edi" view=edi::EdiPage/>
                        <Route path="/customers" view=customers::CustomersPage/>
                        <Route path="/shippers" view=shippers::ShippersPage/>
                        <Route path="/assets" view=assets::AssetsPage/>
                        <Route path="/carriers" view=carriers::CarriersPage/>
                        <Route path="/locations" view=locations::LocationsPage/>
                        <Route path="/rates" view=rates::RatesPage/>
                        <Route path="/documents" view=documents::DocumentsPage/>
                        <Route path="/document-templates" view=document_templates::DocumentTemplatesPage/>
                        <Route path="/reporting" view=reporting::ReportingPage/>
                        <Route path="/accounting" view=accounting::AccountingPage/>
                        <Route path="/factoring" view=factoring::FactoringPage/>
                        <Route path="/carrier-payments" view=carrier_payments::CarrierPaymentsPage/>
                        <Route path="/ifta" view=ifta::IftaPage/>
                        <Route path="/fuel" view=fuel::FuelPage/>
                        <Route path="/settings" view=settings::SettingsPage/>
                        <Route path="/integrations" view=integrations::IntegrationsPage/>
                        <Route path="/compliance" view=compliance::CompliancePage/>
                        <Route path="/audit" view=audit::AuditPage/>
                        <Route path="/help" view=help::HelpPage/>
                        <Route path="/messages" view=messages::MessagesPage/>
                        <Route path="/contact-log" view=contact_log::ContactLogPage/>
                    </Routes>
                </section>
            </main>
        </Router>
    }
}

#[component]
fn TopCommand() -> impl IntoView {
    view! {
        <header class="top-command">
            <label class="global-search">
                <span>"Search"</span>
                <input type="search" placeholder="Load, carrier, customer, location"/>
            </label>
            <div class="top-brand-banner" aria-label="Saber TMS">
                <span>"SABER TMS"</span>
            </div>
            <div class="top-actions">
                <button>"Refresh"</button>
                <button class="primary-action">"New Load"</button>
            </div>
        </header>
    }
}
