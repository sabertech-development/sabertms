use axum::{routing::get, Router};

use crate::{
    api::{
        admin_audit::admin_audit_routes,
        admin_compliance::admin_compliance_routes,
        admin_integrations::admin_integrations_routes,
        admin_search_quality::admin_search_quality_routes,
        admin_settings::admin_settings_routes,
        assets::asset_routes,
        auth::auth_routes,
        carriers::carrier_routes,
        contacts::contact_routes,
        customers::customer_routes,
        dashboard::dashboard_routes,
        document_templates::document_template_routes,
        documents::document_routes,
        finance_accounting::finance_accounting_routes,
        finance_carrier_payments::finance_carrier_payment_routes,
        finance_factoring::finance_factoring_routes,
        finance_fuel::finance_fuel_routes,
        finance_ifta::finance_ifta_routes,
        finance_rates::{finance_rate_book_routes, finance_rate_routes},
        finance_reports::finance_report_routes,
        help::help_routes,
        invoices::invoice_routes,
        loadboard::{loadboard_routes, starter_stloads_routes},
        locations::location_routes,
        ltl_orders::ltl_order_routes,
        messages::message_routes,
        operations::operations_routes,
        places::place_routes,
        recent_searches::recent_search_routes,
        saber_admin::saber_admin_routes,
        search::search_routes,
        search_alerts::search_alert_routes,
        search_quality::search_quality_routes,
        search_views::search_view_routes,
        shippers::shipper_routes,
        starter_billing::starter_billing_routes,
        starter_document_retention::starter_document_retention_routes,
        starter_documents::starter_documents_routes,
        starter_followups::starter_followups_routes,
        starter_load_summary::starter_load_summary_routes,
        starter_observability::starter_observability_routes,
        starter_rates::starter_rates_routes,
        starter_settings::starter_settings_routes,
        starter_support::starter_support_routes,
        starter_team::starter_team_routes,
        starter_tracking::starter_tracking_routes,
        tasks::task_routes,
    },
    state::AppState,
};

pub mod admin_audit;
pub mod admin_compliance;
pub mod admin_integrations;
pub mod admin_search_quality;
pub mod admin_settings;
pub mod assets;
pub mod auth;
pub mod carriers;
pub mod contacts;
pub mod customers;
pub mod dashboard;
pub mod dashboard_types;
pub mod document_templates;
pub mod documents;
pub mod finance_accounting;
pub mod finance_admin_foundation;
pub mod finance_carrier_payments;
pub mod finance_factoring;
pub mod finance_fuel;
pub mod finance_ifta;
pub mod finance_rates;
pub mod finance_reports;
pub mod help;
pub mod invoices;
pub mod loadboard;
pub mod locations;
pub mod ltl_orders;
pub mod messages;
pub mod operations;
pub mod permissions;
pub mod places;
pub mod recent_searches;
pub mod saber_admin;
pub mod search;
pub mod search_alerts;
pub mod search_quality;
pub mod search_types;
pub mod search_views;
pub mod shippers;
pub mod starter_billing;
pub mod starter_document_retention;
pub mod starter_documents;
pub mod starter_followups;
pub mod starter_load_summary;
pub mod starter_observability;
pub mod starter_rates;
pub mod starter_settings;
pub mod starter_support;
pub mod starter_team;
pub mod starter_tracking;
pub mod tasks;

pub fn api_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .nest("/auth", auth_routes())
        .nest("/customers", customer_routes())
        .nest("/assets", asset_routes(state.clone()))
        .nest("/carriers", carrier_routes())
        .nest("/shippers", shipper_routes(state.clone()))
        .nest("/locations", location_routes(state))
        .nest("/ltl", ltl_order_routes())
        .nest("/contacts", contact_routes())
        .nest("/documents", document_routes())
        .nest("/document-templates", document_template_routes())
        .nest("/messages", message_routes())
        .nest("/operations", operations_routes())
        .nest("/places", place_routes())
        .nest(
            "/starter-tms",
            starter_billing_routes()
                .merge(starter_observability_routes())
                .merge(starter_documents_routes())
                .merge(starter_document_retention_routes())
                .merge(starter_followups_routes())
                .merge(starter_load_summary_routes())
                .merge(starter_settings_routes())
                .merge(starter_rates_routes())
                .merge(starter_support_routes())
                .merge(starter_team_routes())
                .merge(starter_tracking_routes())
                .merge(starter_stloads_routes()),
        )
        .nest("/saber-admin", saber_admin_routes())
        .nest("/admin/audit", admin_audit_routes())
        .nest("/admin/compliance", admin_compliance_routes())
        .nest("/admin/integrations", admin_integrations_routes())
        .nest("/admin/search-quality", admin_search_quality_routes())
        .nest("/admin/settings", admin_settings_routes())
        .nest("/tasks", task_routes())
        .nest("/accounting/invoices", invoice_routes())
        .nest("/finance/accounting", finance_accounting_routes())
        .nest(
            "/finance/carrier-payments",
            finance_carrier_payment_routes(),
        )
        .nest("/finance/factoring", finance_factoring_routes())
        .nest("/finance/fuel", finance_fuel_routes())
        .nest("/finance/ifta", finance_ifta_routes())
        .nest("/finance/rate-books", finance_rate_book_routes())
        .nest("/finance/rates", finance_rate_routes())
        .nest("/finance/reports", finance_report_routes())
        .nest("/help", help_routes())
        .nest("/loadboard", loadboard_routes())
        .nest("/dashboard", dashboard_routes())
        .nest("/search/recent", recent_search_routes())
        .nest("/search/alerts", search_alert_routes())
        .nest("/search/quality", search_quality_routes())
        .nest("/search/views", search_view_routes())
        .nest("/search", search_routes())
}

async fn health(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "status": "ok",
        "service": "broker-dashboard",
        "database": state.db.is_some()
    }))
}

#[cfg(test)]
mod route_integration_tests {
    use super::*;
    use axum::{
        body::{to_bytes, Body},
        http::{header, Method, Request, StatusCode},
    };
    use std::{net::SocketAddr, time::Duration};
    use tower::ServiceExt;
    use uuid::Uuid;

    use crate::{
        config::{AppConfig, DEFAULT_LOADBOARD_BASE_URL},
        loadboard::client::LoadboardClient,
        middleware::rate_limit::RateLimiter,
    };

    #[tokio::test]
    async fn search_api_routes_require_authentication_before_data_access() {
        // Route smoke contract: /api/loadboard/loads/{id}/tracking/arrival-candidates/:candidate_id/confirm
        // Route smoke contract: /api/loadboard/loads/{id}/tracking/arrival-candidates/:candidate_id/reject
        let id = Uuid::from_u128(1);
        let routes = [
            (Method::GET, "/api/search?q=SBR".to_string(), None),
            (Method::GET, "/api/search/export?q=SBR".to_string(), None),
            (
                Method::POST,
                "/api/search/open".to_string(),
                Some(r#"{"result_type":"load","record_id":"1"}"#),
            ),
            (Method::GET, "/api/search/views".to_string(), None),
            (
                Method::POST,
                "/api/search/views".to_string(),
                Some(view_body()),
            ),
            (
                Method::PUT,
                format!("/api/search/views/{id}"),
                Some(view_body()),
            ),
            (Method::POST, format!("/api/search/views/{id}/apply"), None),
            (Method::DELETE, format!("/api/search/views/{id}"), None),
            (Method::GET, "/api/search/recent".to_string(), None),
            (Method::GET, format!("/api/search/recent/{id}"), None),
            (
                Method::POST,
                "/api/search/recent".to_string(),
                Some(recent_body()),
            ),
            (Method::DELETE, format!("/api/search/recent/{id}"), None),
            (Method::GET, "/api/search/alerts".to_string(), None),
            (
                Method::POST,
                "/api/search/alerts".to_string(),
                Some(alert_body()),
            ),
            (
                Method::PUT,
                format!("/api/search/alerts/{id}"),
                Some(alert_body()),
            ),
            (Method::POST, format!("/api/search/alerts/{id}/test"), None),
            (Method::POST, "/api/search/alerts/run-due".to_string(), None),
            (Method::DELETE, format!("/api/search/alerts/{id}"), None),
            (Method::GET, "/api/search/quality".to_string(), None),
            (
                Method::POST,
                "/api/search/quality/feedback".to_string(),
                Some(
                    r#"{"query":"SBR","scope":"loads","result_id":"load-1","result_type":"load","reason":"wrong_result","correlation_id":"corr-1"}"#,
                ),
            ),
            (
                Method::GET,
                "/api/ltl/orders?limit=25&sort=updated_desc".to_string(),
                None,
            ),
            (
                Method::POST,
                "/api/ltl/orders".to_string(),
                Some(
                    r#"{"customer":{"name":"Atlas Foods"},"shipper":{"name":"Dallas Cold Storage"},"consignee":{"name":"Atlanta Grocery DC"},"pickup_date":"2026-06-08","delivery_date":"2026-06-10","origin":{"name":"Dallas Cold Storage"},"destination":{"name":"Atlanta Grocery DC"},"freight_lines":[],"references":[],"billing_terms":"prepaid"}"#,
                ),
            ),
            (
                Method::PATCH,
                format!("/api/ltl/orders/{id}"),
                Some(
                    r#"{"expected_updated_at":"2026-06-07T12:00:00Z","reason":"Customer corrected appointment","load_number":"LOAD-2002"}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/ltl/orders/{id}/replay-runs"),
                Some(
                    r#"{"operation":"tender","provider_reference":"PROVIDER-123","failed_correlation_id":"corr-123","reason":"Provider outage recovery","dry_run":true}"#,
                ),
            ),
            (Method::GET, "/api/dashboard".to_string(), None),
            (Method::GET, "/api/dashboard/summary".to_string(), None),
            (Method::GET, "/api/dashboard/loads".to_string(), None),
            (Method::GET, "/api/dashboard/exceptions".to_string(), None),
            (Method::GET, "/api/dashboard/tasks".to_string(), None),
            (Method::GET, "/api/dashboard/health".to_string(), None),
            (Method::GET, "/api/dashboard/activity".to_string(), None),
            (Method::GET, "/api/dashboard/preferences".to_string(), None),
            (
                Method::PUT,
                "/api/dashboard/preferences".to_string(),
                Some("{}"),
            ),
            (Method::GET, "/api/dashboard/layouts".to_string(), None),
            (
                Method::POST,
                "/api/dashboard/layouts".to_string(),
                Some(r#"{"id":"ops","label":"Ops","sections":["summary"]}"#),
            ),
            (
                Method::PUT,
                "/api/dashboard/layouts/ops".to_string(),
                Some(r#"{"id":"ops","label":"Ops","sections":["summary"]}"#),
            ),
            (
                Method::DELETE,
                "/api/dashboard/layouts/ops".to_string(),
                None,
            ),
            (
                Method::POST,
                "/api/dashboard/refresh".to_string(),
                Some(r#"{"sections":["summary"]}"#),
            ),
            (
                Method::GET,
                format!("/api/dashboard/records/load/{id}"),
                None,
            ),
            (
                Method::POST,
                "/api/dashboard/actions/create-task".to_string(),
                Some(
                    r#"{"title":"Call carrier","source_record_kind":"load","source_record_id":"00000000-0000-0000-0000-000000000120"}"#,
                ),
            ),
            (
                Method::POST,
                "/api/dashboard/actions/assign".to_string(),
                Some(
                    r#"{"record_kind":"task","record_id":"00000000-0000-0000-0000-000000000120","assignee_email":"ops@saber.test"}"#,
                ),
            ),
            (
                Method::POST,
                "/api/dashboard/actions/status".to_string(),
                Some(
                    r#"{"record_kind":"load","record_id":"00000000-0000-0000-0000-000000000120","status":"covered"}"#,
                ),
            ),
            (
                Method::POST,
                "/api/dashboard/bulk".to_string(),
                Some(
                    r#"{"action":"status","record_kind":"load","record_ids":["00000000-0000-0000-0000-000000000120"],"status":"covered"}"#,
                ),
            ),
            (
                Method::GET,
                "/api/dashboard/export?section=loads".to_string(),
                None,
            ),
            (Method::GET, "/api/finance/rates".to_string(), None),
            (Method::GET, format!("/api/finance/rates/{id}"), None),
            (
                Method::POST,
                "/api/finance/rates".to_string(),
                Some(
                    r#"{"customer_name":"Atlas Foods","origin":"Dallas, TX","destination":"Atlanta, GA","equipment":"van","sell_amount":"2400.00","effective_date":"2026-06-01"}"#,
                ),
            ),
            (
                Method::PATCH,
                format!("/api/finance/rates/{id}"),
                Some(
                    r#"{"effective_status":"active","approval_state":"approved","reason":"Approved pricing"}"#,
                ),
            ),
            (
                Method::POST,
                "/api/finance/rates/import/validate".to_string(),
                Some(
                    r#"{"csv":"customer,origin,destination,equipment,sell_amount,effective_date\nAtlas,Dallas,Atlanta,van,2400,2026-06-01"}"#,
                ),
            ),
            (
                Method::POST,
                "/api/finance/rates/import".to_string(),
                Some(
                    r#"{"csv":"customer,origin,destination,equipment,sell_amount,effective_date\nAtlas,Dallas,Atlanta,van,2400,2026-06-01","validation_token":"finance-rates-token"}"#,
                ),
            ),
            (Method::GET, "/api/finance/rates/export".to_string(), None),
            (Method::GET, "/api/finance/accounting".to_string(), None),
            (Method::GET, format!("/api/finance/accounting/{id}"), None),
            (
                Method::POST,
                "/api/finance/accounting/invoices".to_string(),
                Some(
                    r#"{"customer_name":"Atlas Foods","load_id":"00000000-0000-0000-0000-000000000001","load_number":"LD-1","invoice_number":"INV-1","invoice_amount":"2400.00","documents_required":["pod"],"documents_present":["pod"]}"#,
                ),
            ),
            (
                Method::PATCH,
                format!("/api/finance/accounting/invoices/{id}"),
                Some(r#"{"payment_state":"open","reason":"Customer billing correction"}"#),
            ),
            (
                Method::POST,
                format!("/api/finance/accounting/invoices/{id}/submit"),
                None,
            ),
            (
                Method::POST,
                format!("/api/finance/accounting/invoices/{id}/void"),
                Some(r#"{"void_reason":"Customer requested corrected invoice"}"#),
            ),
            (
                Method::GET,
                "/api/finance/accounting/export".to_string(),
                None,
            ),
            (Method::GET, "/api/finance/factoring".to_string(), None),
            (Method::GET, format!("/api/finance/factoring/{id}"), None),
            (
                Method::POST,
                "/api/finance/factoring/submissions".to_string(),
                Some(
                    r#"{"factor_name":"Northwind Factor","batch_key":"BATCH-1","invoice_ids":["00000000-0000-0000-0000-000000000001"],"invoice_amount":"2400.00","document_packet_refs":["packet-1"]}"#,
                ),
            ),
            (
                Method::PATCH,
                format!("/api/finance/factoring/submissions/{id}"),
                Some(
                    r#"{"funding_status":"funded","advance_amount":"2040.00","reason":"Factor funded"}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/finance/factoring/submissions/{id}/send"),
                None,
            ),
            (
                Method::GET,
                "/api/finance/factoring/export".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/finance/carrier-payments".to_string(),
                None,
            ),
            (
                Method::GET,
                format!("/api/finance/carrier-payments/{id}"),
                None,
            ),
            (
                Method::POST,
                "/api/finance/carrier-payments/payment-runs".to_string(),
                Some(
                    r#"{"run_key":"RUN-1","carrier_name":"Blue Line","payment_amount":"1500.00","pod_received":true,"rate_confirmation_received":true,"carrier_invoice_matched":true}"#,
                ),
            ),
            (
                Method::GET,
                format!("/api/finance/carrier-payments/payment-runs/{id}"),
                None,
            ),
            (
                Method::POST,
                format!("/api/finance/carrier-payments/payment-runs/{id}/approve"),
                Some(r#"{"reason":"Approved payables run"}"#),
            ),
            (
                Method::POST,
                format!("/api/finance/carrier-payments/payment-runs/{id}/release"),
                Some(r#"{"reason":"Released to carrier payables"}"#),
            ),
            (
                Method::GET,
                "/api/finance/carrier-payments/export".to_string(),
                None,
            ),
            (Method::GET, "/api/finance/ifta".to_string(), None),
            (Method::GET, format!("/api/finance/ifta/periods/{id}"), None),
            (
                Method::POST,
                "/api/finance/ifta/periods".to_string(),
                Some(
                    r#"{"period_key":"2026-Q2","unit_ids":["00000000-0000-0000-0000-000000000001"],"fuel_purchase_ids":["00000000-0000-0000-0000-000000000002"],"trip_evidence_refs":["trip-1"],"jurisdiction_lines":[{"jurisdiction":"TX","miles":"100","taxable_gallons":"10","tax_rate":"0.20"}]}"#,
                ),
            ),
            (
                Method::PATCH,
                format!("/api/finance/ifta/periods/{id}"),
                Some(
                    r#"{"period_key":"2026-Q2","expected_version":1,"reason":"Evidence intake correction","unit_ids":["00000000-0000-0000-0000-000000000001"],"fuel_purchase_ids":["00000000-0000-0000-0000-000000000002"],"trip_evidence_refs":["trip-1"],"jurisdiction_lines":[{"jurisdiction":"TX","miles":"100","taxable_gallons":"10","tax_rate":"0.20"}]}"#,
                ),
            ),
            (
                Method::GET,
                format!("/api/finance/ifta/periods/{id}/versions"),
                None,
            ),
            (
                Method::GET,
                format!("/api/finance/ifta/periods/{id}/support"),
                None,
            ),
            (
                Method::GET,
                format!("/api/finance/ifta/periods/{id}/evidence"),
                None,
            ),
            (
                Method::GET,
                format!("/api/finance/ifta/periods/{id}/recalculate/preview"),
                None,
            ),
            (
                Method::GET,
                format!("/api/finance/ifta/periods/{id}/close/preview"),
                None,
            ),
            (
                Method::GET,
                format!("/api/finance/ifta/periods/{id}/filing-package"),
                None,
            ),
            (
                Method::POST,
                format!("/api/finance/ifta/periods/{id}/recalculate"),
                Some(r#"{"reason":"Refresh jurisdiction totals","expected_version":1}"#),
            ),
            (
                Method::POST,
                format!("/api/finance/ifta/periods/{id}/close"),
                Some(r#"{"reason":"Quarter closeout approved","expected_version":1}"#),
            ),
            (
                Method::GET,
                format!("/api/finance/ifta/periods/{id}/export"),
                None,
            ),
            (Method::GET, "/api/finance/fuel".to_string(), None),
            (Method::GET, format!("/api/finance/fuel/{id}"), None),
            (
                Method::POST,
                "/api/finance/fuel/import/validate".to_string(),
                Some(r#"{"csv":"transaction_id,unit,gallons,jurisdiction\nTXN-1,TRK-1,42.5,TX"}"#),
            ),
            (
                Method::POST,
                "/api/finance/fuel/import".to_string(),
                Some(
                    r#"{"csv":"transaction_id,unit,gallons,jurisdiction\nTXN-1,TRK-1,42.5,TX","validation_token":"fuel-token"}"#,
                ),
            ),
            (
                Method::PATCH,
                format!("/api/finance/fuel/{id}"),
                Some(
                    r#"{"transaction_number":"TXN-1","unit_number":"TRK-1","gallons":"42.5","jurisdiction":"TX","receipt_attached":true,"reason":"Matched receipt"}"#,
                ),
            ),
            (Method::GET, "/api/finance/fuel/export".to_string(), None),
            (Method::GET, "/api/admin/settings".to_string(), None),
            (
                Method::PATCH,
                "/api/admin/settings".to_string(),
                Some(
                    r#"{"section":"timezones","values":{"default_timezone":"America/Chicago"},"reason":"Align company operations"}"#,
                ),
            ),
            (Method::GET, "/api/admin/settings/audit".to_string(), None),
            (
                Method::GET,
                "/api/admin/settings/company-profile".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/admin/settings/business-rules".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/admin/settings/numbering".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/admin/settings/timezones".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/admin/settings/document-defaults".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/admin/settings/notification-preferences".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/admin/settings/feature-flags".to_string(),
                None,
            ),
            (Method::GET, "/api/admin/integrations".to_string(), None),
            (Method::GET, format!("/api/admin/integrations/{id}"), None),
            (
                Method::PATCH,
                format!("/api/admin/integrations/{id}"),
                Some(
                    r#"{"provider":"stloads","display_name":"STLoads","enabled":true,"health_status":"healthy","config":{"endpoint":"https://portal.stloads.com"},"reason":"Enable configured provider"}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/admin/integrations/{id}/test"),
                Some(r#"{"reason":"Validate connection"}"#),
            ),
            (
                Method::POST,
                format!("/api/admin/integrations/{id}/rotate-secret"),
                Some(r#"{"reason":"Scheduled credential rotation"}"#),
            ),
            (
                Method::GET,
                format!("/api/admin/integrations/{id}/events"),
                None,
            ),
            (Method::GET, "/api/admin/compliance".to_string(), None),
            (
                Method::GET,
                "/api/admin/compliance/policies".to_string(),
                None,
            ),
            (
                Method::PATCH,
                format!("/api/admin/compliance/policies/{id}"),
                Some(
                    r#"{"policy_type":"retention","retention_days":365,"values":{"document_policy":"retain"},"reason":"Annual policy review"}"#,
                ),
            ),
            (
                Method::GET,
                "/api/admin/compliance/evidence".to_string(),
                None,
            ),
            (
                Method::POST,
                "/api/admin/compliance/evidence/export".to_string(),
                Some(r#"{}"#),
            ),
            (Method::GET, "/api/admin/compliance/holds".to_string(), None),
            (Method::GET, "/api/admin/audit".to_string(), None),
            (Method::GET, format!("/api/admin/audit/{id}"), None),
            (
                Method::POST,
                "/api/admin/audit/export".to_string(),
                Some(r#"{}"#),
            ),
            (
                Method::GET,
                "/api/admin/audit/subjects/load/SBR-1".to_string(),
                None,
            ),
            (Method::GET, "/api/admin/search-quality".to_string(), None),
            (
                Method::GET,
                "/api/admin/search-quality/issues".to_string(),
                None,
            ),
            (
                Method::PATCH,
                format!("/api/admin/search-quality/issues/{id}"),
                Some(r#"{"status":"acknowledged","reason":"Review started"}"#),
            ),
            (
                Method::POST,
                "/api/admin/search-quality/reindex-runs".to_string(),
                Some(r#"{"scope":"loads","reason":"Refresh stale load index","dry_run":true}"#),
            ),
            (
                Method::GET,
                format!("/api/admin/search-quality/reindex-runs/{id}"),
                None,
            ),
            (
                Method::GET,
                "/api/admin/search-quality/export".to_string(),
                None,
            ),
            (Method::GET, "/api/finance/reports".to_string(), None),
            (
                Method::GET,
                "/api/finance/reports/presets".to_string(),
                None,
            ),
            (
                Method::POST,
                "/api/finance/reports/presets".to_string(),
                Some(r#"{"name":"Month End","report_key":"margin_summary","filters":{},"format":"csv","shared":false}"#),
            ),
            (
                Method::PATCH,
                format!("/api/finance/reports/presets/{id}"),
                Some(r#"{"name":"Month End Shared","shared":true}"#),
            ),
            (
                Method::DELETE,
                format!("/api/finance/reports/presets/{id}"),
                None,
            ),
            (
                Method::GET,
                "/api/finance/reports/schedules".to_string(),
                None,
            ),
            (
                Method::POST,
                "/api/finance/reports/schedules".to_string(),
                Some(r#"{"name":"Monthly margin","report_key":"margin_summary","recurrence":"monthly","timezone":"UTC","recipients":[],"filters":{},"format":"csv","paused":false}"#),
            ),
            (
                Method::PATCH,
                format!("/api/finance/reports/schedules/{id}"),
                Some(r#"{"paused":true}"#),
            ),
            (
                Method::DELETE,
                format!("/api/finance/reports/schedules/{id}"),
                None,
            ),
            (
                Method::GET,
                "/api/finance/reports/subscriptions".to_string(),
                None,
            ),
            (
                Method::POST,
                "/api/finance/reports/subscriptions".to_string(),
                Some(r#"{"name":"Margin failed","report_key":"margin_summary","event_type":"failed","target_scope":"user","threshold":{},"enabled":true}"#),
            ),
            (
                Method::PATCH,
                format!("/api/finance/reports/subscriptions/{id}"),
                Some(r#"{"enabled":false}"#),
            ),
            (
                Method::DELETE,
                format!("/api/finance/reports/subscriptions/{id}"),
                None,
            ),
            (Method::GET, "/api/finance/reports/shares".to_string(), None),
            (
                Method::POST,
                "/api/finance/reports/shares".to_string(),
                Some(r#"{"resource_kind":"run","resource_id":"00000000-0000-0000-0000-000000000001","target_scope":"team","target_ref":"finance","permission_level":"view","access_review_state":"pending"}"#),
            ),
            (
                Method::PATCH,
                format!("/api/finance/reports/shares/{id}"),
                Some(r#"{"access_review_state":"approved","permission_level":"export"}"#),
            ),
            (
                Method::DELETE,
                format!("/api/finance/reports/shares/{id}"),
                None,
            ),
            (
                Method::GET,
                "/api/finance/reports/reconciliation".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/finance/reports/margin_summary".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/finance/reports/margin_summary/metrics".to_string(),
                None,
            ),
            (
                Method::POST,
                "/api/finance/reports/margin_summary/run".to_string(),
                Some(r#"{"date_from":"2026-06-01","date_to":"2026-06-30","filters":{}}"#),
            ),
            (Method::GET, format!("/api/finance/reports/runs/{id}"), None),
            (Method::GET, format!("/api/finance/reports/runs/{id}/audit"), None),
            (
                Method::POST,
                format!("/api/finance/reports/runs/{id}/cancel"),
                None,
            ),
            (
                Method::POST,
                format!("/api/finance/reports/runs/{id}/rerun"),
                None,
            ),
            (
                Method::GET,
                format!("/api/finance/reports/runs/{id}/export"),
                None,
            ),
            (
                Method::POST,
                format!("/api/finance/reports/runs/{id}/export-review"),
                Some(r#"{"reason":"Restricted bulk export for finance review","external_recipients":[]}"#),
            ),
            (
                Method::POST,
                format!("/api/finance/reports/runs/{id}/export-review/{id}/approve"),
                Some(r#"{"reason":"Approved for controlled finance export"}"#),
            ),
            (
                Method::POST,
                format!("/api/finance/reports/runs/{id}/export-review/{id}/reject"),
                Some(r#"{"reason":"Export risk requires narrower filters"}"#),
            ),
            (Method::GET, "/api/finance/reports/exports".to_string(), None),
            (
                Method::GET,
                format!("/api/finance/reports/exports/{id}/download"),
                None,
            ),
            (
                Method::POST,
                format!("/api/finance/reports/exports/{id}/revoke"),
                None,
            ),
            (
                Method::POST,
                format!("/api/finance/reports/exports/{id}/regenerate"),
                None,
            ),
            (
                Method::GET,
                "/api/dashboard/stream?sections=summary,loads".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/operations/command-center".to_string(),
                None,
            ),
            (Method::GET, "/api/operations/exceptions".to_string(), None),
            (
                Method::POST,
                "/api/operations/exceptions".to_string(),
                Some(operations_exception_body()),
            ),
            (
                Method::PATCH,
                format!("/api/operations/exceptions/{id}"),
                Some(operations_exception_body()),
            ),
            (
                Method::POST,
                format!("/api/operations/exceptions/{id}/assign"),
                Some(operations_exception_action_body()),
            ),
            (
                Method::POST,
                format!("/api/operations/exceptions/{id}/escalate"),
                Some(operations_exception_action_body()),
            ),
            (
                Method::POST,
                format!("/api/operations/exceptions/{id}/resolve"),
                Some(operations_exception_action_body()),
            ),
            (
                Method::POST,
                format!("/api/operations/exceptions/{id}/reopen"),
                Some(operations_exception_action_body()),
            ),
            (Method::GET, "/api/operations/preferences".to_string(), None),
            (
                Method::PUT,
                "/api/operations/preferences".to_string(),
                Some(r#"{"sort":"owner_asc"}"#),
            ),
            (Method::GET, "/api/assets".to_string(), None),
            (
                Method::GET,
                "/api/assets/export?status=available&terminal=DFW".to_string(),
                None,
            ),
            (
                Method::POST,
                "/api/assets".to_string(),
                Some(
                    r#"{"unit_number":"TRK-100","asset_type":"tractor","status":"available","ownership_type":"owned","owner":"Fleet Ops","equipment_class":"tractor","terminal":"DFW","home_base":"Dallas North","yard":"Yard A","operating_region":"South","available_now":true,"last_known_location":"Dallas, TX","location_confidence":"gps"}"#,
                ),
            ),
            (
                Method::POST,
                "/api/assets/import/validate".to_string(),
                Some(
                    r#"{"csv":"unit_number,asset_type,status,ownership_type,equipment_class,terminal,vin_or_serial,plate,lease_start,lease_end,capabilities\nTRK-100,tractor,available,owned,tractor,DFW,1M8GDM9AXKP042788,ABC123,2026-01-01,2026-12-31,reefer;hazmat"}"#,
                ),
            ),
            (
                Method::POST,
                "/api/assets/import".to_string(),
                Some(
                    r#"{"csv":"unit_number,asset_type,status,ownership_type,equipment_class,terminal,vin_or_serial,plate\nTRK-100,tractor,available,owned,tractor,DFW,1M8GDM9AXKP042788,ABC123","validation_token":"asset-import-token","idempotency_key":"asset-import-100"}"#,
                ),
            ),
            (Method::GET, format!("/api/assets/{id}"), None),
            (
                Method::PATCH,
                format!("/api/assets/{id}"),
                Some(
                    r#"{"terminal":"ATL","home_base":"Atlanta","yard":"Door 7","operating_region":"Southeast","current_load":"LD-400","next_planned_load":"LD-500","available_now":false,"available_after":"2026-06-07T12:00:00Z","dispatch_hold":true,"location_confidence":"telematics","ownership_type":"leased","owner":"Asset Desk","lessor":"LeaseCo","lease_start":"2026-01-01","lease_end":"2026-12-31","ownership_notes":"Lease reviewed"}"#,
                ),
            ),
            (
                Method::POST,
                "/api/assets/compliance/alerts/sync".to_string(),
                Some(
                    r#"{"alert_days_before":30,"queue":"compliance","owner_email":"compliance@saber.test","dry_run":false}"#,
                ),
            ),
            (Method::GET, format!("/api/assets/{id}/maintenance"), None),
            (
                Method::GET,
                format!("/api/assets/{id}/setup-completeness"),
                None,
            ),
            (
                Method::GET,
                format!("/api/assets/{id}/duplicate-candidates"),
                None,
            ),
            (
                Method::POST,
                format!("/api/assets/{id}/duplicate-review"),
                Some(
                    r#"{"candidate_id":"00000000-0000-0000-0000-000000000004","action":"needs_merge_review","match_fields":["unit_number","vin_or_serial"],"note":"Review duplicate evidence before any manual merge decision"}"#,
                ),
            ),
            (Method::GET, format!("/api/assets/{id}/inspections"), None),
            (
                Method::POST,
                format!("/api/assets/{id}/inspections"),
                Some(
                    r#"{"inspection_date":"2026-06-05","inspector":"Alex Inspector","result":"failed","defects":"Brake leak at left rear chamber","document_ids":["00000000-0000-4000-8000-000000000201"],"next_due_date":"2026-07-05","reason":"DOT annual inspection"}"#,
                ),
            ),
            (Method::GET, format!("/api/assets/{id}/risk-flags"), None),
            (
                Method::GET,
                format!("/api/assets/{id}/out-of-service"),
                None,
            ),
            (
                Method::PUT,
                format!("/api/assets/{id}/out-of-service"),
                Some(
                    r#"{"out_of_service":true,"reason":"Engine derate during roadside inspection","owner":"Fleet Maintenance","expected_return":"2026-06-06T18:00:00Z","blocker_type":"safety","notes":"Tow scheduled"}"#,
                ),
            ),
            (Method::GET, format!("/api/assets/{id}/documents"), None),
            (
                Method::POST,
                format!("/api/assets/{id}/documents"),
                Some(
                    r#"{"document_type":"registration","file_name":"registration.pdf","content_type":"application/pdf","file_size_bytes":240000,"file_hash":"0123456789abcdef","source":"upload"}"#,
                ),
            ),
            (
                Method::GET,
                format!("/api/assets/{id}/tracking-provider"),
                None,
            ),
            (
                Method::PUT,
                format!("/api/assets/{id}/tracking-provider"),
                Some(
                    r#"{"provider_key":"samsara","provider_type":"gps","provider_status":"active","device_id":"DEV-100","provider_account_ref":"acct-100","provider_secret_ref":"asset-tracking-secret-v1","last_sync_at":"2026-06-05T12:00:00Z","signal_health":"healthy","notes":"Primary GPS device"}"#,
                ),
            ),
            (Method::GET, format!("/api/assets/{id}/telematics"), None),
            (
                Method::GET,
                format!("/api/assets/{id}/location-history"),
                None,
            ),
            (
                Method::POST,
                format!("/api/assets/{id}/location-history"),
                Some(
                    r#"{"location_timestamp":"2026-06-05T12:00:00Z","source":"manual","confidence":"manual","city":"Dallas","state":"TX","latitude":32.7767,"longitude":-96.7970,"related_load_id":"LD-100","reason":"Dispatcher check call"}"#,
                ),
            ),
            (Method::GET, format!("/api/assets/{id}/utilization"), None),
            (Method::GET, format!("/api/assets/{id}/load-history"), None),
            (Method::GET, format!("/api/assets/{id}/costs"), None),
            (
                Method::PUT,
                format!("/api/assets/{id}/costs"),
                Some(
                    r#"{"ownership_cost_amount":1500,"lease_cost_amount":1200,"maintenance_cost_amount":800,"downtime_cost_amount":250,"operating_cost_amount":3200,"currency":"USD","cost_period":"monthly","notes":"Lease plus maintenance refresh","reason":"Finance monthly refresh"}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/assets/{id}/maintenance"),
                Some(
                    r#"{"issue_type":"mechanical","severity":"high","reported_by":"dispatcher@saber.test","reported_at":"2026-06-05T12:00:00Z","description":"Oil pressure warning during pre-trip","vendor":"Dallas Fleet Shop","estimated_return":"2026-06-06T18:00:00Z","hold":true}"#,
                ),
            ),
            (
                Method::PATCH,
                format!("/api/assets/{id}/maintenance/00000000-0000-0000-0000-000000000002"),
                Some(
                    r#"{"status":"closed","vendor":"Dallas Fleet Shop","estimated_return":"2026-06-06T18:00:00Z","notes":"Repair complete and asset released","hold":false,"reason":"Repair complete"}"#,
                ),
            ),
            (
                Method::GET,
                format!("/api/assets/{id}/shop-appointments"),
                None,
            ),
            (
                Method::POST,
                format!("/api/assets/{id}/shop-appointments"),
                Some(
                    r#"{"appointment_at":"2026-06-18T09:00:00Z","vendor":"Dallas Fleet Shop","location":"Dallas Terminal Bay 3","status":"scheduled","owner":"Fleet Maintenance","required_work":"Replace brake chamber and road test","maintenance_issue_id":"00000000-0000-0000-0000-000000000002","notes":"Parts staged"}"#,
                ),
            ),
            (
                Method::PATCH,
                format!("/api/assets/{id}/shop-appointments/00000000-0000-0000-0000-000000000003"),
                Some(
                    r#"{"appointment_at":"2026-06-18T11:00:00Z","status":"rescheduled","owner":"Shop Coordinator","reason":"Vendor shifted bay availability"}"#,
                ),
            ),
            (
                Method::PUT,
                format!("/api/assets/{id}/maintenance-schedule"),
                Some(
                    r#"{"schedule_name":"A Service","interval_days":90,"interval_miles":25000,"interval_engine_hours":500,"interval_reefer_hours":300,"last_service_date":"2026-03-01","last_service_mileage":100000,"last_service_engine_hours":4500,"last_service_reefer_hours":900,"current_mileage":124500,"current_engine_hours":4980,"current_reefer_hours":1180,"reminder_lead_days":14,"reminder_lead_miles":1000,"reminder_lead_engine_hours":50,"reminder_lead_reefer_hours":25,"task_queue":"maintenance","notes":"Quarterly PM"}"#,
                ),
            ),
            (
                Method::GET,
                format!("/api/assets/{id}/maintenance-hold"),
                None,
            ),
            (
                Method::PUT,
                format!("/api/assets/{id}/maintenance-hold"),
                Some(
                    r#"{"active":true,"source_type":"manual","reason":"PM teardown waiting on parts","owner":"Fleet Maintenance","expected_release":"2026-06-08T18:00:00Z","notes":"Parts ordered"}"#,
                ),
            ),
            (
                Method::GET,
                format!("/api/assets/{id}/compliance-hold"),
                None,
            ),
            (
                Method::PUT,
                format!("/api/assets/{id}/compliance-hold"),
                Some(
                    r#"{"active":true,"source_type":"registration_expired","reason":"Registration expired at renewal cutoff","owner":"Compliance","expected_release":"2026-06-08T18:00:00Z","notes":"Renewal packet requested"}"#,
                ),
            ),
            (Method::GET, format!("/api/assets/{id}/dispatch-hold"), None),
            (
                Method::PUT,
                format!("/api/assets/{id}/dispatch-hold"),
                Some(
                    r#"{"active":true,"reason":"Reserved for high-priority outbound recovery","owner":"Dispatch Desk","expected_release":"2026-06-08T18:00:00Z","notes":"Hold visible to Loads and assignments"}"#,
                ),
            ),
            (Method::GET, format!("/api/assets/{id}/retirement"), None),
            (
                Method::PUT,
                format!("/api/assets/{id}/retirement"),
                Some(
                    r#"{"reason":"Unit sold at auction after replacement","retired_date":"2026-06-05","owner":"Fleet Ops","notes":"Historical loads and documents retained"}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/assets/{id}/retirement/restore"),
                Some(
                    r#"{"reason":"Asset returned from sale hold and compliance reviewed","compliance_readiness_confirmed":true,"notes":"Availability recalculated after restore"}"#,
                ),
            ),
            (
                Method::GET,
                format!("/api/assets/{id}/maintenance-documents"),
                None,
            ),
            (
                Method::PUT,
                format!("/api/assets/{id}/maintenance-documents"),
                Some(
                    r#"{"documents":[{"document_id":"00000000-0000-4000-8000-000000000201","document_type":"repair_order","repair_order_number":"RO-1024","vendor":"Dallas Fleet Shop","notes":"Brake service order"}],"reason":"Maintenance packet updated"}"#,
                ),
            ),
            (Method::GET, format!("/api/assets/{id}/compliance"), None),
            (
                Method::PUT,
                format!("/api/assets/{id}/compliance"),
                Some(
                    r#"{"compliance_status":"hold","registration_status":"active","registration_expires_at":"2027-06-01","annual_inspection_status":"expiring","annual_inspection_expires_at":"2026-06-20","insurance_status":"active","insurance_expires_at":"2027-01-01","hazmat_cert_status":"active","hazmat_cert_expires_at":"2027-03-01","compliance_hold":true,"compliance_hold_reason":"Annual inspection review pending"}"#,
                ),
            ),
            (Method::GET, format!("/api/assets/{id}/assignments"), None),
            (
                Method::POST,
                format!("/api/assets/{id}/assignments"),
                Some(
                    r#"{"assignment_type":"load","load_id":"LD-400","reason":"Dispatch tendered","reefer_required":true}"#,
                ),
            ),
            (
                Method::PATCH,
                format!("/api/assets/{id}/assignments/00000000-0000-0000-0000-000000000003"),
                Some(r#"{"reason":"Load delivered and asset released"}"#),
            ),
            (Method::GET, "/api/loadboard/search?q=SBR".to_string(), None),
            (
                Method::POST,
                format!("/api/loadboard/stloads/push?load_id={id}"),
                None,
            ),
            (
                Method::GET,
                "/api/loadboard/loads/preferences".to_string(),
                None,
            ),
            (
                Method::PUT,
                "/api/loadboard/loads/preferences".to_string(),
                Some("{}"),
            ),
            (
                Method::POST,
                "/api/loadboard/loads/import/validate".to_string(),
                Some(
                    r#"{"rows":[{"row_number":1,"load_number":"SBR-1","customer":"Acme","origin":"Dallas, TX","destination":"Tulsa, OK","pickup_at":"2026-05-24T08:00:00Z","delivery_at":"2026-05-25T08:00:00Z","rate":"1200","references":["PO-1"]}]}"#,
                ),
            ),
            (
                Method::GET,
                "/api/loadboard/loads/requirements".to_string(),
                None,
            ),
            (
                Method::PUT,
                "/api/loadboard/loads/requirements".to_string(),
                Some(
                    r#"{"required_documents":["bol","pod"],"reason_codes":["weather"],"status_labels":[],"action_rules":[]}"#,
                ),
            ),
            (
                Method::GET,
                "/api/loadboard/loads/feature-flags".to_string(),
                None,
            ),
            (
                Method::PUT,
                "/api/loadboard/loads/feature-flags".to_string(),
                Some(
                    r#"{"flags":[{"key":"bulk_stloads_actions","enabled":false},{"key":"automated_republish","enabled":false},{"key":"carrier_compliance_overrides","enabled":false}]}"#,
                ),
            ),
            (Method::GET, format!("/api/customers/{id}"), None),
            (
                Method::POST,
                "/api/carriers".to_string(),
                Some(
                    r#"{"legal_name":"Blue Line Transport","status":"onboarding","owner":"Ops","carrier_type":"motor_carrier","dispatch_contact":"dispatch@saber.test","mc_number":"123456"}"#,
                ),
            ),
            (
                Method::POST,
                "/api/shippers".to_string(),
                Some(
                    r#"{"name":"Acme Foods","status":"onboarding","shipper_type":"customer_shipper","owner":"Ops","primary_contact":"shipper@saber.test","approved_pending_setup":true}"#,
                ),
            ),
            (
                Method::PATCH,
                format!("/api/shippers/{id}"),
                Some(r#"{"status":"needs_review","owner":"Risk","notes":"Review pickup setup"}"#),
            ),
            (Method::GET, format!("/api/carriers/{id}"), None),
            (
                Method::PATCH,
                format!("/api/carriers/{id}"),
                Some(r#"{"status":"compliance_hold","owner":"Carrier Ops"}"#),
            ),
            (Method::GET, format!("/api/locations/{id}"), None),
            (Method::GET, format!("/api/contacts/{id}"), None),
            (Method::GET, "/api/documents".to_string(), None),
            (
                Method::POST,
                "/api/documents".to_string(),
                Some(
                    r#"{"document_type":"pod","linked_record_type":"load","linked_record_id":"00000000-0000-0000-0000-000000000001","file_name":"pod.pdf","content_type":"application/pdf","file_size_bytes":1024,"source":"upload"}"#,
                ),
            ),
            (
                Method::POST,
                "/api/documents/email/ingest".to_string(),
                Some(
                    r#"{"message_id":"msg-1","sender":"carrier@saber.test","received_at":"2026-05-31T12:00:00Z","attachments":[{"file_name":"pod.pdf","content_type":"application/pdf","file_size_bytes":1024,"document_type":"pod","match_candidates":[]}]}"#,
                ),
            ),
            (
                Method::POST,
                "/api/documents/stloads/sync".to_string(),
                Some(
                    r#"{"stloads_load_id":"stloads-load-1","load_id":"00000000-0000-0000-0000-000000000001","synced_at":"2026-05-31T14:00:00Z","documents":[{"stloads_document_id":"stloads-doc-1","document_type":"pod","file_name":"pod.pdf","content_type":"application/pdf","file_size_bytes":1024}]}"#,
                ),
            ),
            (
                Method::POST,
                "/api/documents/billing/handoff".to_string(),
                Some(
                    r#"{"load_id":"00000000-0000-0000-0000-000000000001","document_ids":["00000000-0000-0000-0000-000000000011"],"required_document_types":["pod"]}"#,
                ),
            ),
            (
                Method::POST,
                "/api/documents/compliance/handoff".to_string(),
                Some(
                    r#"{"entity_type":"carrier","entity_id":"00000000-0000-0000-0000-000000000001","document_ids":["00000000-0000-0000-0000-000000000011"],"required_document_types":["insurance"]}"#,
                ),
            ),
            (
                Method::POST,
                "/api/documents/bulk".to_string(),
                Some(
                    r#"{"action":"approve","document_ids":["00000000-0000-0000-0000-000000000011"]}"#,
                ),
            ),
            (Method::GET, format!("/api/documents/{id}"), None),
            (Method::GET, format!("/api/documents/{id}/notes"), None),
            (Method::GET, format!("/api/documents/{id}/audit"), None),
            (
                Method::POST,
                format!("/api/documents/{id}/notes"),
                Some(r#"{"note":"Review before billing","visibility":"review"}"#),
            ),
            (
                Method::PATCH,
                format!("/api/documents/{id}/notes/{id}"),
                Some(r#"{"note":"Updated review note","reason":"Corrected note"}"#),
            ),
            (
                Method::DELETE,
                format!("/api/documents/{id}/notes/{id}"),
                Some(r#"{"reason":"No longer relevant"}"#),
            ),
            (
                Method::GET,
                "/api/document-templates?sort=updated_desc".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/document-templates/categories".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/document-templates/merge-fields".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/document-templates/permissions".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/document-templates/assignments".to_string(),
                None,
            ),
            (
                Method::PUT,
                "/api/document-templates/assignments".to_string(),
                Some(
                    r#"{"template_id":"tmpl-invoice","criteria":{"customer_id":"cust-1","carrier_id":null,"load_type":"contract","mode":"truckload","equipment":"reefer","branch":"chicago","document_type":"invoice"},"reason":"Customer invoice default"}"#,
                ),
            ),
            (
                Method::POST,
                "/api/document-templates/assignments/resolve".to_string(),
                Some(
                    r#"{"criteria":{"customer_id":"cust-1","carrier_id":null,"load_type":"contract","mode":"truckload","equipment":"reefer","branch":"chicago","document_type":"invoice"},"assignments":[{"assignment_id":"assign-1","template_id":"tmpl-invoice","criteria":{"customer_id":"cust-1","carrier_id":null,"load_type":"contract","mode":"truckload","equipment":"reefer","branch":"chicago","document_type":"invoice"},"active":true}]}"#,
                ),
            ),
            (
                Method::GET,
                "/api/document-templates/required-documents".to_string(),
                None,
            ),
            (
                Method::PUT,
                "/api/document-templates/required-documents".to_string(),
                Some(
                    r#"{"workflow_id":"wf-billing","workflow_name":"Billing packet","template_id":"tmpl-invoice","load_status":"delivered","customer_rule":"customer:acme","document_type":"invoice","required":true,"active":true,"reason":"Billing requires invoice after delivery"}"#,
                ),
            ),
            (
                Method::GET,
                format!("/api/document-templates/{id}/required-documents"),
                None,
            ),
            (
                Method::POST,
                format!("/api/document-templates/{id}/archive-check"),
                Some(
                    r#"{"mappings":[{"mapping_id":"map-1","workflow_id":"wf-billing","workflow_name":"Billing packet","template_id":"00000000-0000-0000-0000-000000000001","load_status":"delivered","customer_rule":"customer:acme","document_type":"invoice","required":true,"active":true}]}"#,
                ),
            ),
            (
                Method::GET,
                format!("/api/document-templates/{id}/usage"),
                None,
            ),
            (
                Method::POST,
                format!("/api/document-templates/{id}/usage"),
                Some(
                    r#"{"load_id":"00000000-0000-0000-0000-000000000101","generated_document_id":"00000000-0000-0000-0000-000000000202","template_version":"v3","document_type":"invoice"}"#,
                ),
            ),
            (
                Method::GET,
                format!("/api/document-templates/{id}/editor"),
                None,
            ),
            (
                Method::POST,
                format!("/api/document-templates/{id}/merge-fields/validate"),
                Some(
                    r#"{"template_type":"rate_confirmation","draft":{"template_type":"rate_confirmation","template_body":"{{load.number}} {{carrier.name}} {{pricing.total_rate}}","header":"","footer":"","logo_url":null,"signature_blocks":[],"legal_sections":[],"page_settings":{"page_size":"letter","orientation":"portrait","margin_top":36,"margin_right":36,"margin_bottom":36,"margin_left":36},"terms":""}}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/document-templates/{id}/preview"),
                Some(
                    r#"{"load_id":"00000000-0000-0000-0000-000000000101","template_type":"custom","draft":{"template_type":"custom","template_body":"{{load.number}}","header":"","footer":"","logo_url":null,"signature_blocks":[],"legal_sections":[],"page_settings":{"page_size":"letter","orientation":"portrait","margin_top":36,"margin_right":36,"margin_bottom":36,"margin_left":36},"terms":""}}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/document-templates/{id}/generate/pdf"),
                Some(
                    r#"{"load_id":"00000000-0000-0000-0000-000000000101","template_type":"custom","draft":{"template_type":"custom","template_body":"{{load.number}}","header":"","footer":"","logo_url":null,"signature_blocks":[],"legal_sections":[],"page_settings":{"page_size":"letter","orientation":"portrait","margin_top":36,"margin_right":36,"margin_bottom":36,"margin_left":36},"terms":""}}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/document-templates/{id}/export/docx"),
                Some(
                    r#"{"load_id":"00000000-0000-0000-0000-000000000101","template_type":"custom","draft":{"template_type":"custom","template_body":"{{load.number}}","header":"Header","footer":"Footer","logo_url":null,"signature_blocks":[],"legal_sections":[],"page_settings":{"page_size":"letter","orientation":"portrait","margin_top":36,"margin_right":36,"margin_bottom":36,"margin_left":36},"terms":"Terms"}}"#,
                ),
            ),
            (
                Method::GET,
                format!("/api/document-templates/{id}/versions"),
                None,
            ),
            (
                Method::POST,
                format!("/api/document-templates/{id}/versions/compare"),
                Some(r#"{"from_version":"v1","to_version":"v2"}"#),
            ),
            (
                Method::POST,
                format!("/api/document-templates/{id}/clone"),
                Some(
                    r#"{"new_template_name":"Invoice copy","source_draft":{"template_type":"invoice","template_body":"Invoice {{load.number}}","header":"Header","footer":"Footer","logo_url":"/assets/company-logo.png","signature_blocks":[],"legal_sections":[],"page_settings":{"page_size":"letter","orientation":"portrait","margin_top":36,"margin_right":36,"margin_bottom":36,"margin_left":36},"terms":"Terms"},"branding":{"logo_url":"/assets/company-logo.png","legal_name":"Saber Logistics LLC","address":"100 Main St, Chicago, IL 60601","phone":"312-555-0101","email":"ops@sabertms.com","mc_number":"MC-123456","dot_number":"DOT-654321","remittance_name":"Saber Logistics Remittance","remittance_email":"remit@sabertms.com","remittance_address":"PO Box 100, Chicago, IL 60601","identity_status":"current"},"reason":"Start customer variation"}"#,
                ),
            ),
            (
                Method::GET,
                format!("/api/document-templates/{id}/branding"),
                None,
            ),
            (
                Method::PUT,
                format!("/api/document-templates/{id}/branding"),
                Some(
                    r#"{"logo_url":"/assets/company-logo.png","legal_name":"Saber Logistics LLC","address":"100 Main St, Chicago, IL 60601","phone":"312-555-0101","email":"ops@sabertms.com","mc_number":"MC-123456","dot_number":"DOT-654321","remittance_name":"Saber Logistics Remittance","remittance_email":"remit@sabertms.com","remittance_address":"PO Box 100, Chicago, IL 60601","identity_status":"current"}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/document-templates/{id}/state"),
                Some(
                    r#"{"current_status":"draft","target_status":"active","template_type":"custom","approval_status":null,"branding":{"logo_url":"/assets/company-logo.png","legal_name":"Saber Logistics LLC","address":"100 Main St, Chicago, IL 60601","phone":"312-555-0101","email":"ops@sabertms.com","mc_number":"MC-123456","dot_number":"DOT-654321","remittance_name":"Saber Logistics Remittance","remittance_email":"remit@sabertms.com","remittance_address":"PO Box 100, Chicago, IL 60601","identity_status":"current"},"reason":"Ready"}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/document-templates/{id}/approval"),
                Some(r#"{"template_type":"invoice","note":"Approved for billing use"}"#),
            ),
            (
                Method::PUT,
                format!("/api/document-templates/{id}/editor"),
                Some(
                    r#"{"template_body":"Body","header":"Header","footer":"Footer","logo_url":null,"signature_blocks":[],"legal_sections":[],"page_settings":{"page_size":"letter","orientation":"portrait","margin_top":36,"margin_right":36,"margin_bottom":36,"margin_left":36},"terms":"Terms"}"#,
                ),
            ),
            (Method::GET, format!("/api/messages/{id}"), None),
            (Method::GET, "/api/tasks".to_string(), None),
            (
                Method::POST,
                "/api/tasks".to_string(),
                Some(
                    r#"{"title":"Call carrier","source_record_kind":"load","source_record_id":"00000000-0000-0000-0000-000000000001"}"#,
                ),
            ),
            (Method::GET, format!("/api/tasks/{id}"), None),
            (
                Method::PATCH,
                format!("/api/tasks/{id}"),
                Some(r#"{"status":"in_progress"}"#),
            ),
            (Method::GET, format!("/api/tasks/{id}/comments"), None),
            (
                Method::POST,
                format!("/api/tasks/{id}/comments"),
                Some(r#"{"body":"Called carrier"}"#),
            ),
            (Method::GET, format!("/api/tasks/{id}/activity"), None),
            (Method::GET, format!("/api/accounting/invoices/{id}"), None),
            (Method::GET, format!("/api/loadboard/loads/{id}"), None),
            (
                Method::GET,
                format!("/api/loadboard/loads/{id}/events"),
                None,
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/tracking/events"),
                Some(r#"{"source":"manual","status":"current","location":"Dallas, TX"}"#),
            ),
            (
                Method::GET,
                "/api/loadboard/loads/tracking?status=in_transit&limit=25".to_string(),
                None,
            ),
            (
                Method::GET,
                format!("/api/loadboard/loads/{id}/tracking"),
                None,
            ),
            (
                Method::GET,
                format!("/api/loadboard/loads/{id}/tracking/events"),
                None,
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/tracking/events/{id}/corrections"),
                Some(
                    r#"{"reason":"Corrected value","field_name":"eta","original_value":"old","corrected_value":"new","expected_updated_at":"2026-05-30T11:00:00Z"}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/tracking/check-calls"),
                Some(
                    r#"{"source":"phone","status":"checked","occurred_at":"2026-05-30T12:00:00Z","expected_updated_at":"2026-05-30T11:00:00Z"}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/tracking/eta"),
                Some(
                    r#"{"eta_at":"2026-05-30T18:00:00Z","risk":"on_time","expected_updated_at":"2026-05-30T11:00:00Z"}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/tracking/location"),
                Some(
                    r#"{"location":"Dallas, TX","latitude":32.7767,"longitude":-96.7970,"expected_updated_at":"2026-05-30T11:00:00Z"}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/tracking/milestones"),
                Some(
                    r#"{"milestone":"pickup_arrived","occurred_at":"2026-05-30T12:00:00Z","expected_updated_at":"2026-05-30T11:00:00Z"}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/tracking/exceptions"),
                Some(
                    r#"{"reason_code":"weather","severity":"medium","note":"Delay risk","expected_updated_at":"2026-05-30T11:00:00Z"}"#,
                ),
            ),
            (
                Method::PATCH,
                format!("/api/loadboard/loads/{id}/tracking/exceptions/{id}"),
                Some(
                    r#"{"severity":"high","note":"Updated","expected_updated_at":"2026-05-30T11:00:00Z"}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/tracking/exceptions/{id}/resolve"),
                Some(
                    r#"{"resolution_note":"Resolved","expected_updated_at":"2026-05-30T11:00:00Z"}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/tracking/gps/refresh"),
                Some(r#"{"provider":"stloads","expected_updated_at":"2026-05-30T11:00:00Z"}"#),
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/tracking/gps/retry"),
                Some(r#"{"provider":"stloads","expected_updated_at":"2026-05-30T11:00:00Z"}"#),
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/tracking/customer-updates"),
                Some(
                    r#"{"channel":"email","message":"ETA remains on schedule","expected_updated_at":"2026-05-30T11:00:00Z"}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/tracking/carrier-update-requests"),
                Some(
                    r#"{"channel":"email","message":"Please provide location update","expected_updated_at":"2026-05-30T11:00:00Z"}"#,
                ),
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/tracking/integration-failures/{id}/retry"),
                Some(r#"{"provider":"stloads","expected_updated_at":"2026-05-30T11:00:00Z"}"#),
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/tracking/integration-failures/{id}/suppress"),
                Some(
                    r#"{"reason":"Known provider outage","expected_updated_at":"2026-05-30T11:00:00Z"}"#,
                ),
            ),
            (
                Method::GET,
                "/api/loadboard/loads/tracking/export?format=csv".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/loadboard/loads/tracking/dashboard".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/loadboard/loads/tracking/provider-health".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/loadboard/loads/tracking/geofences".to_string(),
                None,
            ),
            (
                Method::POST,
                "/api/loadboard/loads/tracking/geofences".to_string(),
                Some(
                    r#"{"facility_name":"Dallas Yard","geofence_type":"pickup","latitude":32.7767,"longitude":-96.7970,"radius_meters":250}"#,
                ),
            ),
            (
                Method::PATCH,
                format!("/api/loadboard/loads/tracking/geofences/{id}"),
                Some(r#"{"active":false}"#),
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/tracking/geofence-events"),
                Some(
                    r#"{"geofence_id":"00000000-0000-0000-0000-000000000001","provider_event_id":"evt-1","event_type":"enter","occurred_at":"2026-05-30T12:00:00Z","source":"gps","expected_updated_at":"2026-05-30T11:00:00Z"}"#,
                ),
            ),
            (
                Method::GET,
                format!("/api/loadboard/loads/{id}/tracking/arrival-candidates"),
                None,
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/tracking/arrival-candidates/{id}/confirm"),
                Some(r#"{"reason":"Confirmed with facility"}"#),
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/tracking/arrival-candidates/{id}/reject"),
                Some(r#"{"reason":"Carrier confirmed not arrived"}"#),
            ),
            (
                Method::GET,
                "/api/loadboard/loads/tracking/manual-overrides".to_string(),
                None,
            ),
            (
                Method::GET,
                format!("/api/loadboard/loads/{id}/documents"),
                None,
            ),
            (
                Method::POST,
                format!("/api/loadboard/loads/{id}/documents"),
                Some(r#"{"document_type":"pod","file_name":"pod.pdf"}"#),
            ),
            (
                Method::PATCH,
                format!("/api/loadboard/loads/{id}/documents/{id}"),
                Some(r#"{"document_type":"pod","file_name":"pod-replaced.pdf"}"#),
            ),
            (
                Method::DELETE,
                format!("/api/loadboard/loads/{id}/documents/{id}"),
                None,
            ),
        ];

        for (method, uri, body) in routes {
            let status = response_status(method, &uri, body, 120).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{uri}");
        }
    }

    #[tokio::test]
    async fn dashboard_api_routes_return_json_auth_errors_before_data_access() {
        let id = Uuid::from_u128(1);
        let routes = [
            (Method::GET, "/api/dashboard".to_string(), None),
            (Method::GET, "/api/dashboard/summary".to_string(), None),
            (Method::GET, "/api/dashboard/loads".to_string(), None),
            (Method::GET, "/api/dashboard/exceptions".to_string(), None),
            (Method::GET, "/api/dashboard/tasks".to_string(), None),
            (Method::GET, "/api/dashboard/health".to_string(), None),
            (Method::GET, "/api/dashboard/activity".to_string(), None),
            (Method::GET, "/api/dashboard/preferences".to_string(), None),
            (
                Method::PUT,
                "/api/dashboard/preferences".to_string(),
                Some("{}"),
            ),
            (Method::GET, "/api/dashboard/layouts".to_string(), None),
            (
                Method::POST,
                "/api/dashboard/layouts".to_string(),
                Some(r#"{"id":"ops","label":"Ops","sections":["summary"]}"#),
            ),
            (
                Method::PUT,
                "/api/dashboard/layouts/ops".to_string(),
                Some(r#"{"id":"ops","label":"Ops","sections":["summary"]}"#),
            ),
            (
                Method::DELETE,
                "/api/dashboard/layouts/ops".to_string(),
                None,
            ),
            (
                Method::POST,
                "/api/dashboard/refresh".to_string(),
                Some(r#"{"sections":["summary"]}"#),
            ),
            (
                Method::GET,
                format!("/api/dashboard/records/load/{id}"),
                None,
            ),
            (
                Method::POST,
                "/api/dashboard/actions/create-task".to_string(),
                Some(
                    r#"{"title":"Call carrier","source_record_kind":"load","source_record_id":"00000000-0000-0000-0000-000000000120"}"#,
                ),
            ),
            (
                Method::POST,
                "/api/dashboard/actions/assign".to_string(),
                Some(
                    r#"{"record_kind":"task","record_id":"00000000-0000-0000-0000-000000000120","assignee_email":"ops@saber.test"}"#,
                ),
            ),
            (
                Method::POST,
                "/api/dashboard/actions/status".to_string(),
                Some(
                    r#"{"record_kind":"load","record_id":"00000000-0000-0000-0000-000000000120","status":"covered"}"#,
                ),
            ),
            (
                Method::POST,
                "/api/dashboard/bulk".to_string(),
                Some(
                    r#"{"action":"status","record_kind":"load","record_ids":["00000000-0000-0000-0000-000000000120"],"status":"covered"}"#,
                ),
            ),
            (
                Method::GET,
                "/api/dashboard/export?section=loads".to_string(),
                None,
            ),
            (
                Method::GET,
                "/api/dashboard/stream?sections=summary,loads".to_string(),
                None,
            ),
        ];

        for (method, uri, body) in routes {
            let response = test_api_app(120)
                .oneshot(route_request(method, &uri, body))
                .await
                .expect("dashboard auth response");
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{uri}");
            assert_eq!(
                response.headers().get(header::CONTENT_TYPE),
                Some(&header::HeaderValue::from_static("application/json"))
            );
            let body = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("dashboard auth body");
            let json: serde_json::Value =
                serde_json::from_slice(&body).expect("dashboard auth json body");
            assert_eq!(json["error"], "authentication_required", "{uri}");
        }
    }

    #[tokio::test]
    async fn starter_document_retention_route_requires_authentication_before_policy_access() {
        let response = test_api_app(120)
            .oneshot(route_request(
                Method::GET,
                "/api/starter-tms/document-retention",
                None,
            ))
            .await
            .expect("starter document retention auth response");

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE),
            Some(&header::HeaderValue::from_static("application/json"))
        );
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("starter document retention auth body");
        let json: serde_json::Value =
            serde_json::from_slice(&body).expect("starter document retention auth json");
        assert_eq!(json["error"], "authentication_required");
    }

    #[tokio::test]
    async fn starter_rates_routes_require_authentication_before_rate_config_access() {
        for (method, uri, body) in [
            (Method::GET, "/api/starter-tms/rates", None),
            (
                Method::PATCH,
                "/api/starter-tms/rates",
                Some(r#"{"configuration":{"pricing_mode":"per_mile"}}"#),
            ),
        ] {
            let response = test_api_app(120)
                .oneshot(route_request(method, uri, body))
                .await
                .expect("starter rates auth response");

            assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{uri}");
            assert_eq!(
                response.headers().get(header::CONTENT_TYPE),
                Some(&header::HeaderValue::from_static("application/json")),
                "{uri}"
            );
            let body = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("starter rates auth body");
            let json: serde_json::Value =
                serde_json::from_slice(&body).expect("starter rates auth json");
            assert_eq!(json["error"], "authentication_required", "{uri}");
        }
    }

    #[tokio::test]
    async fn starter_tms_router_exposes_only_two_hour_gate_routes() {
        let allowed = [
            (Method::GET, "/api/starter-tms/entitlement", None),
            (Method::GET, "/api/starter-tms/usage", None),
            (
                Method::POST,
                "/api/starter-tms/billing/checkout",
                Some("{}"),
            ),
            (Method::POST, "/api/starter-tms/billing/portal", Some("{}")),
            (Method::GET, "/api/starter-tms/home-summary", None),
            (Method::GET, "/api/starter-tms/load-summary", None),
            (Method::GET, "/api/starter-tms/load-statuses", None),
            (Method::GET, "/api/starter-tms/tracking", None),
            (Method::GET, "/api/starter-tms/follow-ups", None),
            (
                Method::POST,
                "/api/starter-tms/follow-ups/starter-follow-up-11111111111111111111111111111111-missing-document/complete",
                Some("{}"),
            ),
            (
                Method::POST,
                "/api/starter-tms/follow-ups/starter-follow-up-11111111111111111111111111111111-missing-document/dismiss",
                Some("{}"),
            ),
            (Method::GET, "/api/starter-tms/settings", None),
            (Method::PATCH, "/api/starter-tms/settings", Some("{}")),
            (Method::GET, "/api/starter-tms/rates", None),
            (Method::PATCH, "/api/starter-tms/rates", Some("{}")),
            (Method::GET, "/api/starter-tms/team", None),
            (Method::GET, "/api/starter-tms/support", None),
            (Method::GET, "/api/starter-tms/document-retention", None),
            (Method::GET, "/api/starter-tms/documents", None),
            (
                Method::POST,
                "/api/starter-tms/documents",
                Some(
                    r#"{"load_id":"11111111-1111-1111-1111-111111111111","intent":"upload_pod","file_name":"pod.pdf","content_type":"application/pdf","file_size_bytes":128}"#,
                ),
            ),
            (Method::GET, "/api/starter-tms/stloads", None),
            (Method::POST, "/api/starter-tms/stloads/push", Some("{}")),
            (Method::POST, "/api/starter-tms/stloads/queue", Some("{}")),
            (Method::POST, "/api/starter-tms/stloads/requeue", Some("{}")),
            (
                Method::POST,
                "/api/starter-tms/stloads/withdraw",
                Some("{}"),
            ),
            (Method::POST, "/api/starter-tms/stloads/close", Some("{}")),
            (
                Method::POST,
                "/api/starter-tms/observability/events",
                Some("{}"),
            ),
            (
                Method::GET,
                "/api/starter-tms/observability/diagnostics?company_name=Acme",
                None,
            ),
        ];

        for (method, uri, body) in allowed {
            let status = response_status(method, uri, body, 120).await;
            assert_ne!(status, StatusCode::NOT_FOUND, "{uri}");
        }

        for uri in [
            "/api/starter-tms/push",
            "/api/starter-tms/load-boards",
            "/api/starter-tms/tracking/provider",
            "/api/starter-tms/documents/raw-storage",
            "/api/starter-tms/tasks",
            "/api/starter-tms/loads",
            "/api/starter-tms/how-to",
            "/api/starter-tms/feature-library",
            "/api/starter-tms/admin",
            "/api/starter-tms/provider-webhook",
            "/api/starter-tms/ibm",
            "/api/starter-tms/docker",
            "/api/starter-tms/deployment",
        ] {
            let status = response_status(Method::GET, uri, None, 120).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        }
    }

    #[test]
    fn unified_tms_open_review_removes_plan_entitlement_locks_from_customer_module_backends() {
        let loadboard = include_str!("loadboard.rs");
        let open_review_sections = [
            (
                "Places mileage",
                include_str!("places.rs"),
                "async fn distance_places_for_user",
                "fn normalize_place_input",
                &[
                    "require_starter_tms_entitlement",
                    "StarterTmsPremiumAction::Mileage",
                ][..],
            ),
            (
                "Documents Lite",
                include_str!("starter_documents.rs"),
                "async fn starter_documents_user",
                "async fn starter_document_rows",
                &[
                    "require_starter_tms_entitlement",
                    "StarterTmsPremiumAction::DocumentUpload",
                ][..],
            ),
            (
                "Follow-ups Lite",
                include_str!("starter_followups.rs"),
                "async fn starter_followups_user",
                "async fn starter_followup_load_rows",
                &[
                    "require_starter_tms_entitlement",
                    "StarterTmsPremiumAction::FollowUpsLite",
                ][..],
            ),
            (
                "Tracking Lite",
                include_str!("starter_tracking.rs"),
                "async fn get_starter_tracking",
                "async fn starter_tracking_rows",
                &[
                    "require_starter_tms_entitlement",
                    "StarterTmsPremiumAction::TrackingLite",
                ][..],
            ),
            (
                "Starter-created load handoff snapshot",
                loadboard,
                "async fn get_starter_stloads_snapshot",
                "async fn push_starter_stloads_load",
                &[
                    "require_starter_tms_entitlement",
                    "StarterTmsPremiumAction::StloadsPush",
                ][..],
            ),
            (
                "Starter-created STLoads queue actions",
                loadboard,
                "async fn enqueue_starter_stloads_load",
                "async fn mutate_starter_stloads_load_action",
                &[
                    "require_starter_tms_entitlement",
                    "StarterTmsPremiumAction::StloadsPush",
                ][..],
            ),
            (
                "Starter-created STLoads lifecycle actions",
                loadboard,
                "async fn mutate_starter_stloads_load_action",
                "fn starter_stloads_queue_route",
                &[
                    "require_starter_tms_entitlement",
                    "StarterTmsPremiumAction::StloadsPush",
                ][..],
            ),
            (
                "Starter-created load creation",
                loadboard,
                "async fn create_load(",
                "fn create_load_is_starter_tms_request",
                &[
                    "require_starter_tms_entitlement",
                    "StarterTmsPremiumAction::CreateLoad",
                ][..],
            ),
        ];

        for (label, source, start, end, forbidden_terms) in open_review_sections {
            let section = source_section(source, start, end);
            for forbidden in forbidden_terms {
                assert!(
                    !section.contains(forbidden),
                    "{label} still has plan-level lock {forbidden}"
                );
            }
        }
    }

    #[test]
    fn unified_tms_batch24_backend_enforcement_inventory_is_documented() {
        let docs = include_str!("../../../apiroutes.md");

        assert!(docs.contains("Unified Batch 24 backend enforcement route contract"));
        for required in [
            "GET /api/auth/session",
            "GET /api/dashboard",
            "GET /api/operations/command-center",
            "GET /api/search",
            "GET /api/loadboard/loads",
            "POST /api/loadboard/loads",
            "GET /api/loadboard/search",
            "POST /api/loadboard/stloads/push?load_id={load_id}",
            "GET /api/loadboard/loads/tracking",
            "GET /api/ltl/orders",
            "GET /api/starter-tms/documents",
            "POST /api/starter-tms/documents",
            "GET /api/starter-tms/stloads",
            "POST /api/starter-tms/stloads/push",
            "GET /api/places/autocomplete",
            "GET /api/places/distance",
            "GET /api/admin/integrations",
            "GET /api/admin/compliance",
            "GET /api/admin/audit",
        ] {
            assert!(
                docs.contains(required),
                "missing Batch 24 route doc {required}"
            );
        }

        for required_control in [
            "authenticated Saber session",
            "company scope",
            "route permission",
            "x-sabertms-csrf",
            "idempotency-key",
            "rate limit",
            "audit evidence",
            "stable redacted errors",
            "correlation id",
            "no plan-level feature entitlement locks",
            "development@sabertechlogistics.com",
        ] {
            assert!(
                docs.contains(required_control),
                "missing Batch 24 control doc {required_control}"
            );
        }
    }

    #[tokio::test]
    async fn task_api_routes_require_authentication_before_task_data_access() {
        let id = Uuid::from_u128(1);
        let routes = [
            (
                "GET /api/tasks",
                Method::GET,
                "/api/tasks".to_string(),
                None,
            ),
            (
                "POST /api/tasks",
                Method::POST,
                "/api/tasks".to_string(),
                Some(r#"{"title":"Call carrier","task_type":"load_follow_up"}"#),
            ),
            (
                "GET /api/tasks/:id",
                Method::GET,
                format!("/api/tasks/{id}"),
                None,
            ),
            (
                "PATCH /api/tasks/:id",
                Method::PATCH,
                format!("/api/tasks/{id}"),
                Some(r#"{"status":"in_progress","updated_at":"2026-05-26T12:00:00Z"}"#),
            ),
            (
                "GET /api/tasks/:id/comments",
                Method::GET,
                format!("/api/tasks/{id}/comments"),
                None,
            ),
            (
                "POST /api/tasks/:id/comments",
                Method::POST,
                format!("/api/tasks/{id}/comments"),
                Some(r#"{"body":"Called carrier"}"#),
            ),
            (
                "GET /api/tasks/:id/activity",
                Method::GET,
                format!("/api/tasks/{id}/activity"),
                None,
            ),
            (
                "GET /api/tasks/:id/attachments",
                Method::GET,
                format!("/api/tasks/{id}/attachments"),
                None,
            ),
            (
                "POST /api/tasks/:id/attachments",
                Method::POST,
                format!("/api/tasks/{id}/attachments"),
                Some(
                    r#"{"file_name":"pod.pdf","content_type":"application/pdf","size_bytes":123,"virus_scan_status":"clean","storage_key":"tasks/pod.pdf"}"#,
                ),
            ),
            (
                "GET /api/tasks/:id/attachments/:attachment_id/download",
                Method::GET,
                format!("/api/tasks/{id}/attachments/{id}/download"),
                None,
            ),
            (
                "DELETE /api/tasks/:id/attachments/:attachment_id",
                Method::DELETE,
                format!("/api/tasks/{id}/attachments/{id}"),
                None,
            ),
            (
                "GET /api/tasks/workload",
                Method::GET,
                "/api/tasks/workload".to_string(),
                None,
            ),
            (
                "GET /api/tasks/service-level-widgets",
                Method::GET,
                "/api/tasks/service-level-widgets".to_string(),
                None,
            ),
            (
                "POST /api/tasks/bulk/review",
                Method::POST,
                "/api/tasks/bulk/review".to_string(),
                Some(
                    r#"{"action":"status","task_ids":["00000000-0000-0000-0000-000000000001"],"status":"done"}"#,
                ),
            ),
            (
                "GET /api/tasks/notification-preferences",
                Method::GET,
                "/api/tasks/notification-preferences".to_string(),
                None,
            ),
            (
                "PUT /api/tasks/notification-preferences",
                Method::PUT,
                "/api/tasks/notification-preferences".to_string(),
                Some(
                    r#"{"in_app_enabled":true,"email_enabled":false,"sms_enabled":false,"quiet_hours_start":null,"quiet_hours_end":null,"timezone":"America/New_York","kinds":["assignments","mentions"]}"#,
                ),
            ),
            (
                "GET /api/tasks/notifications",
                Method::GET,
                "/api/tasks/notifications".to_string(),
                None,
            ),
            (
                "PATCH /api/tasks/notifications/:id/read",
                Method::PATCH,
                format!("/api/tasks/notifications/{id}/read"),
                None,
            ),
            (
                "PATCH /api/tasks/notifications/:id/unread",
                Method::PATCH,
                format!("/api/tasks/notifications/{id}/unread"),
                None,
            ),
            (
                "POST /api/tasks/notifications/run-due",
                Method::POST,
                "/api/tasks/notifications/run-due".to_string(),
                None,
            ),
            (
                "GET /api/tasks/templates",
                Method::GET,
                "/api/tasks/templates".to_string(),
                None,
            ),
            (
                "POST /api/tasks/templates",
                Method::POST,
                "/api/tasks/templates".to_string(),
                Some(
                    r#"{"name":"Load follow up","title_template":"Call carrier","task_type":"load_follow_up","priority":"normal"}"#,
                ),
            ),
            (
                "PATCH /api/tasks/templates/:id",
                Method::PATCH,
                format!("/api/tasks/templates/{id}"),
                Some(r#"{"priority":"high"}"#),
            ),
            (
                "DELETE /api/tasks/templates/:id",
                Method::DELETE,
                format!("/api/tasks/templates/{id}"),
                None,
            ),
            (
                "POST /api/tasks/templates/:id/create-task",
                Method::POST,
                format!("/api/tasks/templates/{id}/create-task"),
                Some(
                    r#"{"related_type":"load","related_id":"00000000-0000-0000-0000-000000000001"}"#,
                ),
            ),
            (
                "GET /api/tasks/recurrences",
                Method::GET,
                "/api/tasks/recurrences".to_string(),
                None,
            ),
            (
                "POST /api/tasks/recurrences",
                Method::POST,
                "/api/tasks/recurrences".to_string(),
                Some(
                    r#"{"template_id":"00000000-0000-0000-0000-000000000001","cadence":"daily","timezone":"America/New_York"}"#,
                ),
            ),
            (
                "PATCH /api/tasks/recurrences/:id",
                Method::PATCH,
                format!("/api/tasks/recurrences/{id}"),
                Some(r#"{"paused":false}"#),
            ),
            (
                "POST /api/tasks/recurrences/:id/pause",
                Method::POST,
                format!("/api/tasks/recurrences/{id}/pause"),
                Some(r#"{"reason":"operator requested"}"#),
            ),
            (
                "POST /api/tasks/recurrences/run-due",
                Method::POST,
                "/api/tasks/recurrences/run-due".to_string(),
                None,
            ),
            (
                "POST /api/tasks/import/validate",
                Method::POST,
                "/api/tasks/import/validate".to_string(),
                Some(
                    r#"{"rows":[{"row_number":1,"title":"Call carrier","task_type":"load_follow_up"}]}"#,
                ),
            ),
            (
                "GET /api/tasks/loads/:load_id/tasks",
                Method::GET,
                format!("/api/tasks/loads/{id}/tasks"),
                None,
            ),
            (
                "POST /api/tasks/loads/:load_id/tasks",
                Method::POST,
                format!("/api/tasks/loads/{id}/tasks"),
                Some(r#"{"issue_kind":"closeout_blocker","title":"Call carrier"}"#),
            ),
            (
                "GET /api/tasks/loads/:load_id/blockers",
                Method::GET,
                format!("/api/tasks/loads/{id}/blockers"),
                None,
            ),
            (
                "GET /api/tasks/loadboard/:loadboard_event_id/tasks",
                Method::GET,
                format!("/api/tasks/loadboard/{id}/tasks"),
                None,
            ),
            (
                "POST /api/tasks/loadboard/:loadboard_event_id/retry",
                Method::POST,
                format!("/api/tasks/loadboard/{id}/retry"),
                Some(
                    r#"{"task_id":"00000000-0000-0000-0000-000000000001","retry_action":"retry_publish"}"#,
                ),
            ),
        ];

        for (label, method, uri, body) in routes {
            let response = test_api_app(500)
                .oneshot(route_request(method, &uri, body))
                .await
                .expect("task auth response");
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{label}");
            assert_eq!(
                response.headers().get(header::CONTENT_TYPE),
                Some(&header::HeaderValue::from_static("application/json")),
                "{label}"
            );
            let body = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("task auth body");
            let json: serde_json::Value =
                serde_json::from_slice(&body).expect("task auth json body");
            assert_eq!(json["error"], "authentication_required", "{label}");
        }
    }

    #[tokio::test]
    async fn malformed_route_parameters_are_rejected_at_the_route_boundary() {
        let cases = [
            (Method::GET, "/api/search/quality?hours=bad"),
            (Method::GET, "/api/loadboard/search?q=SBR&limit=bad"),
            (Method::POST, "/api/loadboard/stloads/push?load_id=bad"),
            (Method::GET, "/api/customers/not-a-uuid"),
            (Method::PUT, "/api/search/views/not-a-uuid"),
            (Method::PUT, "/api/search/alerts/not-a-uuid"),
        ];

        for (method, uri) in cases {
            let body = uri
                .contains("/views/")
                .then(view_body)
                .or_else(|| uri.contains("/alerts/").then(alert_body));
            let status = response_status(method, uri, body, 120).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        }
    }

    #[tokio::test]
    async fn unauthenticated_search_is_rate_limited_before_provider_work() {
        let app = test_api_app(1);
        let first = app
            .clone()
            .oneshot(route_request(Method::GET, "/api/search?q=SBR", None))
            .await
            .expect("first search response")
            .status();
        let second = app
            .oneshot(route_request(Method::GET, "/api/search?q=SBR", None))
            .await
            .expect("second search response")
            .status();

        assert_eq!(first, StatusCode::UNAUTHORIZED);
        assert_eq!(second, StatusCode::TOO_MANY_REQUESTS);
    }

    #[test]
    fn unified_tms_batch26_backend_acceptance_gate_keeps_boundaries_fail_closed() {
        let routes = include_str!("../../../apiroutes.md");
        let config_source = include_str!("../config.rs");
        let loadboard_source = include_str!("loadboard.rs");
        let places_source = include_str!("places.rs");
        let starter_settings_source = include_str!("starter_settings.rs");
        let batch26_routes = routes
            .split("Unified Batch 26 final acceptance gate route inventory")
            .nth(1)
            .and_then(|section| {
                section
                    .split("Unified product registry future-gating contract")
                    .next()
            })
            .expect("Batch 26 route docs");

        assert!(routes.contains("Unified Batch 26 final acceptance gate route inventory"));
        assert!(config_source.contains("REQUIRED_STLOADS_CODE_ENGINE_TARGET"));
        assert!(config_source.contains(
            "https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/"
        ));
        assert!(config_source.contains("validate_required_stloads_code_engine_target"));
        assert!(
            config_source.contains("STLoads target must be exactly the approved Code Engine URL")
        );
        assert!(loadboard_source.contains("fn starter_stloads_target_guard"));
        assert!(loadboard_source.contains("require_starter_tms_broker_readiness"));
        assert!(loadboard_source.contains("starter_tms_stloads_target_invalid"));
        assert!(loadboard_source.contains("STARTER_STLOADS_CSRF_TOKEN"));
        assert!(loadboard_source.contains("idempotency_key"));

        for required in [
            "pub async fn require_starter_tms_broker_readiness",
            "starter_tms_broker_readiness_required",
            "legal_business_name_required",
            "mc_number_required",
            "boc3_filing_required",
            "fmcsa_profile_required",
            "kyc_certification_required",
        ] {
            assert!(
                starter_settings_source.contains(required),
                "broker readiness gate missing {required}"
            );
        }

        for required in [
            "places_api_key_unconfigured",
            "places_provider_unavailable",
            "places_distance_unavailable",
            "places_distance_rate_limited",
            "invalid_places_distance_request",
            "normalize_distance_endpoint",
            "google_routes_response_to_place_distance",
        ] {
            assert!(
                places_source.contains(required),
                "Places safe failure contract missing {required}"
            );
        }

        for forbidden in [
            "stripe_secret",
            "stripe_sk_",
            "provider_payload_json",
            "raw_sql_error",
            "docker push ",
            "git push origin",
            "ibmcloud login",
        ] {
            assert!(
                !batch26_routes.to_ascii_lowercase().contains(forbidden),
                "Batch 26 route docs leaked {forbidden}"
            );
        }
    }

    async fn response_status(
        method: Method,
        uri: &str,
        body: Option<&'static str>,
        rate_limit: u32,
    ) -> StatusCode {
        let builder = Request::builder().method(method).uri(uri);

        test_api_app(rate_limit)
            .oneshot(route_request_from_builder(builder, body))
            .await
            .expect("route response")
            .status()
    }

    fn test_api_app(rate_limit: u32) -> Router {
        let state = test_state(rate_limit);
        Router::new()
            .nest("/api", api_routes(state.clone()))
            .with_state(state)
    }

    fn route_request(method: Method, uri: &str, body: Option<&'static str>) -> Request<Body> {
        let builder = Request::builder().method(method).uri(uri);
        route_request_from_builder(builder, body)
    }

    fn route_request_from_builder(
        mut builder: axum::http::request::Builder,
        body: Option<&'static str>,
    ) -> Request<Body> {
        if body.is_some() {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
        }

        builder
            .body(Body::from(body.unwrap_or_default()))
            .expect("valid route integration request")
    }

    fn source_section<'a>(source: &'a str, start: &str, end: &str) -> &'a str {
        source
            .split(start)
            .nth(1)
            .unwrap_or_else(|| panic!("missing section start {start}"))
            .split(end)
            .next()
            .unwrap_or_else(|| panic!("missing section end {end}"))
    }

    fn test_state(rate_limit: u32) -> AppState {
        AppState {
            config: AppConfig {
                bind_addr: SocketAddr::from(([127, 0, 0, 1], 3000)),
                database_url: None,
                database_schema: None,
                run_migrations: false,
                cookie_secure: false,
                loadboard_base_url: DEFAULT_LOADBOARD_BASE_URL.to_string(),
                public_base_url: None,
                database_secret_ref: None,
                session_secret_ref: None,
                stloads_secret_ref: None,
                stloads_provider_enabled: true,
                operations_freeze_mode: false,
                google_maps_api_key: None,
                safer_web_api_key: None,
                code_engine_app_name: None,
                code_engine_project: None,
                code_engine_region: None,
                sabertech_admin_password: None,
                dev_admin_password: None,
            },
            db: None,
            search_rate_limiter: RateLimiter::new(rate_limit, Duration::from_secs(60)),
            loadboard_client: LoadboardClient::new(DEFAULT_LOADBOARD_BASE_URL, None),
        }
    }

    fn view_body() -> &'static str {
        r#"{"name":"Dispatch","query":"SBR","scope":"loads","filters":{},"sort":"updated_desc","pinned":false,"is_default":false}"#
    }

    fn recent_body() -> &'static str {
        r#"{"query":"SBR","scope":"loads","filters":{},"sort":"updated_desc"}"#
    }

    fn alert_body() -> &'static str {
        r#"{"name":"Entered","query":"SBR","scope":"loads","filters":{},"enabled":true}"#
    }

    fn operations_exception_body() -> &'static str {
        r#"{"source_module":"tracking","source_route":"/tracking","related_record_type":"load","related_record_id":"00000000-0000-0000-0000-000000000001","severity":"high","owner":"Dispatcher","reason_code":"late_delivery","reason":"Late delivery risk","blocking_status":"open_blocker","next_action":"Call carrier"}"#
    }

    fn operations_exception_action_body() -> &'static str {
        r#"{"owner":"Dispatcher","reason_code":"late_delivery","reason":"Late delivery risk","next_action":"Call carrier"}"#
    }
}
