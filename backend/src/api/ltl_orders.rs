use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch, post, put},
    Json, Router,
};
use chrono::{DateTime, Duration, NaiveDate, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::{
    api::{
        auth::{api_error, require_user, AuthUser},
        permissions::has_permission,
    },
    state::AppState,
};

const LTL_ORDERS_VIEW: &str = "ltl.orders.view";
const LTL_ORDERS_CREATE: &str = "ltl.orders.create";
const LTL_ORDERS_EDIT: &str = "ltl.orders.edit";
const LTL_ORDERS_REPLAY: &str = "ltl.orders.replay";
const LTL_ORDERS_RATE: &str = "ltl.orders.rate";
const LTL_ORDERS_SELECT_CARRIER: &str = "ltl.orders.select_carrier";
const LTL_ORDERS_TENDER: &str = "ltl.orders.tender";
const LTL_ORDERS_APPOINTMENTS: &str = "ltl.orders.appointments";
const LTL_ORDERS_DOCUMENTS: &str = "ltl.orders.documents";
const LTL_ORDERS_TRACKING: &str = "ltl.orders.tracking";
const LTL_ORDERS_BILLING: &str = "ltl.orders.billing";
const LTL_ORDERS_CLAIMS: &str = "ltl.orders.claims";
const LTL_ORDERS_EXCEPTIONS: &str = "ltl.orders.exceptions";
const LTL_ORDERS_CUSTOMER_VISIBILITY: &str = "ltl.orders.customer_visibility";
const LTL_ORDERS_NOTIFICATIONS: &str = "ltl.orders.notifications";
const LTL_ORDERS_IMPORT: &str = "ltl.orders.import";
const LTL_ORDERS_EXPORT: &str = "ltl.orders.export";
const LTL_ORDERS_AUDIT: &str = "ltl.orders.audit";
const LTL_ORDERS_ADMIN: &str = "ltl.orders.admin";
const LTL_ORDERS_CANCEL: &str = "ltl.orders.cancel";
const LTL_ORDERS_PROVIDER_OPERATIONS: &str = "ltl.orders.provider_operations";
const LTL_ORDERS_ACCOUNTING_AUDIT: &str = "ltl.orders.accounting_audit";
const LTL_ORDERS_DISPUTE_MANAGEMENT: &str = "ltl.orders.dispute_management";
const LTL_ORDERS_CLOSEOUT: &str = "ltl.orders.closeout";
const SEARCH_ADMIN: &str = "search.admin";
const LTL_CSRF_HEADER: &str = "x-sabertms-csrf";
const LTL_CSRF_TOKEN: &str = "ltl-orders.v1";
const LTL_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const LTL_IDEMPOTENCY_REPLAY_HEADER: &str = "x-sabertms-idempotency-replay";
const LTL_IDEMPOTENCY_TTL_HOURS: i32 = 24;

pub fn ltl_order_routes() -> Router<AppState> {
    Router::new()
        .route("/orders", get(list_ltl_orders).post(create_ltl_order))
        .route("/orders/rates", post(rate_ltl_orders))
        .route("/orders/export", get(export_ltl_orders))
        .route(
            "/orders/saved-views",
            get(list_ltl_saved_views).put(upsert_ltl_saved_view),
        )
        .route(
            "/orders/saved-views/:view_id",
            get(get_ltl_saved_view).delete(delete_ltl_saved_view),
        )
        .route("/orders/bulk", post(apply_ltl_bulk_action))
        .route("/orders/bulk/export", post(export_ltl_bulk_orders))
        .route("/orders/bulk/print", post(print_ltl_bulk_orders))
        .route(
            "/orders/production-acceptance",
            get(get_ltl_production_acceptance),
        )
        .route(
            "/orders/production-acceptance/signoff",
            post(signoff_ltl_production_acceptance),
        )
        .route("/orders/data-quality", get(get_ltl_data_quality_dashboard))
        .route(
            "/orders/data-quality/bulk-review",
            post(review_ltl_data_quality_bulk),
        )
        .route(
            "/orders/freeze-readiness",
            get(get_ltl_global_freeze_readiness),
        )
        .route("/orders/quotes/:quote_id/convert", post(convert_ltl_quote))
        .route(
            "/orders/:order_id",
            get(get_ltl_order_detail).patch(update_ltl_order),
        )
        .route("/orders/:order_id/cancel", post(cancel_ltl_order))
        .route("/orders/:order_id/replay-runs", post(create_ltl_replay_run))
        .route(
            "/orders/:order_id/lifecycle-transitions",
            post(create_ltl_lifecycle_transition),
        )
        .route(
            "/orders/:order_id/manual-quotes",
            get(list_ltl_manual_quotes).post(create_ltl_manual_quote),
        )
        .route(
            "/orders/:order_id/manual-quotes/:manual_quote_id/select",
            post(select_ltl_manual_quote),
        )
        .route("/orders/:order_id/quotes/request", post(request_ltl_quote))
        .route("/orders/:order_id/quotes/compare", get(compare_ltl_quotes))
        .route("/orders/:order_id/quotes/audit", get(list_ltl_quote_audit))
        .route(
            "/orders/:order_id/quotes/:quote_id/select",
            post(select_ltl_quote),
        )
        .route(
            "/orders/:order_id/quotes/:quote_id/expire",
            post(expire_ltl_quote),
        )
        .route(
            "/orders/:order_id/quotes/:quote_id/reject",
            post(reject_ltl_quote),
        )
        .route(
            "/orders/:order_id/quotes/:quote_id/requote",
            post(requote_ltl_quote),
        )
        .route(
            "/orders/:order_id/carrier-selection",
            post(select_ltl_order_carrier),
        )
        .route("/orders/:order_id/tenders", post(create_ltl_tender))
        .route(
            "/orders/:order_id/tenders/:tender_id/retry",
            post(retry_ltl_tender),
        )
        .route(
            "/orders/:order_id/appointments",
            get(list_ltl_appointments).post(create_ltl_appointment),
        )
        .route(
            "/orders/:order_id/appointments/:appointment_id",
            patch(update_ltl_appointment),
        )
        .route(
            "/orders/:order_id/appointments/:appointment_id/confirm",
            post(confirm_ltl_appointment),
        )
        .route(
            "/orders/:order_id/appointments/:appointment_id/cancel",
            post(cancel_ltl_appointment),
        )
        .route(
            "/orders/:order_id/documents",
            get(list_ltl_documents).post(link_ltl_document),
        )
        .route(
            "/orders/:order_id/documents/generate",
            post(generate_ltl_document),
        )
        .route(
            "/orders/:order_id/labels",
            get(list_ltl_labels).post(record_ltl_label),
        )
        .route(
            "/orders/:order_id/tracking-events",
            get(list_ltl_tracking_events).post(create_ltl_tracking_event),
        )
        .route(
            "/orders/:order_id/billing-readiness",
            get(get_ltl_billing_readiness),
        )
        .route(
            "/orders/:order_id/billing-handoff",
            post(create_ltl_billing_handoff),
        )
        .route(
            "/orders/:order_id/accessorials",
            get(list_ltl_accessorial_controls).post(create_ltl_accessorial_control),
        )
        .route(
            "/orders/:order_id/accessorials/:accessorial_id/approve",
            post(approve_ltl_accessorial_control),
        )
        .route(
            "/orders/:order_id/accessorials/:accessorial_id/reject",
            post(reject_ltl_accessorial_control),
        )
        .route(
            "/orders/:order_id/accessorials/:accessorial_id/dispute",
            post(dispute_ltl_accessorial_control),
        )
        .route(
            "/orders/:order_id/accessorials/:accessorial_id/evidence",
            post(upload_ltl_accessorial_evidence),
        )
        .route(
            "/orders/:order_id/accessorials/:accessorial_id/provider-evidence",
            post(record_ltl_accessorial_provider_evidence),
        )
        .route(
            "/orders/:order_id/accessorials/:accessorial_id/customer-visible",
            get(get_ltl_accessorial_customer_visible),
        )
        .route(
            "/orders/:order_id/accessorials/:accessorial_id/billing-handoff",
            post(handoff_ltl_accessorial_billing),
        )
        .route(
            "/orders/:order_id/third-party-billing",
            get(get_ltl_third_party_billing).put(upsert_ltl_third_party_billing),
        )
        .route(
            "/orders/:order_id/third-party-billing/validate",
            post(validate_ltl_third_party_billing),
        )
        .route(
            "/orders/:order_id/third-party-billing/account-approval",
            post(approve_ltl_billing_account),
        )
        .route(
            "/orders/:order_id/third-party-billing/terms-override",
            post(override_ltl_billing_terms),
        )
        .route(
            "/orders/:order_id/customer-billing-rules",
            put(upsert_ltl_customer_billing_rule),
        )
        .route(
            "/orders/:order_id/customer-billing-rules/tax-surcharge",
            put(upsert_ltl_tax_surcharge_rule),
        )
        .route(
            "/orders/:order_id/customer-billing-rules/currency",
            put(upsert_ltl_currency_rule),
        )
        .route(
            "/orders/:order_id/customer-billing-rules/contact",
            put(upsert_ltl_billing_contact),
        )
        .route(
            "/orders/:order_id/carrier-invoice-audit",
            get(list_ltl_carrier_invoice_audits).post(create_ltl_carrier_invoice_audit),
        )
        .route(
            "/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/match",
            post(match_ltl_carrier_invoice_audit),
        )
        .route(
            "/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/variance-review",
            post(review_ltl_carrier_invoice_variance),
        )
        .route(
            "/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/approve",
            post(approve_ltl_carrier_invoice_audit),
        )
        .route(
            "/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/reject",
            post(reject_ltl_carrier_invoice_audit),
        )
        .route(
            "/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/dispute",
            post(dispute_ltl_carrier_invoice_audit),
        )
        .route(
            "/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/documents",
            post(link_ltl_carrier_invoice_document),
        )
        .route(
            "/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/export",
            get(export_ltl_carrier_invoice_audit),
        )
        .route(
            "/orders/:order_id/overcharge-disputes",
            get(list_ltl_overcharge_disputes).post(create_ltl_overcharge_dispute),
        )
        .route(
            "/orders/:order_id/overcharge-disputes/:dispute_id",
            patch(update_ltl_overcharge_dispute),
        )
        .route(
            "/orders/:order_id/overcharge-disputes/:dispute_id/submit",
            post(submit_ltl_overcharge_dispute),
        )
        .route(
            "/orders/:order_id/overcharge-disputes/:dispute_id/carrier-response",
            post(record_ltl_overcharge_carrier_response),
        )
        .route(
            "/orders/:order_id/overcharge-disputes/:dispute_id/accept",
            post(accept_ltl_overcharge_dispute),
        )
        .route(
            "/orders/:order_id/overcharge-disputes/:dispute_id/deny",
            post(deny_ltl_overcharge_dispute),
        )
        .route(
            "/orders/:order_id/overcharge-disputes/:dispute_id/escalate",
            post(escalate_ltl_overcharge_dispute),
        )
        .route(
            "/orders/:order_id/overcharge-disputes/:dispute_id/close",
            post(close_ltl_overcharge_dispute),
        )
        .route(
            "/orders/:order_id/overcharge-disputes/:dispute_id/documents",
            post(link_ltl_overcharge_dispute_document),
        )
        .route(
            "/orders/:order_id/customer-rebills",
            get(list_ltl_customer_rebills).post(create_ltl_customer_rebill),
        )
        .route(
            "/orders/:order_id/customer-rebills/:rebill_id/approval",
            post(decide_ltl_customer_rebill_approval),
        )
        .route(
            "/orders/:order_id/customer-rebills/:rebill_id/approve",
            post(approve_ltl_customer_rebill),
        )
        .route(
            "/orders/:order_id/customer-rebills/:rebill_id/reject",
            post(reject_ltl_customer_rebill),
        )
        .route(
            "/orders/:order_id/customer-rebills/:rebill_id/credit",
            post(record_ltl_customer_credit),
        )
        .route(
            "/orders/:order_id/customer-rebills/:rebill_id/customer-dispute",
            post(record_ltl_customer_rebill_dispute),
        )
        .route(
            "/orders/:order_id/customer-rebills/:rebill_id/invoice-adjustment",
            post(record_ltl_customer_invoice_adjustment),
        )
        .route(
            "/orders/:order_id/customer-rebills/:rebill_id/export",
            get(export_ltl_customer_rebill),
        )
        .route(
            "/orders/:order_id/delivery-receipts",
            get(list_ltl_delivery_receipts).post(create_ltl_delivery_receipt),
        )
        .route(
            "/orders/:order_id/pod/upload",
            post(upload_ltl_pod_document),
        )
        .route(
            "/orders/:order_id/pod/provider-ingestion",
            post(ingest_ltl_pod_provider_document),
        )
        .route(
            "/orders/:order_id/delivery-receipts/:receipt_id/review",
            post(review_ltl_delivery_receipt),
        )
        .route(
            "/orders/:order_id/osd-details",
            get(list_ltl_osd_details).post(create_ltl_osd_detail),
        )
        .route(
            "/orders/:order_id/osd-details/:osd_id/claim-link",
            post(link_ltl_osd_claim),
        )
        .route(
            "/orders/:order_id/osd-details/:osd_id/shortage",
            post(record_ltl_osd_shortage),
        )
        .route(
            "/orders/:order_id/osd-details/:osd_id/overage",
            post(record_ltl_osd_overage),
        )
        .route(
            "/orders/:order_id/osd-details/:osd_id/damage",
            post(record_ltl_osd_damage),
        )
        .route(
            "/orders/:order_id/osd-details/:osd_id/refusal",
            post(record_ltl_osd_refusal),
        )
        .route(
            "/orders/:order_id/osd-details/:osd_id/concealed-damage",
            post(record_ltl_osd_concealed_damage),
        )
        .route(
            "/orders/:order_id/reweigh-reclass",
            get(list_ltl_reweigh_reclass).post(create_ltl_reweigh_reclass),
        )
        .route(
            "/orders/:order_id/reweigh-reclass/packets",
            post(create_ltl_reweigh_reclass_packet),
        )
        .route(
            "/orders/:order_id/reweigh-reclass/packets/:packet_id/export",
            get(export_ltl_reweigh_reclass_packet),
        )
        .route(
            "/orders/:order_id/reweigh-reclass/:change_id/decision",
            post(decide_ltl_reweigh_reclass),
        )
        .route(
            "/orders/:order_id/reweigh-reclass/:change_id/dispute",
            post(dispute_ltl_reweigh_reclass),
        )
        .route(
            "/orders/:order_id/reweigh-reclass/:change_id/carrier-evidence",
            post(record_ltl_reweigh_reclass_carrier_evidence),
        )
        .route(
            "/orders/:order_id/reweigh-reclass/:change_id/customer-approval",
            post(record_ltl_reweigh_reclass_customer_approval),
        )
        .route(
            "/orders/:order_id/reweigh-reclass/:change_id/billing-impact",
            post(record_ltl_reweigh_reclass_billing_impact),
        )
        .route(
            "/orders/:order_id/reweigh-reclass/:change_id/document-packet",
            post(record_ltl_reweigh_reclass_document_packet),
        )
        .route(
            "/orders/:order_id/reweigh-reclass/:change_id/export",
            get(export_ltl_reweigh_reclass_change),
        )
        .route(
            "/orders/:order_id/claims",
            get(list_ltl_claims).post(create_ltl_claim),
        )
        .route(
            "/orders/:order_id/claims/:claim_id",
            patch(update_ltl_claim),
        )
        .route(
            "/orders/:order_id/claims/:claim_id/documents",
            post(attach_ltl_claim_document),
        )
        .route(
            "/orders/:order_id/exceptions",
            get(list_ltl_exceptions).post(create_ltl_exception),
        )
        .route(
            "/orders/:order_id/exceptions/:exception_id/escalations",
            post(escalate_ltl_exception),
        )
        .route(
            "/orders/:order_id/exceptions/:exception_id/resolution",
            post(resolve_ltl_exception),
        )
        .route("/orders/:order_id/pickup/request", post(request_ltl_pickup))
        .route("/orders/:order_id/pickup/confirm", post(confirm_ltl_pickup))
        .route(
            "/orders/:order_id/pickup/dock-ready",
            post(record_ltl_pickup_dock_ready),
        )
        .route(
            "/orders/:order_id/pickup/missed",
            post(record_ltl_pickup_missed),
        )
        .route(
            "/orders/:order_id/pickup/reschedule",
            post(reschedule_ltl_pickup),
        )
        .route(
            "/orders/:order_id/pickup/documents",
            get(list_ltl_pickup_documents).post(link_ltl_pickup_document),
        )
        .route(
            "/orders/:order_id/pickup/exceptions",
            post(create_ltl_pickup_exception),
        )
        .route(
            "/orders/:order_id/pickup/manifests",
            get(list_ltl_pickup_manifests).post(create_ltl_pickup_manifest),
        )
        .route(
            "/orders/:order_id/pickup/signoffs",
            get(list_ltl_pickup_signoffs).post(signoff_ltl_pickup),
        )
        .route(
            "/orders/:order_id/pickup/dock-events",
            get(list_ltl_pickup_dock_events).post(record_ltl_pickup_dock_event),
        )
        .route(
            "/orders/:order_id/pickup/appointments/:appointment_id/link",
            post(link_ltl_pickup_appointment),
        )
        .route(
            "/orders/:order_id/providers/credentials",
            get(get_ltl_provider_credentials).put(upsert_ltl_provider_credentials),
        )
        .route(
            "/orders/:order_id/providers/credentials/validate",
            post(validate_ltl_provider_credentials),
        )
        .route(
            "/orders/:order_id/providers/capabilities",
            get(get_ltl_provider_capabilities).put(upsert_ltl_provider_capabilities),
        )
        .route(
            "/orders/:order_id/providers/health",
            get(get_ltl_provider_health),
        )
        .route(
            "/orders/:order_id/providers/outages",
            post(record_ltl_provider_outage),
        )
        .route(
            "/orders/:order_id/providers/maintenance-windows",
            post(record_ltl_provider_maintenance_window),
        )
        .route(
            "/orders/:order_id/providers/account-mapping",
            put(upsert_ltl_provider_account_mapping),
        )
        .route(
            "/orders/:order_id/providers/edi/dispatch",
            post(dispatch_ltl_provider_edi),
        )
        .route(
            "/orders/:order_id/providers/edi/204",
            post(send_ltl_provider_edi_204),
        )
        .route(
            "/orders/:order_id/providers/edi/990/acknowledge",
            post(acknowledge_ltl_provider_tender),
        )
        .route(
            "/orders/:order_id/providers/edi/990/reject",
            post(reject_ltl_provider_tender),
        )
        .route(
            "/orders/:order_id/providers/api/tender/send",
            post(send_ltl_provider_api_tender),
        )
        .route(
            "/orders/:order_id/providers/api/tender/retry",
            post(retry_ltl_provider_api_tender),
        )
        .route(
            "/orders/:order_id/providers/api/tender/cancel",
            post(cancel_ltl_provider_tender),
        )
        .route(
            "/orders/:order_id/providers/api/tender/timeout",
            post(timeout_ltl_provider_tender),
        )
        .route(
            "/orders/:order_id/providers/tender/status-reconciliation",
            post(reconcile_ltl_provider_tender_status),
        )
        .route(
            "/orders/:order_id/providers/retry-queue",
            get(list_ltl_provider_retry_queue),
        )
        .route(
            "/orders/:order_id/providers/retry-queue/preview",
            post(preview_ltl_provider_retry),
        )
        .route(
            "/orders/:order_id/providers/retry-queue/execute",
            post(execute_ltl_provider_retry),
        )
        .route(
            "/orders/:order_id/providers/retry-queue/dead-letter",
            post(dead_letter_ltl_provider_retry),
        )
        .route(
            "/orders/:order_id/providers/retry-queue/manual-recovery",
            post(record_ltl_provider_manual_recovery),
        )
        .route(
            "/orders/:order_id/providers/retry-queue/replay",
            post(replay_ltl_provider_operation),
        )
        .route(
            "/orders/:order_id/providers/incidents",
            post(record_ltl_provider_incident),
        )
        .route(
            "/orders/:order_id/providers/events/inbound",
            post(ingest_ltl_provider_inbound_event),
        )
        .route(
            "/orders/:order_id/providers/polling",
            post(poll_ltl_provider_events),
        )
        .route(
            "/orders/:order_id/providers/tracking-sync",
            post(sync_ltl_provider_tracking),
        )
        .route(
            "/orders/:order_id/providers/status-reconciliation",
            post(reconcile_ltl_provider_status),
        )
        .route(
            "/orders/:order_id/providers/documents/ingest",
            post(ingest_ltl_provider_document),
        )
        .route(
            "/orders/:order_id/providers/labels/ingest",
            post(ingest_ltl_provider_label),
        )
        .route(
            "/orders/:order_id/providers/pod/ingest",
            post(ingest_ltl_provider_pod),
        )
        .route(
            "/orders/:order_id/providers/webhooks/:provider_key",
            post(ingest_ltl_provider_webhook),
        )
        .route(
            "/orders/:order_id/insurance-liability",
            get(get_ltl_insurance_liability).post(record_ltl_insurance_liability),
        )
        .route(
            "/orders/:order_id/insurance-liability/approval",
            post(approve_ltl_insurance_liability),
        )
        .route(
            "/orders/:order_id/insurance-liability/declared-value",
            put(update_ltl_declared_value),
        )
        .route(
            "/orders/:order_id/insurance-liability/carrier-liability",
            put(update_ltl_carrier_liability),
        )
        .route(
            "/orders/:order_id/insurance-liability/claim-exposure",
            get(get_ltl_claim_exposure),
        )
        .route(
            "/orders/:order_id/insurance-liability/settlement-approval",
            post(approve_ltl_settlement),
        )
        .route(
            "/orders/:order_id/restricted-commodities",
            put(update_ltl_restricted_commodities),
        )
        .route(
            "/orders/:order_id/high-value-controls",
            get(get_ltl_high_value_controls).put(upsert_ltl_high_value_controls),
        )
        .route(
            "/orders/:order_id/high-value-controls/approval",
            post(approve_ltl_high_value_controls),
        )
        .route(
            "/orders/:order_id/carrier-communications",
            post(create_ltl_carrier_communication),
        )
        .route(
            "/orders/:order_id/carrier-communications/:communication_id/response",
            post(record_ltl_carrier_communication_response),
        )
        .route(
            "/orders/:order_id/customer-notifications",
            post(create_ltl_customer_notification),
        )
        .route(
            "/orders/:order_id/customer-notifications/preview",
            post(preview_ltl_customer_notification),
        )
        .route(
            "/orders/:order_id/provider-notifications",
            post(create_ltl_provider_notification),
        )
        .route(
            "/orders/:order_id/notifications/retry",
            post(retry_ltl_notification),
        )
        .route(
            "/orders/:order_id/notifications/audit",
            get(list_ltl_notification_audit),
        )
        .route(
            "/orders/:order_id/margin-controls",
            get(get_ltl_margin_controls).patch(update_ltl_margin_controls),
        )
        .route(
            "/orders/:order_id/margin-controls/approval",
            post(approve_ltl_margin_controls),
        )
        .route(
            "/orders/:order_id/margin-controls/exception",
            post(record_ltl_margin_exception),
        )
        .route(
            "/orders/:order_id/margin-controls/restricted-rates",
            get(get_ltl_restricted_rates_visibility),
        )
        .route(
            "/orders/:order_id/margin-controls/cost-visibility",
            get(get_ltl_cost_visibility),
        )
        .route(
            "/orders/:order_id/margin-controls/sell-visibility",
            get(get_ltl_sell_visibility),
        )
        .route(
            "/orders/:order_id/margin-controls/export-redaction",
            post(record_ltl_margin_export_redaction),
        )
        .route(
            "/orders/:order_id/data-quality/remediate",
            post(remediate_ltl_data_quality_issue),
        )
        .route(
            "/orders/:order_id/provider-readiness",
            get(get_ltl_provider_readiness),
        )
        .route(
            "/orders/:order_id/accounting-readiness",
            get(get_ltl_accounting_readiness),
        )
        .route(
            "/orders/:order_id/route-mismatches",
            get(get_ltl_route_mismatches),
        )
        .route("/orders/:order_id/stale-events", get(get_ltl_stale_events))
        .route(
            "/orders/:order_id/missing-evidence",
            get(get_ltl_missing_evidence),
        )
        .route(
            "/orders/:order_id/release-blockers",
            get(get_ltl_release_blockers),
        )
        .route(
            "/orders/:order_id/closeout-checklist",
            get(get_ltl_closeout_checklist),
        )
        .route("/orders/:order_id/closeout", post(execute_ltl_closeout))
        .route(
            "/orders/:order_id/closeout/manager-override",
            post(override_ltl_closeout),
        )
        .route(
            "/orders/:order_id/closeout/reopen",
            post(reopen_ltl_closeout),
        )
        .route(
            "/orders/:order_id/freeze-readiness",
            get(get_ltl_order_freeze_readiness),
        )
        .route("/orders/:order_id/audit", get(list_ltl_audit_events))
}

#[derive(Debug, Deserialize, Default)]
pub struct LtlOrderListQuery {
    pub q: Option<String>,
    pub order: Option<String>,
    pub load: Option<String>,
    pub customer: Option<String>,
    pub shipper: Option<String>,
    pub consignee: Option<String>,
    pub carrier: Option<String>,
    pub pro: Option<String>,
    pub bol: Option<String>,
    pub po: Option<String>,
    pub date: Option<NaiveDate>,
    pub status: Option<String>,
    pub exception: Option<String>,
    pub billing_state: Option<String>,
    pub sort: Option<String>,
    pub limit: Option<i64>,
    pub cursor: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct NormalizedLtlOrderListQuery {
    q: Option<String>,
    order: Option<String>,
    load: Option<String>,
    customer: Option<String>,
    shipper: Option<String>,
    consignee: Option<String>,
    carrier: Option<String>,
    pro: Option<String>,
    bol: Option<String>,
    po: Option<String>,
    date: Option<NaiveDate>,
    status: Option<String>,
    exception: Option<String>,
    billing_state: Option<String>,
    sort: &'static str,
    order_by: &'static str,
    limit: i64,
    fetch_limit: i64,
    cursor: i64,
}

#[derive(Debug, Serialize)]
struct LtlOrderListResponse {
    rows: Vec<LtlOrderListRow>,
    limit: i64,
    next_cursor: Option<String>,
    sort: &'static str,
    filters: LtlOrderListAppliedFilters,
}

#[derive(Debug, Serialize)]
struct LtlOrderListAppliedFilters {
    q: Option<String>,
    order: Option<String>,
    load: Option<String>,
    customer: Option<String>,
    shipper: Option<String>,
    consignee: Option<String>,
    carrier: Option<String>,
    pro: Option<String>,
    bol: Option<String>,
    po: Option<String>,
    date: Option<NaiveDate>,
    status: Option<String>,
    exception: Option<String>,
    billing_state: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
struct LtlOrderListRow {
    id: Uuid,
    order_number: String,
    load_number: Option<String>,
    customer_name: String,
    shipper_name: String,
    consignee_name: String,
    carrier_name: Option<String>,
    pro_number: Option<String>,
    bol_number: Option<String>,
    po_number: Option<String>,
    origin_name: String,
    origin_city: Option<String>,
    origin_state: Option<String>,
    destination_name: String,
    destination_city: Option<String>,
    destination_state: Option<String>,
    pickup_at: Option<DateTime<Utc>>,
    delivery_eta_at: Option<DateTime<Utc>>,
    status: String,
    exception_state: String,
    billing_state: String,
    total_pieces: i32,
    total_weight_lbs: String,
    total_pallets: i32,
    freight_summary: Option<String>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlOrderCreateRequest {
    pub company_name: Option<String>,
    pub order_number: Option<String>,
    pub load_number: Option<String>,
    pub customer: LtlPartyInput,
    pub shipper: LtlPartyInput,
    pub consignee: LtlPartyInput,
    pub pickup_date: Option<NaiveDate>,
    pub delivery_date: Option<NaiveDate>,
    pub origin: LtlLocationInput,
    pub destination: LtlLocationInput,
    #[serde(default)]
    pub freight_lines: Vec<LtlFreightLineInput>,
    #[serde(default)]
    pub accessorials: Vec<LtlAccessorialInput>,
    #[serde(default)]
    pub references: Vec<LtlReferenceInput>,
    pub billing_terms: Option<String>,
    pub special_instructions: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlPartyInput {
    pub id: Option<Uuid>,
    pub name: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlLocationInput {
    pub name: String,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlFreightLineInput {
    pub pieces: i32,
    pub package_type: String,
    pub weight_lbs: f64,
    pub length_in: Option<f64>,
    pub width_in: Option<f64>,
    pub height_in: Option<f64>,
    pub nmfc: Option<String>,
    pub freight_class: String,
    pub commodity: String,
    #[serde(default)]
    pub stackable: bool,
    #[serde(default)]
    pub hazardous: bool,
    #[serde(default)]
    pub temperature_controlled: bool,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlAccessorialInput {
    pub code: String,
    pub label: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlReferenceInput {
    pub reference_type: String,
    pub value: String,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
struct NormalizedLtlOrderCreateRequest {
    company_name: String,
    order_number: Option<String>,
    load_number: Option<String>,
    customer: LtlPartyNormalized,
    shipper: LtlPartyNormalized,
    consignee: LtlPartyNormalized,
    pickup_at: DateTime<Utc>,
    delivery_eta_at: DateTime<Utc>,
    origin: LtlLocationNormalized,
    destination: LtlLocationNormalized,
    freight_lines: Vec<LtlFreightLineNormalized>,
    accessorials: Vec<LtlAccessorialNormalized>,
    references: Vec<LtlReferenceNormalized>,
    billing_terms: String,
    special_instructions: Option<String>,
    total_pieces: i32,
    total_weight_lbs: f64,
    total_pallets: i32,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
struct LtlPartyNormalized {
    id: Option<Uuid>,
    name: String,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
struct LtlLocationNormalized {
    name: String,
    city: Option<String>,
    state: Option<String>,
    postal_code: Option<String>,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
struct LtlFreightLineNormalized {
    pieces: i32,
    package_type: String,
    weight_lbs: f64,
    length_in: Option<f64>,
    width_in: Option<f64>,
    height_in: Option<f64>,
    nmfc: String,
    freight_class: String,
    commodity: String,
    stackable: bool,
    hazardous: bool,
    temperature_controlled: bool,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
struct LtlAccessorialNormalized {
    code: String,
    label: Option<String>,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
struct LtlReferenceNormalized {
    reference_type: String,
    value: String,
}

#[derive(Debug, Serialize, Clone)]
struct LtlOrderCreateResponse {
    id: Uuid,
    order_number: String,
    status: String,
    customer_name: String,
    shipper_name: String,
    consignee_name: String,
    pickup_at: DateTime<Utc>,
    delivery_eta_at: DateTime<Utc>,
    freight_line_count: usize,
    reference_count: usize,
    accessorial_count: usize,
    document_count: usize,
    audit_state: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlOrderUpdateRequest {
    pub expected_updated_at: DateTime<Utc>,
    pub reason: String,
    #[serde(default)]
    pub load_number: Option<Option<String>>,
    pub customer: Option<LtlPartyInput>,
    pub shipper: Option<LtlPartyInput>,
    pub consignee: Option<LtlPartyInput>,
    pub pickup_date: Option<NaiveDate>,
    pub delivery_date: Option<NaiveDate>,
    pub origin: Option<LtlLocationInput>,
    pub destination: Option<LtlLocationInput>,
    #[serde(default)]
    pub freight_lines: Option<Vec<LtlFreightLineInput>>,
    #[serde(default)]
    pub accessorials: Option<Vec<LtlAccessorialInput>>,
    #[serde(default)]
    pub references: Option<Vec<LtlReferenceInput>>,
    pub billing_terms: Option<String>,
    #[serde(default)]
    pub special_instructions: Option<Option<String>>,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
struct NormalizedLtlOrderUpdateRequest {
    expected_updated_at: DateTime<Utc>,
    reason: String,
    load_number: Option<String>,
    clear_load_number: bool,
    customer: Option<LtlPartyNormalized>,
    shipper: Option<LtlPartyNormalized>,
    consignee: Option<LtlPartyNormalized>,
    pickup_at: Option<DateTime<Utc>>,
    delivery_eta_at: Option<DateTime<Utc>>,
    origin: Option<LtlLocationNormalized>,
    destination: Option<LtlLocationNormalized>,
    freight_lines: Option<Vec<LtlFreightLineNormalized>>,
    accessorials: Option<Vec<LtlAccessorialNormalized>>,
    references: Option<Vec<LtlReferenceNormalized>>,
    billing_terms: Option<String>,
    special_instructions: Option<String>,
    clear_special_instructions: bool,
    total_pieces: Option<i32>,
    total_weight_lbs: Option<f64>,
    total_pallets: Option<i32>,
    redacted_fields: Vec<String>,
}

#[derive(Debug, Serialize)]
struct LtlOrderUpdateResponse {
    order_id: Uuid,
    order_number: String,
    status: String,
    updated_at: DateTime<Utc>,
    changed_fields: Vec<String>,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Serialize)]
struct LtlOrderDetailResponse {
    order: LtlOrderDetailOrder,
    sections: LtlOrderDetailSections,
    states: LtlOrderDetailStates,
    route: &'static str,
}

#[derive(Debug, Serialize, FromRow)]
struct LtlOrderDetailOrder {
    id: Uuid,
    order_number: String,
    load_number: Option<String>,
    customer_name: String,
    shipper_name: String,
    consignee_name: String,
    carrier_name: Option<String>,
    pro_number: Option<String>,
    bol_number: Option<String>,
    po_number: Option<String>,
    origin_name: String,
    origin_city: Option<String>,
    origin_state: Option<String>,
    destination_name: String,
    destination_city: Option<String>,
    destination_state: Option<String>,
    pickup_at: Option<DateTime<Utc>>,
    delivery_eta_at: Option<DateTime<Utc>>,
    status: String,
    billing_state: String,
    total_pieces: i32,
    total_weight_lbs: String,
    total_pallets: i32,
    freight_summary: Option<String>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlOrderDetailSections {
    shipper: LtlDetailSectionState,
    consignee: LtlDetailSectionState,
    carrier: LtlDetailSectionState,
    references: LtlDetailSectionState,
    pallets: LtlDetailSectionState,
    freight_class: LtlDetailSectionState,
    tracking: LtlDetailSectionState,
    documents: LtlDetailSectionState,
    billing: LtlDetailSectionState,
    claims: LtlDetailSectionState,
    exceptions: LtlDetailSectionState,
    audit: LtlDetailSectionState,
}

#[derive(Debug, Serialize)]
struct LtlDetailSectionState {
    state: &'static str,
    message: String,
    route: Option<String>,
}

#[derive(Debug, Serialize)]
struct LtlOrderDetailStates {
    restricted: bool,
    archived: bool,
    deleted_source_record: bool,
    provider_gaps: Vec<String>,
    permission_state: &'static str,
}

#[derive(Debug, Clone, FromRow, Serialize)]
struct LtlOrderEditSnapshot {
    id: Uuid,
    company_name: String,
    order_number: String,
    load_number: Option<String>,
    customer_id: Option<Uuid>,
    customer_name: String,
    shipper_id: Option<Uuid>,
    shipper_name: String,
    consignee_id: Option<Uuid>,
    consignee_name: String,
    origin_name: String,
    origin_city: Option<String>,
    origin_state: Option<String>,
    origin_postal_code: Option<String>,
    destination_name: String,
    destination_city: Option<String>,
    destination_state: Option<String>,
    destination_postal_code: Option<String>,
    pickup_at: Option<DateTime<Utc>>,
    delivery_eta_at: Option<DateTime<Utc>>,
    status: String,
    billing_state: String,
    total_pieces: i32,
    total_weight_lbs: String,
    total_pallets: i32,
    freight_summary: Option<String>,
    special_instructions: Option<String>,
    updated_at: DateTime<Utc>,
    tender_state: Option<String>,
    rate_state: Option<String>,
    claim_state: Option<String>,
    locked_document_count: i64,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlReplayRequest {
    pub company_name: Option<String>,
    pub operation: String,
    pub provider_reference: Option<String>,
    pub failed_correlation_id: Option<String>,
    pub reason: String,
    pub requester: Option<String>,
    pub approval_id: Option<String>,
    #[serde(default)]
    pub dry_run: bool,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
struct NormalizedLtlReplayRequest {
    company_name: String,
    operation: String,
    provider_reference: Option<String>,
    failed_correlation_id: Option<String>,
    reason: String,
    requester: Option<String>,
    approval_id: Option<String>,
    dry_run: bool,
    replay_targets: Vec<String>,
}

#[derive(Debug, Serialize)]
struct LtlReplayResponse {
    replay_run_id: Uuid,
    order_id: Uuid,
    operation: String,
    result_state: &'static str,
    duplicate_key: String,
    replay_correlation_id: String,
    dry_run: bool,
    duplicate_prevented: bool,
    partial_failure_recovery: bool,
    processed_count: i32,
    applied_count: i32,
    skipped_count: i32,
    failed_count: i32,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, FromRow)]
struct LtlReplayOrderSnapshot {
    id: Uuid,
    order_number: String,
}

#[derive(Debug)]
enum LtlIdempotencyClaim {
    Reserved(LtlIdempotencyReservation),
    Replay(Response),
}

#[derive(Debug)]
struct LtlIdempotencyReservation {
    id: Uuid,
}

#[derive(Debug, FromRow)]
struct LtlIdempotencyStoredResponse {
    request_hash: String,
    response_body: Option<Value>,
    http_status: Option<i32>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlLifecycleTransitionRequest {
    pub expected_updated_at: DateTime<Utc>,
    pub next_status: String,
    pub reason_code: Option<String>,
    pub reason_note: Option<String>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlOrderExecutionSnapshot {
    id: Uuid,
    company_name: String,
    order_number: String,
    status: String,
    billing_state: String,
    updated_at: DateTime<Utc>,
    rate_state: Option<String>,
    selected_quote_id: Option<Uuid>,
    selected_carrier: Option<String>,
    tender_state: Option<String>,
    confirmed_pickup_count: i64,
    delivered_event_count: i64,
    pod_document_count: i64,
    carrier_invoice_count: i64,
    required_document_missing_count: i64,
    unresolved_exception_count: i64,
    open_claim_blocker_count: i64,
    unapproved_accessorial_count: i64,
}

#[derive(Debug, Serialize)]
struct LtlLifecycleTransitionResponse {
    order_id: Uuid,
    order_number: String,
    previous_status: String,
    status: String,
    billing_state: String,
    updated_at: DateTime<Utc>,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlManualQuoteRequest {
    pub carrier_id: Option<Uuid>,
    pub carrier_name: String,
    pub service_level: String,
    pub linehaul_cents: i64,
    pub fuel_cents: i64,
    pub accessorial_cents: i64,
    pub customer_revenue_cents: i64,
    pub expires_at: Option<DateTime<Utc>>,
    pub transit_days: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlManualQuoteRow {
    id: Uuid,
    carrier_id: Option<Uuid>,
    carrier_name: String,
    service_level: String,
    linehaul_cents: i64,
    fuel_cents: i64,
    accessorial_cents: i64,
    total_cost_cents: i64,
    customer_revenue_cents: i64,
    margin_cents: i64,
    expires_at: Option<DateTime<Utc>>,
    transit_days: Option<i32>,
    notes: Option<String>,
    quote_state: String,
    selected_at: Option<DateTime<Utc>>,
    created_by: Option<String>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlManualQuotesResponse {
    rows: Vec<LtlManualQuoteOutput>,
    route: &'static str,
}

#[derive(Debug, Serialize)]
struct LtlManualQuoteOutput {
    id: Uuid,
    carrier_id: Option<Uuid>,
    carrier_name: String,
    service_level: String,
    linehaul_cents: Option<i64>,
    fuel_cents: Option<i64>,
    accessorial_cents: Option<i64>,
    total_cost_cents: Option<i64>,
    customer_revenue_cents: Option<i64>,
    margin_cents: Option<i64>,
    expires_at: Option<DateTime<Utc>>,
    transit_days: Option<i32>,
    notes: Option<String>,
    quote_state: String,
    selected_at: Option<DateTime<Utc>>,
    created_by: Option<String>,
    created_at: DateTime<Utc>,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
struct LtlManualQuoteMutationResponse {
    manual_quote_id: Uuid,
    order_id: Uuid,
    quote_state: String,
    rate_state: String,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlCarrierSelectionRequest {
    pub carrier_id: Option<Uuid>,
    pub carrier_name: Option<String>,
    #[serde(default)]
    pub manual_override: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
struct LtlCarrierSelectionResponse {
    order_id: Uuid,
    carrier_id: Option<Uuid>,
    carrier_name: String,
    status_available: &'static str,
    tender_state: String,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlTenderRequest {
    pub provider: Option<String>,
    pub tender_state: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlTenderRow {
    id: Uuid,
    tender_state: String,
    provider_handoff_state: String,
    carrier_id: Option<Uuid>,
    carrier_name: Option<String>,
    selected_quote_id: Option<Uuid>,
    retry_parent_tender_id: Option<Uuid>,
    attempt_number: i32,
    reason: Option<String>,
    created_by: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlTenderMutationResponse {
    tender_id: Uuid,
    order_id: Uuid,
    tender_state: String,
    provider_handoff_state: String,
    attempt_number: i32,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlAppointmentRequest {
    pub appointment_type: Option<String>,
    pub appointment_at: Option<DateTime<Utc>>,
    pub appointment_window_start: Option<DateTime<Utc>>,
    pub appointment_window_end: Option<DateTime<Utc>>,
    pub contact_name: Option<String>,
    pub contact_phone: Option<String>,
    pub confirmation_number: Option<String>,
    pub timezone: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlAppointmentRow {
    id: Uuid,
    appointment_type: String,
    appointment_at: Option<DateTime<Utc>>,
    appointment_window_start: Option<DateTime<Utc>>,
    appointment_window_end: Option<DateTime<Utc>>,
    contact_name: Option<String>,
    contact_phone: Option<String>,
    confirmation_number: Option<String>,
    status: String,
    created_by: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlAppointmentsResponse {
    rows: Vec<LtlAppointmentRow>,
    route: &'static str,
}

#[derive(Debug, Serialize)]
struct LtlAppointmentMutationResponse {
    appointment_id: Uuid,
    order_id: Uuid,
    status: String,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlDocumentRequest {
    pub document_id: Option<Uuid>,
    pub document_type: String,
    pub file_name: Option<String>,
    pub document_state: Option<String>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlDocumentRow {
    id: Uuid,
    document_id: Option<Uuid>,
    document_type: String,
    document_state: String,
    file_name: Option<String>,
    generated: bool,
    generated_by: Option<String>,
    generated_at: Option<DateTime<Utc>>,
    version: i32,
    export_state: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlDocumentsResponse {
    rows: Vec<LtlDocumentRow>,
    route: &'static str,
}

#[derive(Debug, Serialize)]
struct LtlDocumentMutationResponse {
    document_link_id: Uuid,
    order_id: Uuid,
    document_type: String,
    document_state: String,
    generation_state: String,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlTrackingEventRequest {
    pub event_type: String,
    pub source: Option<String>,
    pub event_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
    pub location_name: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub correlation_id: Option<String>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlTrackingEventRow {
    id: Uuid,
    event_type: String,
    source: String,
    event_at: DateTime<Utc>,
    notes: Option<String>,
    location_name: Option<String>,
    city: Option<String>,
    state: Option<String>,
    correlation_id: Option<String>,
    actor_email: Option<String>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlTrackingEventsResponse {
    rows: Vec<LtlTrackingEventRow>,
    route: &'static str,
}

#[derive(Debug, Serialize)]
struct LtlTrackingEventMutationResponse {
    tracking_event_id: Uuid,
    order_id: Uuid,
    event_type: String,
    tracking_status: String,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Serialize)]
struct LtlBillingReadinessResponse {
    order_id: Uuid,
    billing_state: String,
    blockers: Vec<String>,
    sensitive_financials_redacted: bool,
    route: &'static str,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlAuditEventRow {
    id: Uuid,
    route: String,
    operation: String,
    actor_email: Option<String>,
    correlation_id: Option<String>,
    idempotency_key: Option<String>,
    before_snapshot: Option<Value>,
    after_snapshot: Option<Value>,
    changed_fields: Value,
    redacted_fields: Value,
    metadata: Value,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlAuditEventsResponse {
    rows: Vec<LtlAuditEventRow>,
    route: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LtlRateRequest {
    pub order_id: Option<Uuid>,
    pub shipment: Option<LtlOrderCreateRequest>,
    pub provider: Option<String>,
    pub selected_rate_id: Option<String>,
    pub actor: Option<String>,
}

#[derive(Debug, Serialize, Clone)]
struct LtlRateOption {
    carrier: String,
    service_level: String,
    quote_id: String,
    rate_id: String,
    customer_total_cents: i64,
    carrier_cost_cents: i64,
    fuel_surcharge_cents: i64,
    accessorial_total_cents: i64,
    transit_days: i32,
    expires_at: DateTime<Utc>,
    accessorial_evidence: Value,
}

#[derive(Debug, Serialize)]
struct LtlRateResponse {
    request_id: Uuid,
    order_id: Option<Uuid>,
    state: &'static str,
    rates: Vec<LtlRateOption>,
    selected_rate_id: Option<String>,
    expires_at: DateTime<Utc>,
    source_responses: Value,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Deserialize)]
struct LtlOrderExportQuery {
    #[serde(flatten)]
    filters: LtlOrderListQuery,
    format: Option<String>,
}

#[derive(Debug, Serialize)]
struct LtlExportResponse {
    route: &'static str,
    format: String,
    row_count: usize,
    redacted_fields: Vec<&'static str>,
    rows: Vec<LtlOrderListRow>,
}

#[derive(Debug, Deserialize, Default)]
struct LtlSavedViewsQuery {
    role: Option<String>,
    include_shared: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
struct LtlSavedViewMutationRequest {
    view_id: String,
    label: String,
    #[serde(default = "default_ltl_saved_view_scope")]
    scope: String,
    #[serde(default)]
    filters: Value,
    #[serde(default)]
    sort: Option<String>,
    #[serde(default)]
    columns: Vec<String>,
    #[serde(default)]
    tab: Option<String>,
}

#[derive(Debug, Serialize)]
struct LtlSavedViewsResponse {
    route: &'static str,
    default_views: Vec<LtlSavedViewResponseItem>,
    custom_views: Vec<LtlSavedViewResponseItem>,
    reset_route: &'static str,
}

#[derive(Debug, Serialize)]
struct LtlSavedViewMutationResponse {
    route: &'static str,
    view: LtlSavedViewResponseItem,
}

#[derive(Debug, Serialize)]
struct LtlSavedViewDeleteResponse {
    route: &'static str,
    view_id: String,
    deleted: bool,
}

#[derive(Debug, Clone, Serialize)]
struct LtlSavedViewResponseItem {
    view_id: String,
    label: String,
    scope: String,
    filters: Value,
    sort: String,
    columns: Vec<String>,
    tab: String,
    system: bool,
}

#[derive(Debug, FromRow)]
struct LtlSavedViewRecord {
    view_id: String,
    label: String,
    scope: String,
    filters: Value,
    sort: String,
    columns: Value,
    tab: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct LtlCancellationApiRequest {
    reason_code: String,
    reason_note: Option<String>,
    carrier: Option<String>,
    tender_id: Option<String>,
    pickup_confirmation: Option<String>,
    disposition_evidence: Option<String>,
    #[serde(default)]
    return_required: bool,
    actor: Option<String>,
}

#[derive(Debug, Serialize)]
struct LtlCancellationApiResponse {
    order_id: Uuid,
    previous_status: String,
    status: &'static str,
    stage: &'static str,
    carrier_notification_state: &'static str,
    tender_id: Option<String>,
    pickup_confirmation: Option<String>,
    return_required: bool,
    billing_state: &'static str,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct LtlBillingHandoffRequest {
    override_reason: Option<String>,
    accounting_correlation_id: Option<String>,
    actor: Option<String>,
}

#[derive(Debug, Serialize)]
struct LtlBillingHandoffResponse {
    order_id: Uuid,
    handoff_id: String,
    billing_state: &'static str,
    blockers: Vec<String>,
    override_applied: bool,
    accounting_correlation_id: Option<String>,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct LtlClaimRequest {
    claim_type: String,
    status: Option<String>,
    #[serde(default)]
    document_ids: Vec<Uuid>,
    deadline_at: Option<DateTime<Utc>>,
    delivery_receipt_id: Option<String>,
    settlement_cents: Option<i64>,
    notes: Option<String>,
    actor: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct LtlClaimDocumentRequest {
    document_id: Uuid,
    document_type: Option<String>,
    file_name: Option<String>,
    evidence_type: Option<String>,
}

#[derive(Debug, FromRow)]
struct LtlClaimStateRecord {
    id: Uuid,
    claim_id: Option<String>,
    claim_state: String,
    osd_state: String,
    reweigh_reclass_state: String,
    delivery_receipt_state: String,
    evidence_document_ids: Vec<Uuid>,
    deadline_at: Option<DateTime<Utc>>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlClaimResponseItem {
    id: Uuid,
    claim_id: String,
    claim_type: String,
    status: String,
    osd_state: String,
    reweigh_reclass_state: String,
    delivery_receipt_state: String,
    evidence_document_ids: Vec<Uuid>,
    deadline_at: Option<DateTime<Utc>>,
    billing_blocker: bool,
    updated_at: DateTime<Utc>,
}

impl From<LtlClaimStateRecord> for LtlClaimResponseItem {
    fn from(row: LtlClaimStateRecord) -> Self {
        let claim_type = if row.osd_state != "none" {
            "osd"
        } else if row.reweigh_reclass_state != "none" {
            "reweigh_reclass"
        } else if row.delivery_receipt_state != "not_received" {
            "delivery_receipt"
        } else {
            "claim"
        };
        let billing_blocker = !matches!(row.claim_state.as_str(), "none" | "resolved" | "closed");
        Self {
            id: row.id,
            claim_id: row
                .claim_id
                .unwrap_or_else(|| format!("claim-{}", row.id.simple())),
            claim_type: claim_type.to_string(),
            status: row.claim_state.clone(),
            osd_state: row.osd_state,
            reweigh_reclass_state: row.reweigh_reclass_state,
            delivery_receipt_state: row.delivery_receipt_state,
            evidence_document_ids: row.evidence_document_ids,
            deadline_at: row.deadline_at,
            billing_blocker,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, Serialize)]
struct LtlClaimsResponse {
    rows: Vec<LtlClaimResponseItem>,
    route: &'static str,
}

#[derive(Debug, Serialize)]
struct LtlClaimMutationResponse {
    order_id: Uuid,
    claim_id: String,
    status: String,
    billing_state: &'static str,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct LtlExceptionRequest {
    exception_type: String,
    owner: String,
    reason: String,
    severity: Option<String>,
    due_at: Option<DateTime<Utc>>,
    #[serde(default)]
    customer_visible: bool,
    actor: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct LtlExceptionEscalationRequest {
    owner: String,
    reason: String,
    severity: Option<String>,
    due_at: Option<DateTime<Utc>>,
    actor: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct LtlExceptionResolutionRequest {
    resolution: String,
    actor: Option<String>,
}

#[derive(Debug, FromRow)]
struct LtlExceptionEventRecord {
    id: Uuid,
    notes: Option<String>,
    event_at: DateTime<Utc>,
    actor_email: Option<String>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlExceptionResponseItem {
    exception_id: Uuid,
    exception_type: String,
    owner: String,
    reason: String,
    severity: String,
    due_at: Option<DateTime<Utc>>,
    state: String,
    customer_visible: bool,
    event_at: DateTime<Utc>,
    actor_email: Option<String>,
}

#[derive(Debug, Serialize)]
struct LtlExceptionsResponse {
    rows: Vec<LtlExceptionResponseItem>,
    route: &'static str,
}

#[derive(Debug, Serialize)]
struct LtlExceptionMutationResponse {
    order_id: Uuid,
    exception_id: Uuid,
    state: String,
    billing_state: &'static str,
    audit_state: &'static str,
    route: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct LtlBulkActionApiRequest {
    action: String,
    #[serde(default)]
    order_ids: Vec<Uuid>,
    #[serde(default)]
    preview: bool,
    #[serde(default)]
    confirmed: bool,
    owner: Option<String>,
    status: Option<String>,
    actor: Option<String>,
}

#[derive(Debug, Serialize)]
struct LtlBulkActionApiResult {
    order_id: Uuid,
    state: &'static str,
    reason: Option<String>,
}

#[derive(Debug, Serialize)]
struct LtlBulkActionApiResponse {
    route: &'static str,
    action: String,
    preview: bool,
    confirmed: bool,
    total: usize,
    succeeded: usize,
    failed: usize,
    state: &'static str,
    results: Vec<LtlBulkActionApiResult>,
    audit_state: &'static str,
}

#[derive(Debug, Serialize)]
struct LtlProductionAcceptanceResponse {
    route: &'static str,
    state: &'static str,
    blockers: Vec<String>,
    evidence: Value,
}

#[derive(Debug, Deserialize, Serialize, Clone, Default)]
struct LtlQuoteLifecycleRequest {
    carrier_name: Option<String>,
    service_level: Option<String>,
    customer_total_cents: Option<i64>,
    carrier_cost_cents: Option<i64>,
    fuel_surcharge_cents: Option<i64>,
    accessorial_total_cents: Option<i64>,
    transit_days: Option<i32>,
    expires_at: Option<DateTime<Utc>>,
    provider: Option<String>,
    guaranteed_service: Option<bool>,
    volume_quote: Option<bool>,
    dimensional_rating: Option<bool>,
    linear_feet: Option<f64>,
    lane_reliability_score: Option<i32>,
    customer_approval: Option<String>,
    shipment: Option<LtlOrderCreateRequest>,
    reason: Option<String>,
    actor: Option<String>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlQuoteLifecycleRow {
    id: Uuid,
    order_id: Option<Uuid>,
    quote_id: String,
    quote_state: String,
    carrier_name: String,
    service_level: String,
    customer_total_cents: i64,
    carrier_cost_cents: i64,
    fuel_surcharge_cents: i64,
    accessorial_total_cents: i64,
    transit_days: Option<i32>,
    expires_at: Option<DateTime<Utc>>,
    provider_state: String,
    approval_state: String,
    guaranteed_service: bool,
    volume_quote: bool,
    dimensional_rating: bool,
    linear_feet: Option<f64>,
    lane_reliability_score: Option<i32>,
    converted_order_id: Option<Uuid>,
    metadata: Value,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlQuoteLifecycleListResponse {
    route: &'static str,
    rows: Vec<LtlQuoteLifecycleRow>,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
struct LtlQuoteLifecycleMutationResponse {
    route: &'static str,
    order_id: Option<Uuid>,
    quote_id: String,
    quote_state: String,
    converted_order_id: Option<Uuid>,
    blockers: Vec<String>,
    audit_state: &'static str,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Deserialize, Serialize, Clone, Default)]
struct LtlPickupExecutionRequest {
    appointment_at: Option<DateTime<Utc>>,
    appointment_window_start: Option<DateTime<Utc>>,
    appointment_window_end: Option<DateTime<Utc>>,
    timezone: Option<String>,
    contact_name: Option<String>,
    contact_phone: Option<String>,
    confirmation_number: Option<String>,
    carrier_name: Option<String>,
    manifest_id: Option<Uuid>,
    document_id: Option<Uuid>,
    document_type: Option<String>,
    reason: Option<String>,
    dock_event_type: Option<String>,
    signoff_state: Option<String>,
    notes: Option<String>,
    actor: Option<String>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlPickupExecutionEventRow {
    id: Uuid,
    event_type: String,
    event_state: String,
    appointment_id: Option<Uuid>,
    manifest_id: Option<Uuid>,
    document_id: Option<Uuid>,
    reason: Option<String>,
    timezone: String,
    occurred_at: DateTime<Utc>,
    actor_email: Option<String>,
    metadata: Value,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlPickupExecutionListResponse {
    route: &'static str,
    rows: Vec<LtlPickupExecutionEventRow>,
}

#[derive(Debug, Serialize)]
struct LtlPickupExecutionMutationResponse {
    route: &'static str,
    order_id: Uuid,
    event_id: Uuid,
    event_type: String,
    event_state: String,
    appointment_id: Option<Uuid>,
    tracking_status: Option<String>,
    billing_state: Option<String>,
    blockers: Vec<String>,
    audit_state: &'static str,
}

#[derive(Debug, Deserialize, Serialize, Clone, Default)]
struct LtlProviderGovernanceRequest {
    provider_key: Option<String>,
    provider_name: Option<String>,
    account_reference: Option<String>,
    credential_secret_ref: Option<String>,
    credential_state: Option<String>,
    capability_state: Option<String>,
    health_state: Option<String>,
    outage_state: Option<String>,
    maintenance_window_start: Option<DateTime<Utc>>,
    maintenance_window_end: Option<DateTime<Utc>>,
    capabilities: Option<Value>,
    account_mapping: Option<Value>,
    credential_fingerprint: Option<String>,
    reason: Option<String>,
    actor: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone, Default)]
struct LtlProviderOperationRequest {
    provider_key: Option<String>,
    operation_state: Option<String>,
    provider_correlation_id: Option<String>,
    provider_request_id: Option<String>,
    provider_response_state: Option<String>,
    retry_parent_operation_id: Option<Uuid>,
    failure_class: Option<String>,
    provider_event_id: Option<String>,
    event_type: Option<String>,
    event_at: Option<DateTime<Utc>>,
    document_id: Option<Uuid>,
    document_type: Option<String>,
    file_name: Option<String>,
    timeout_at: Option<DateTime<Utc>>,
    next_retry_at: Option<DateTime<Utc>>,
    reason: Option<String>,
    signature: Option<String>,
    attachment_safe: Option<bool>,
    allow_duplicate: Option<bool>,
    allow_stale: Option<bool>,
    sanitized_payload: Option<Value>,
    response_summary: Option<Value>,
    actor: Option<String>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlProviderAccountRow {
    id: Uuid,
    provider_key: String,
    provider_name: String,
    account_reference: String,
    credential_state: String,
    capability_state: String,
    health_state: String,
    outage_state: String,
    maintenance_window_start: Option<DateTime<Utc>>,
    maintenance_window_end: Option<DateTime<Utc>>,
    capabilities: Value,
    account_mapping: Value,
    credential_fingerprint: Option<String>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlProviderOperationRow {
    id: Uuid,
    provider_key: String,
    operation_family: String,
    operation_type: String,
    operation_state: String,
    provider_correlation_id: Option<String>,
    provider_request_id: Option<String>,
    provider_response_state: Option<String>,
    retry_parent_operation_id: Option<Uuid>,
    attempt_number: i32,
    failure_class: Option<String>,
    payload_hash: Option<String>,
    response_summary: Value,
    duplicate_key: Option<String>,
    timeout_at: Option<DateTime<Utc>>,
    next_retry_at: Option<DateTime<Utc>>,
    dead_letter_reason: Option<String>,
    manual_recovery_reason: Option<String>,
    actor_email: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlProviderAccountResponse {
    route: &'static str,
    order_id: Uuid,
    rows: Vec<LtlProviderAccountRow>,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
struct LtlProviderOperationListResponse {
    route: &'static str,
    order_id: Uuid,
    rows: Vec<LtlProviderOperationRow>,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
struct LtlProviderMutationResponse {
    route: &'static str,
    order_id: Uuid,
    provider_key: String,
    operation_id: Option<Uuid>,
    operation_family: String,
    operation_type: String,
    operation_state: String,
    failure_class: Option<String>,
    retry_required: bool,
    manual_fallback_available: bool,
    blockers: Vec<String>,
    audit_state: &'static str,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Deserialize, Serialize, Clone, Default)]
struct LtlEnterpriseControlRequest {
    actor: Option<String>,
    reason: Option<String>,
    control_state: Option<String>,
    evidence: Option<Value>,
    issue_type: Option<String>,
    remediation_action: Option<String>,
    duplicate_key: Option<String>,
    allow_duplicate: Option<bool>,
    declared_value_cents: Option<i64>,
    carrier_liability_cents: Option<i64>,
    excess_insurance_cents: Option<i64>,
    high_value_threshold_cents: Option<i64>,
    approval_state: Option<String>,
    approved_by: Option<String>,
    carrier: Option<String>,
    carrier_supports_high_value: Option<bool>,
    required_document_ids: Option<Vec<Uuid>>,
    restricted_commodity: Option<bool>,
    settlement_cents: Option<i64>,
    notification_event: Option<String>,
    recipient_scope: Option<String>,
    template_id: Option<String>,
    provider_state: Option<String>,
    notification_id: Option<Uuid>,
    communication_id: Option<Uuid>,
    retry_of: Option<Uuid>,
    margin_impact_cents: Option<i64>,
    redaction_applied: Option<bool>,
    manager_override: Option<bool>,
    override_reason: Option<String>,
    route_docs_complete: Option<bool>,
    evidence_current: Option<bool>,
    owner_approved: Option<bool>,
    release_blockers: Option<i32>,
    visual_checks_passed: Option<bool>,
    accessibility_passed: Option<bool>,
    smoke_evidence: Option<bool>,
    accounting_ready: Option<bool>,
    provider_ready: Option<bool>,
    closeout_complete: Option<bool>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlEnterpriseControlRow {
    id: Uuid,
    order_id: Option<Uuid>,
    control_domain: String,
    control_type: String,
    control_state: String,
    route: String,
    actor_email: Option<String>,
    reason: Option<String>,
    blockers: Value,
    evidence: Value,
    redacted_fields: Value,
    duplicate_key: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlEnterpriseControlListResponse {
    route: &'static str,
    order_id: Option<Uuid>,
    control_domain: &'static str,
    rows: Vec<LtlEnterpriseControlRow>,
    summary: Value,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
struct LtlEnterpriseControlMutationResponse {
    route: &'static str,
    order_id: Option<Uuid>,
    control_id: Uuid,
    control_domain: String,
    control_type: String,
    control_state: String,
    blockers: Vec<String>,
    audit_state: &'static str,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Deserialize, Serialize, Clone, Default)]
struct LtlAccessorialControlRequest {
    accessorial_id: Option<Uuid>,
    accessorial_code: Option<String>,
    accessorial_label: Option<String>,
    accessorial_state: Option<String>,
    accessorial_cents: Option<i64>,
    evidence_document_ids: Option<Vec<Uuid>>,
    photo_ids: Option<Vec<Uuid>>,
    provider_key: Option<String>,
    provider_evidence: Option<Value>,
    customer_visible: Option<bool>,
    billing_handoff_state: Option<String>,
    approval_state: Option<String>,
    approved_by: Option<String>,
    dispute_reason: Option<String>,
    actor: Option<String>,
    reason: Option<String>,
    duplicate_key: Option<String>,
    allow_duplicate: Option<bool>,
    evidence: Option<Value>,
    redaction_applied: Option<bool>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlAccessorialControlRow {
    id: Uuid,
    order_id: Uuid,
    accessorial_code: String,
    accessorial_label: String,
    accessorial_state: String,
    accessorial_cents: Option<i64>,
    billing_handoff_state: String,
    customer_visible: bool,
    blockers: Value,
    evidence: Value,
    redacted_fields: Value,
    actor_email: Option<String>,
    reason: Option<String>,
    duplicate_key: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlAccessorialControlListResponse {
    route: &'static str,
    order_id: Uuid,
    rows: Vec<LtlAccessorialControlRow>,
    summary: Value,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
struct LtlAccessorialControlMutationResponse {
    route: &'static str,
    order_id: Uuid,
    accessorial_id: Uuid,
    accessorial_code: String,
    accessorial_state: String,
    billing_handoff_state: String,
    blockers: Vec<String>,
    audit_state: &'static str,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Deserialize, Serialize, Clone, Default)]
struct LtlBillingControlRequest {
    billing_terms: Option<String>,
    payer: Option<String>,
    billing_account: Option<String>,
    third_party_payer: Option<String>,
    customer_authorized: Option<bool>,
    carrier_billing_required: Option<bool>,
    invoice_recipient: Option<String>,
    remittance_profile: Option<String>,
    tax_jurisdiction: Option<String>,
    surcharge_visibility: Option<String>,
    currency: Option<String>,
    billing_contact_name: Option<String>,
    billing_contact_email: Option<String>,
    restricted_note_redacted: Option<bool>,
    approval_state: Option<String>,
    approved_by: Option<String>,
    override_reason: Option<String>,
    actor: Option<String>,
    reason: Option<String>,
    duplicate_key: Option<String>,
    allow_duplicate: Option<bool>,
    evidence: Option<Value>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlBillingControlRow {
    id: Uuid,
    order_id: Uuid,
    control_type: String,
    billing_terms: Option<String>,
    payer: Option<String>,
    billing_account: Option<String>,
    third_party_payer: Option<String>,
    invoice_recipient: Option<String>,
    remittance_profile: Option<String>,
    tax_jurisdiction: Option<String>,
    surcharge_visibility: Option<String>,
    currency: Option<String>,
    billing_contact_name: Option<String>,
    billing_contact_email: Option<String>,
    validation_state: String,
    approval_state: String,
    blockers: Value,
    evidence: Value,
    redacted_fields: Value,
    actor_email: Option<String>,
    reason: Option<String>,
    duplicate_key: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlBillingControlListResponse {
    route: &'static str,
    order_id: Uuid,
    rows: Vec<LtlBillingControlRow>,
    summary: Value,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
struct LtlBillingControlMutationResponse {
    route: &'static str,
    order_id: Uuid,
    control_id: Uuid,
    control_type: String,
    billing_terms: Option<String>,
    validation_state: String,
    approval_state: String,
    blockers: Vec<String>,
    audit_state: &'static str,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Deserialize, Serialize, Clone, Default)]
struct LtlCarrierInvoiceAuditRequest {
    invoice_audit_id: Option<Uuid>,
    invoice_id: Option<Uuid>,
    carrier: Option<String>,
    carrier_invoice_cents: Option<i64>,
    selected_quote_cents: Option<i64>,
    quoted_total_cents: Option<i64>,
    tender_cents: Option<i64>,
    accessorial_cents: Option<i64>,
    fuel_cents: Option<i64>,
    reweigh_reclass_cents: Option<i64>,
    detention_cents: Option<i64>,
    storage_cents: Option<i64>,
    guaranteed_service_cents: Option<i64>,
    approved_override_cents: Option<i64>,
    variance_threshold_cents: Option<i64>,
    invoice_state: Option<String>,
    manager_approval_state: Option<String>,
    approved_by: Option<String>,
    lock_state: Option<String>,
    document_ids: Option<Vec<Uuid>>,
    matched_invoice: Option<bool>,
    actor: Option<String>,
    reason: Option<String>,
    duplicate_key: Option<String>,
    allow_duplicate: Option<bool>,
    evidence: Option<Value>,
    redaction_applied: Option<bool>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlCarrierInvoiceAuditControlRow {
    id: Uuid,
    order_id: Uuid,
    invoice_id: Uuid,
    carrier: String,
    control_type: String,
    invoice_state: String,
    carrier_invoice_cents: i64,
    selected_quote_cents: i64,
    tender_cents: Option<i64>,
    accessorial_cents: i64,
    fuel_cents: i64,
    reweigh_reclass_cents: i64,
    detention_cents: i64,
    storage_cents: i64,
    guaranteed_service_cents: i64,
    approved_override_cents: i64,
    expected_total_cents: i64,
    variance_cents: i64,
    overcharge_cents: i64,
    undercharge_cents: i64,
    variance_state: String,
    manager_approval_state: String,
    lock_state: String,
    document_ids: Vec<Uuid>,
    blockers: Value,
    evidence: Value,
    redacted_fields: Value,
    actor_email: Option<String>,
    reason: Option<String>,
    duplicate_key: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlCarrierInvoiceAuditListResponse {
    route: &'static str,
    order_id: Uuid,
    rows: Vec<LtlCarrierInvoiceAuditControlRow>,
    summary: Value,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
struct LtlCarrierInvoiceAuditMutationResponse {
    route: &'static str,
    order_id: Uuid,
    invoice_audit_id: Uuid,
    invoice_id: Uuid,
    invoice_state: String,
    variance_state: String,
    expected_total_cents: i64,
    variance_cents: i64,
    overcharge_cents: i64,
    undercharge_cents: i64,
    billing_state: &'static str,
    blockers: Vec<String>,
    audit_state: &'static str,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Deserialize, Serialize, Clone, Default)]
struct LtlOverchargeDisputeRequest {
    dispute_id: Option<Uuid>,
    carrier_invoice_audit_id: Option<Uuid>,
    invoice_id: Option<Uuid>,
    carrier: Option<String>,
    dispute_amount_cents: Option<i64>,
    deadline: Option<String>,
    submitted_at: Option<DateTime<Utc>>,
    dispute_state: Option<String>,
    status: Option<String>,
    status_note: Option<String>,
    carrier_response_state: Option<String>,
    carrier_response_cents: Option<i64>,
    escalation_state: Option<String>,
    accounting_hold_state: Option<String>,
    document_ids: Option<Vec<Uuid>>,
    provider_evidence: Option<Value>,
    actor: Option<String>,
    reason: Option<String>,
    duplicate_key: Option<String>,
    allow_duplicate: Option<bool>,
    evidence: Option<Value>,
    redaction_applied: Option<bool>,
    deadline_override_reason: Option<String>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlOverchargeDisputeControlRow {
    id: Uuid,
    order_id: Uuid,
    carrier_invoice_audit_id: Option<Uuid>,
    invoice_id: Option<Uuid>,
    carrier: Option<String>,
    dispute_state: String,
    dispute_amount_cents: i64,
    deadline: Option<String>,
    submitted_at: Option<DateTime<Utc>>,
    carrier_response_state: String,
    carrier_response_cents: Option<i64>,
    escalation_state: String,
    accounting_hold_state: String,
    document_ids: Vec<Uuid>,
    provider_evidence: Value,
    blockers: Value,
    evidence: Value,
    redacted_fields: Value,
    actor_email: Option<String>,
    reason: Option<String>,
    duplicate_key: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlOverchargeDisputeListResponse {
    route: &'static str,
    order_id: Uuid,
    rows: Vec<LtlOverchargeDisputeControlRow>,
    summary: Value,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
struct LtlOverchargeDisputeMutationResponse {
    route: &'static str,
    order_id: Uuid,
    dispute_id: Uuid,
    invoice_id: Option<Uuid>,
    dispute_state: String,
    dispute_amount_cents: i64,
    accounting_hold_state: String,
    blockers: Vec<String>,
    audit_state: &'static str,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Deserialize, Serialize, Clone, Default)]
struct LtlCustomerRebillRequest {
    rebill_id: Option<Uuid>,
    invoice_id: Option<Uuid>,
    source_type: Option<String>,
    carrier_cost_delta_cents: Option<i64>,
    customer_rebill_cents: Option<i64>,
    credit_cents: Option<i64>,
    adjustment_cents: Option<i64>,
    approval_state: Option<String>,
    approved_by: Option<String>,
    approval_note: Option<String>,
    customer_dispute_state: Option<String>,
    customer_visibility_state: Option<String>,
    customer_visible: Option<bool>,
    notification_state: Option<String>,
    document_ids: Option<Vec<Uuid>>,
    linked_overcharge_dispute_id: Option<Uuid>,
    linked_claim_id: Option<String>,
    actor: Option<String>,
    reason: Option<String>,
    duplicate_key: Option<String>,
    allow_duplicate: Option<bool>,
    evidence: Option<Value>,
    redaction_applied: Option<bool>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlCustomerRebillControlRow {
    id: Uuid,
    order_id: Uuid,
    invoice_id: Option<Uuid>,
    source_type: String,
    control_type: String,
    carrier_cost_delta_cents: i64,
    customer_rebill_cents: i64,
    credit_cents: i64,
    adjustment_cents: i64,
    approval_state: String,
    customer_dispute_state: String,
    customer_visibility_state: String,
    notification_state: String,
    release_state: String,
    document_ids: Vec<Uuid>,
    linked_overcharge_dispute_id: Option<Uuid>,
    linked_claim_id: Option<String>,
    blockers: Value,
    evidence: Value,
    redacted_fields: Value,
    actor_email: Option<String>,
    reason: Option<String>,
    duplicate_key: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlCustomerRebillListResponse {
    route: &'static str,
    order_id: Uuid,
    rows: Vec<LtlCustomerRebillControlRow>,
    summary: Value,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
struct LtlCustomerRebillMutationResponse {
    route: &'static str,
    order_id: Uuid,
    rebill_id: Uuid,
    invoice_id: Option<Uuid>,
    source_type: String,
    approval_state: String,
    customer_rebill_cents: i64,
    credit_cents: i64,
    adjustment_cents: i64,
    release_state: String,
    blockers: Vec<String>,
    audit_state: &'static str,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Deserialize, Serialize, Clone, Default)]
struct LtlPodOsdControlRequest {
    receipt_id: Option<Uuid>,
    document_id: Option<Uuid>,
    pod_document_id: Option<Uuid>,
    document_ids: Option<Vec<Uuid>>,
    photo_ids: Option<Vec<Uuid>>,
    provider_key: Option<String>,
    provider_evidence: Option<Value>,
    receipt_state: Option<String>,
    signer: Option<String>,
    signature_time: Option<DateTime<Utc>>,
    delivery_condition: Option<String>,
    notation: Option<String>,
    review_state: Option<String>,
    review_reason: Option<String>,
    quarantined: Option<bool>,
    contradictory: Option<bool>,
    customer_visible: Option<bool>,
    osd_id: Option<Uuid>,
    osd_type: Option<String>,
    carrier: Option<String>,
    pieces_affected: Option<i32>,
    description: Option<String>,
    liability_notes: Option<String>,
    claim_id: Option<String>,
    actor: Option<String>,
    reason: Option<String>,
    duplicate_key: Option<String>,
    allow_duplicate: Option<bool>,
    evidence: Option<Value>,
    redaction_applied: Option<bool>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlPodOsdControlRow {
    id: Uuid,
    order_id: Uuid,
    control_type: String,
    receipt_state: Option<String>,
    review_state: Option<String>,
    osd_type: Option<String>,
    claim_id: Option<String>,
    document_ids: Vec<Uuid>,
    photo_ids: Vec<Uuid>,
    provider_key: Option<String>,
    customer_visible: bool,
    blockers: Value,
    evidence: Value,
    redacted_fields: Value,
    actor_email: Option<String>,
    reason: Option<String>,
    duplicate_key: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlPodOsdControlListResponse {
    route: &'static str,
    order_id: Uuid,
    rows: Vec<LtlPodOsdControlRow>,
    summary: Value,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
struct LtlPodOsdControlMutationResponse {
    route: &'static str,
    order_id: Uuid,
    control_id: Uuid,
    control_type: String,
    receipt_state: Option<String>,
    osd_type: Option<String>,
    claim_id: Option<String>,
    billing_state: &'static str,
    blockers: Vec<String>,
    audit_state: &'static str,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Deserialize, Serialize, Clone, Default)]
struct LtlReweighReclassControlRequest {
    change_id: Option<Uuid>,
    packet_id: Option<Uuid>,
    change_type: Option<String>,
    carrier: Option<String>,
    original_weight_lbs: Option<i64>,
    revised_weight_lbs: Option<i64>,
    original_class: Option<String>,
    revised_class: Option<String>,
    carrier_invoice_delta_cents: Option<i64>,
    quote_delta_cents: Option<i64>,
    customer_rebill_cents: Option<i64>,
    claim_impact_cents: Option<i64>,
    margin_impact_cents: Option<i64>,
    approval_state: Option<String>,
    approved_by: Option<String>,
    dispute_state: Option<String>,
    customer_approval_state: Option<String>,
    document_ids: Option<Vec<Uuid>>,
    carrier_evidence: Option<Value>,
    customer_visible: Option<bool>,
    accounting_sync_state: Option<String>,
    actor: Option<String>,
    reason: Option<String>,
    duplicate_key: Option<String>,
    allow_duplicate: Option<bool>,
    evidence: Option<Value>,
    redaction_applied: Option<bool>,
}

#[derive(Debug, Serialize, FromRow, Clone)]
struct LtlReweighReclassControlRow {
    id: Uuid,
    order_id: Uuid,
    control_type: String,
    change_type: String,
    carrier: Option<String>,
    original_weight_lbs: Option<i64>,
    revised_weight_lbs: Option<i64>,
    original_class: Option<String>,
    revised_class: Option<String>,
    carrier_invoice_delta_cents: Option<i64>,
    quote_delta_cents: Option<i64>,
    customer_rebill_cents: Option<i64>,
    claim_impact_cents: Option<i64>,
    margin_impact_cents: Option<i64>,
    approval_state: String,
    dispute_state: String,
    customer_approval_state: String,
    accounting_sync_state: String,
    document_ids: Vec<Uuid>,
    customer_visible: bool,
    blockers: Value,
    evidence: Value,
    redacted_fields: Value,
    actor_email: Option<String>,
    reason: Option<String>,
    duplicate_key: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct LtlReweighReclassControlListResponse {
    route: &'static str,
    order_id: Uuid,
    rows: Vec<LtlReweighReclassControlRow>,
    summary: Value,
    redacted_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
struct LtlReweighReclassControlMutationResponse {
    route: &'static str,
    order_id: Uuid,
    change_id: Uuid,
    control_type: String,
    change_type: String,
    approval_state: String,
    dispute_state: String,
    customer_approval_state: String,
    billing_state: &'static str,
    carrier_invoice_delta_cents: Option<i64>,
    customer_rebill_cents: Option<i64>,
    claim_impact_cents: Option<i64>,
    margin_impact_cents: Option<i64>,
    blockers: Vec<String>,
    audit_state: &'static str,
    redacted_fields: Vec<&'static str>,
}

async fn list_ltl_orders(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LtlOrderListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !can_view_ltl_orders(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let normalized = normalize_ltl_order_list_query(query);
    let mut rows = match fetch_ltl_order_rows(db, &company_name, &normalized).await {
        Ok(rows) => rows,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_orders_query_failed"),
    };

    let next_cursor = if rows.len() as i64 > normalized.limit {
        rows.truncate(normalized.limit as usize);
        Some((normalized.cursor + normalized.limit).to_string())
    } else {
        None
    };

    Json(LtlOrderListResponse {
        rows,
        limit: normalized.limit,
        next_cursor,
        sort: normalized.sort,
        filters: normalized.applied_filters(),
    })
    .into_response()
}

async fn rate_ltl_orders(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LtlRateRequest>,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_rate_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = ltl_require_csrf(&headers) {
        return response;
    }
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if request
        .provider
        .as_deref()
        .is_some_and(|provider| matches!(provider.trim(), "none" | "disabled" | "unavailable"))
    {
        return api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "ltl_rating_source_unavailable",
        );
    }
    if request.order_id.is_none() && request.shipment.is_none() {
        return api_error(StatusCode::BAD_REQUEST, "ltl_rating_input_required");
    }

    let payload = json!({"request": request});
    let idempotency =
        match ltl_idempotency_claim(db, &user, &headers, "POST /api/ltl/orders/rates", &payload)
            .await
        {
            Ok(LtlIdempotencyClaim::Reserved(reservation)) => reservation,
            Ok(LtlIdempotencyClaim::Replay(response)) => return response,
            Err(response) => return response,
        };

    let response_body =
        match create_ltl_rate_response(db, &user, &headers, &company_name, request).await {
            Ok(response) => response,
            Err(response) => return response,
        };

    if ltl_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_idempotency_store_failed",
        );
    }
    Json(response_body).into_response()
}

async fn export_ltl_orders(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LtlOrderExportQuery>,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_export_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let format = query
        .format
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("json")
        .to_ascii_lowercase();
    if !matches!(format.as_str(), "json" | "csv") {
        return api_error(StatusCode::BAD_REQUEST, "ltl_export_format_invalid");
    }
    let mut normalized = normalize_ltl_order_list_query(query.filters);
    normalized.limit = normalized.limit.min(500);
    normalized.fetch_limit = normalized.limit;
    let rows = match fetch_ltl_order_rows(db, &company_name, &normalized).await {
        Ok(rows) => rows,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_export_failed"),
    };
    if ltl_write_global_audit_event(
        db,
        &user,
        &headers,
        &company_name,
        "GET /api/ltl/orders/export",
        "ltl_orders_exported",
        json!({"format": format, "row_count": rows.len(), "filters": normalized.applied_filters()}),
    )
    .await
    .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_export_audit_failed");
    }
    if format == "csv" {
        let body = ltl_orders_csv(&rows);
        return ([(header::CONTENT_TYPE, "text/csv; charset=utf-8")], body).into_response();
    }
    Json(LtlExportResponse {
        route: "GET /api/ltl/orders/export",
        format,
        row_count: rows.len(),
        redacted_fields: vec![
            "restricted_rates",
            "margin",
            "private_contacts",
            "provider_payloads",
            "claim_internals",
        ],
        rows,
    })
    .into_response()
}

async fn list_ltl_saved_views(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LtlSavedViewsQuery>,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let rows = match fetch_ltl_saved_views(db, &company_name, &user, &query).await {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_saved_views_query_failed",
            )
        }
    };
    Json(LtlSavedViewsResponse {
        route: "GET /api/ltl/orders/saved-views",
        default_views: default_ltl_saved_view_items(),
        custom_views: rows
            .into_iter()
            .map(LtlSavedViewResponseItem::from)
            .collect(),
        reset_route: "DELETE /api/ltl/orders/saved-views/:view_id",
    })
    .into_response()
}

async fn get_ltl_saved_view(
    State(state): State<AppState>,
    Path(view_id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    match fetch_ltl_saved_view_by_id(db, &company_name, &user, &view_id).await {
        Ok(Some(view)) => Json(LtlSavedViewMutationResponse {
            route: "GET /api/ltl/orders/saved-views/:view_id",
            view,
        })
        .into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "ltl_saved_view_not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_saved_views_query_failed",
        ),
    }
}

async fn upsert_ltl_saved_view(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LtlSavedViewMutationRequest>,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = ltl_require_csrf(&headers) {
        return response;
    }
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    if request.scope.trim() == "company" && !can_admin_ltl_orders(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let idempotency = match ltl_idempotency_claim(
        db,
        &user,
        &headers,
        "PUT /api/ltl/orders/saved-views",
        &request,
    )
    .await
    {
        Ok(LtlIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(LtlIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };
    let view = match upsert_ltl_saved_view_record(db, &company_name, &user, &headers, request).await
    {
        Ok(view) => view,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };
    let response_body = LtlSavedViewMutationResponse {
        route: "PUT /api/ltl/orders/saved-views",
        view,
    };
    if ltl_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_idempotency_store_failed",
        );
    }
    Json(response_body).into_response()
}

async fn delete_ltl_saved_view(
    State(state): State<AppState>,
    Path(view_id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = ltl_require_csrf(&headers) {
        return response;
    }
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let payload = json!({"view_id": view_id.trim()});
    let idempotency = match ltl_idempotency_claim(
        db,
        &user,
        &headers,
        "DELETE /api/ltl/orders/saved-views/:view_id",
        &payload,
    )
    .await
    {
        Ok(LtlIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(LtlIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };
    let response_body =
        match delete_ltl_saved_view_record(db, &company_name, &user, &headers, &view_id).await {
            Ok(Some(response)) => response,
            Ok(None) => return api_error(StatusCode::NOT_FOUND, "ltl_saved_view_not_found"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ltl_saved_view_delete_failed",
                )
            }
        };
    if ltl_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_idempotency_store_failed",
        );
    }
    Json(response_body).into_response()
}

async fn apply_ltl_bulk_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LtlBulkActionApiRequest>,
) -> Response {
    ltl_bulk_mutation(
        state,
        headers,
        request,
        "POST /api/ltl/orders/bulk",
        can_edit_ltl_orders,
        false,
    )
    .await
}

async fn export_ltl_bulk_orders(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(mut request): Json<LtlBulkActionApiRequest>,
) -> Response {
    request.action = "export".to_string();
    ltl_bulk_mutation(
        state,
        headers,
        request,
        "POST /api/ltl/orders/bulk/export",
        can_export_ltl_orders,
        true,
    )
    .await
}

async fn print_ltl_bulk_orders(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(mut request): Json<LtlBulkActionApiRequest>,
) -> Response {
    request.action = "print_packet".to_string();
    ltl_bulk_mutation(
        state,
        headers,
        request,
        "POST /api/ltl/orders/bulk/print",
        can_manage_ltl_documents,
        true,
    )
    .await
}

async fn get_ltl_production_acceptance(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_admin_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    match ltl_production_acceptance_response(db, &company_name).await {
        Ok(response) => Json(response).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_acceptance_release_blocker",
        ),
    }
}

async fn signoff_ltl_production_acceptance(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_admin_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = ltl_require_csrf(&headers) {
        return response;
    }
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(owner) = payload
        .get("owner")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|v| !v.is_empty())
    else {
        return api_error(
            StatusCode::BAD_REQUEST,
            "ltl_acceptance_owner_approval_missing",
        );
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let idempotency = match ltl_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/ltl/orders/production-acceptance/signoff",
        &payload,
    )
    .await
    {
        Ok(LtlIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(LtlIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };
    let mut response = match ltl_production_acceptance_response(db, &company_name).await {
        Ok(response) => response,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_acceptance_release_blocker",
            )
        }
    };
    if !response.blockers.is_empty() {
        return api_error(StatusCode::CONFLICT, "ltl_acceptance_release_blocker");
    }
    if ltl_write_global_audit_event(
        db,
        &user,
        &headers,
        &company_name,
        "POST /api/ltl/orders/production-acceptance/signoff",
        "ltl_production_acceptance_signed",
        json!({"owner": owner, "evidence": response.evidence}),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_acceptance_audit_failed",
        );
    }
    response.state = "signed_off";
    if ltl_store_idempotency_json(db, &idempotency, StatusCode::OK, &response)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_idempotency_store_failed",
        );
    }
    Json(response).into_response()
}

async fn ltl_bulk_mutation(
    state: AppState,
    headers: HeaderMap,
    request: LtlBulkActionApiRequest,
    route: &'static str,
    permission: fn(&AuthUser) -> bool,
    output_only: bool,
) -> Response {
    let user = match require_ltl_user(&state, &headers, permission).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = ltl_require_csrf(&headers) {
        return response;
    }
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let idempotency = match ltl_idempotency_claim(db, &user, &headers, route, &request).await {
        Ok(LtlIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(LtlIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };
    let response_body = match apply_ltl_bulk_action_transaction(
        db,
        &user,
        &headers,
        &company_name,
        route,
        request,
        output_only,
    )
    .await
    {
        Ok(response) => response,
        Err(response) => return response,
    };
    if ltl_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_idempotency_store_failed",
        );
    }
    Json(response_body).into_response()
}

async fn create_ltl_order(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LtlOrderCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !can_create_ltl_orders(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    if let Err(response) = ltl_require_csrf(&headers) {
        return response;
    }

    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let normalized = match normalize_ltl_create_order_request(request, &company_name) {
        Ok(normalized) => normalized,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let idempotency =
        match ltl_idempotency_claim(db, &user, &headers, "POST /api/ltl/orders", &normalized).await
        {
            Ok(LtlIdempotencyClaim::Reserved(idempotency)) => idempotency,
            Ok(LtlIdempotencyClaim::Replay(response)) => return response,
            Err(response) => return response,
        };

    let response_body = match insert_ltl_order_transaction(db, &user, &headers, &normalized).await {
        Ok(response) => response,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_create_failed"),
    };

    if ltl_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_idempotency_store_failed",
        );
    }

    (StatusCode::CREATED, Json(response_body)).into_response()
}

async fn get_ltl_order_detail(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !can_view_ltl_orders(&user) {
        return api_error(StatusCode::FORBIDDEN, "ltl_order_detail_not_permitted");
    }

    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let order = match fetch_ltl_order_detail_order(db, &company_name, order_id).await {
        Ok(Some(order)) => order,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "ltl_order_detail_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_order_detail_query_failed",
            )
        }
    };

    Json(LtlOrderDetailResponse {
        sections: ltl_order_detail_sections(&order),
        states: ltl_order_detail_states(&order),
        order,
        route: "GET /api/ltl/orders/:order_id",
    })
    .into_response()
}

async fn update_ltl_order(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlOrderUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !can_edit_ltl_orders(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    if let Err(response) = ltl_require_csrf(&headers) {
        return response;
    }

    let company_name = match normalized_company_name(&user) {
        Some(company_name) => company_name,
        None => return api_error(StatusCode::FORBIDDEN, "missing_company_scope"),
    };

    let normalized = match normalize_ltl_update_order_request(request) {
        Ok(request) => request,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    let db = match state.db.as_ref() {
        Some(db) => db,
        None => return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured"),
    };

    let idempotency_payload = json!({
        "order_id": order_id,
        "expected_updated_at": normalized.expected_updated_at,
        "request": normalized,
    });

    let idempotency = match ltl_idempotency_claim(
        db,
        &user,
        &headers,
        "PATCH /api/ltl/orders/:order_id",
        &idempotency_payload,
    )
    .await
    {
        Ok(LtlIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(LtlIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };

    let response_body = match update_ltl_order_transaction(
        db,
        &user,
        &headers,
        order_id,
        &company_name,
        &normalized,
    )
    .await
    {
        Ok(response) => response,
        Err(error) => return error,
    };

    if ltl_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_idempotency_store_failed",
        );
    }

    (StatusCode::OK, Json(response_body)).into_response()
}

async fn create_ltl_replay_run(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlReplayRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !can_replay_ltl_orders(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }

    if let Err(response) = ltl_require_csrf(&headers) {
        return response;
    }

    let company_name = match normalized_company_name(&user) {
        Some(company_name) => company_name,
        None => return api_error(StatusCode::FORBIDDEN, "missing_company_scope"),
    };

    let normalized = match normalize_ltl_replay_request(request, &company_name) {
        Ok(request) => request,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    let db = match state.db.as_ref() {
        Some(db) => db,
        None => return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured"),
    };

    let idempotency_payload = json!({
        "order_id": order_id,
        "request": normalized,
    });

    let idempotency = match ltl_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/ltl/orders/:order_id/replay-runs",
        &idempotency_payload,
    )
    .await
    {
        Ok(LtlIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(LtlIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };

    let response_body =
        match create_ltl_replay_run_transaction(db, &user, &headers, order_id, &normalized).await {
            Ok(response) => response,
            Err(error) => return error,
        };

    if ltl_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_idempotency_store_failed",
        );
    }

    (StatusCode::CREATED, Json(response_body)).into_response()
}

async fn create_ltl_lifecycle_transition(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlLifecycleTransitionRequest>,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_edit_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = ltl_require_csrf(&headers) {
        return response;
    }
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let normalized = match normalize_ltl_lifecycle_transition(request) {
        Ok(request) => request,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let payload = json!({"order_id": order_id, "request": normalized});
    let idempotency = match ltl_idempotency_claim(
        db,
        &user,
        &headers,
        "POST /api/ltl/orders/:order_id/lifecycle-transitions",
        &payload,
    )
    .await
    {
        Ok(LtlIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(LtlIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };

    let response_body =
        match ltl_transition_transaction(db, &user, &headers, order_id, &company_name, &normalized)
            .await
        {
            Ok(response) => response,
            Err(response) => return response,
        };
    if ltl_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_idempotency_store_failed",
        );
    }
    Json(response_body).into_response()
}

async fn list_ltl_manual_quotes(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match sqlx::query_as::<_, LtlManualQuoteRow>(
        r#"
        select id, carrier_id, carrier_name, service_level, linehaul_cents, fuel_cents,
            accessorial_cents, total_cost_cents, customer_revenue_cents, margin_cents,
            expires_at, transit_days, notes, quote_state, selected_at, created_by, created_at
        from ltl_order_manual_quotes
        where company_name = $1 and order_id = $2
        order by created_at desc, id
        "#,
    )
    .bind(&company_name)
    .bind(order_id)
    .fetch_all(db)
    .await
    {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_manual_quote_query_failed",
            )
        }
    };
    let can_view_financials = can_view_ltl_financials(&user);
    Json(LtlManualQuotesResponse {
        rows: rows
            .into_iter()
            .map(|row| ltl_manual_quote_output(row, can_view_financials))
            .collect(),
        route: "GET /api/ltl/orders/:order_id/manual-quotes",
    })
    .into_response()
}

async fn create_ltl_manual_quote(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlManualQuoteRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/manual-quotes",
        request,
        can_rate_ltl_orders,
        |db, user, headers, order_id, company_name, request| async move {
            create_ltl_manual_quote_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                &request,
            )
            .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn select_ltl_manual_quote(
    State(state): State<AppState>,
    Path((order_id, manual_quote_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
) -> Response {
    let request = json!({"manual_quote_id": manual_quote_id});
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/manual-quotes/:manual_quote_id/select",
        request,
        can_rate_ltl_orders,
        |db, user, headers, order_id, company_name, request| async move {
            let manual_quote_id = request
                .get("manual_quote_id")
                .and_then(Value::as_str)
                .and_then(|value| Uuid::parse_str(value).ok())
                .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_manual_quote_required"))?;
            select_ltl_manual_quote_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                manual_quote_id,
            )
            .await
        },
        StatusCode::OK,
    )
    .await
}

async fn request_ltl_quote(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlQuoteLifecycleRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/quotes/request",
        request,
        can_rate_ltl_orders,
        |db, user, headers, order_id, company_name, request| async move {
            create_ltl_quote_lifecycle_transaction(
                db,
                user,
                headers,
                Some(order_id),
                &company_name,
                &request,
                "requested",
                "POST /api/ltl/orders/:order_id/quotes/request",
            )
            .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn compare_ltl_quotes(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_rate_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match fetch_ltl_quote_lifecycle_rows(db, &company_name, Some(order_id)).await {
        Ok(rows) => rows,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_query_failed"),
    };
    if let Err(response) =
        record_ltl_quote_compare_audit(db, &user, &headers, &company_name, order_id, rows.len())
            .await
    {
        return response;
    }
    Json(LtlQuoteLifecycleListResponse {
        route: "GET /api/ltl/orders/:order_id/quotes/compare",
        rows,
        redacted_fields: ltl_quote_redacted_fields(&user),
    })
    .into_response()
}

async fn list_ltl_quote_audit(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_audit).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match fetch_ltl_quote_audit_events(db, &company_name, order_id).await {
        Ok(rows) => rows.into_iter().map(redact_ltl_audit_event).collect(),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_audit_failed"),
    };
    Json(LtlAuditEventsResponse {
        rows,
        route: "GET /api/ltl/orders/:order_id/quotes/audit",
    })
    .into_response()
}

async fn select_ltl_quote(
    State(state): State<AppState>,
    Path((order_id, quote_id)): Path<(Uuid, String)>,
    headers: HeaderMap,
    Json(request): Json<LtlQuoteLifecycleRequest>,
) -> Response {
    ltl_quote_state_action(
        state,
        headers,
        order_id,
        quote_id,
        request,
        "selected",
        "POST /api/ltl/orders/:order_id/quotes/:quote_id/select",
    )
    .await
}

async fn expire_ltl_quote(
    State(state): State<AppState>,
    Path((order_id, quote_id)): Path<(Uuid, String)>,
    headers: HeaderMap,
    Json(request): Json<LtlQuoteLifecycleRequest>,
) -> Response {
    ltl_quote_state_action(
        state,
        headers,
        order_id,
        quote_id,
        request,
        "expired",
        "POST /api/ltl/orders/:order_id/quotes/:quote_id/expire",
    )
    .await
}

async fn reject_ltl_quote(
    State(state): State<AppState>,
    Path((order_id, quote_id)): Path<(Uuid, String)>,
    headers: HeaderMap,
    Json(request): Json<LtlQuoteLifecycleRequest>,
) -> Response {
    ltl_quote_state_action(
        state,
        headers,
        order_id,
        quote_id,
        request,
        "rejected",
        "POST /api/ltl/orders/:order_id/quotes/:quote_id/reject",
    )
    .await
}

async fn requote_ltl_quote(
    State(state): State<AppState>,
    Path((order_id, quote_id)): Path<(Uuid, String)>,
    headers: HeaderMap,
    Json(request): Json<LtlQuoteLifecycleRequest>,
) -> Response {
    ltl_quote_state_action(
        state,
        headers,
        order_id,
        quote_id,
        request,
        "requote",
        "POST /api/ltl/orders/:order_id/quotes/:quote_id/requote",
    )
    .await
}

async fn ltl_quote_state_action(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    quote_id: String,
    request: LtlQuoteLifecycleRequest,
    next_state: &'static str,
    route: &'static str,
) -> Response {
    let payload = json!({"quote_id": quote_id, "request": request, "next_state": next_state});
    ltl_mutation(
        state,
        headers,
        order_id,
        route,
        payload,
        can_rate_ltl_orders,
        move |db, user, headers, order_id, company_name, payload| async move {
            let quote_id = payload
                .get("quote_id")
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_quote_required"))?;
            let request: LtlQuoteLifecycleRequest =
                serde_json::from_value(payload.get("request").cloned().unwrap_or(Value::Null))
                    .map_err(|_| api_error(StatusCode::BAD_REQUEST, "ltl_quote_request_invalid"))?;
            update_ltl_quote_lifecycle_state_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                &quote_id,
                next_state,
                &request,
                route,
            )
            .await
        },
        StatusCode::OK,
    )
    .await
}

async fn convert_ltl_quote(
    State(state): State<AppState>,
    Path(quote_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<LtlQuoteLifecycleRequest>,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_create_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = ltl_require_csrf(&headers) {
        return response;
    }
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let route = "POST /api/ltl/orders/quotes/:quote_id/convert";
    let payload = json!({"quote_id": quote_id, "request": request.clone()});
    let idempotency = match ltl_idempotency_claim(db, &user, &headers, route, &payload).await {
        Ok(LtlIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(LtlIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };
    let response_body = match convert_ltl_quote_transaction(
        db.clone(),
        user,
        headers,
        &company_name,
        &quote_id,
        &request,
    )
    .await
    {
        Ok(response) => response,
        Err(response) => return response,
    };
    if ltl_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_idempotency_store_failed",
        );
    }
    Json(response_body).into_response()
}

async fn select_ltl_order_carrier(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlCarrierSelectionRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/carrier-selection",
        request,
        can_select_ltl_carrier,
        |db, user, headers, order_id, company_name, request| async move {
            select_ltl_carrier_transaction(db, user, headers, order_id, &company_name, &request)
                .await
        },
        StatusCode::OK,
    )
    .await
}

async fn create_ltl_tender(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlTenderRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/tenders",
        request,
        can_tender_ltl_orders,
        |db, user, headers, order_id, company_name, request| async move {
            create_ltl_tender_transaction(db, user, headers, order_id, &company_name, &request)
                .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn retry_ltl_tender(
    State(state): State<AppState>,
    Path((order_id, tender_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(request): Json<LtlTenderRequest>,
) -> Response {
    let payload = json!({"tender_id": tender_id, "request": request});
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/tenders/:tender_id/retry",
        payload,
        can_tender_ltl_orders,
        |db, user, headers, order_id, company_name, payload| async move {
            let tender_id = payload
                .get("tender_id")
                .and_then(Value::as_str)
                .and_then(|value| Uuid::parse_str(value).ok())
                .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_tender_required"))?;
            let request: LtlTenderRequest =
                serde_json::from_value(payload.get("request").cloned().unwrap_or(Value::Null))
                    .map_err(|_| api_error(StatusCode::BAD_REQUEST, "ltl_tender_invalid"))?;
            retry_ltl_tender_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                tender_id,
                &request,
            )
            .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn list_ltl_appointments(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match fetch_ltl_appointments(db, &company_name, order_id).await {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_appointment_query_failed",
            )
        }
    };
    Json(LtlAppointmentsResponse {
        rows,
        route: "GET /api/ltl/orders/:order_id/appointments",
    })
    .into_response()
}

async fn create_ltl_appointment(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlAppointmentRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/appointments",
        request,
        can_manage_ltl_appointments,
        |db, user, headers, order_id, company_name, request| async move {
            upsert_ltl_appointment_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                None,
                &request,
                "scheduled",
            )
            .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn update_ltl_appointment(
    State(state): State<AppState>,
    Path((order_id, appointment_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(request): Json<LtlAppointmentRequest>,
) -> Response {
    let payload = json!({"appointment_id": appointment_id, "request": request});
    ltl_mutation(
        state,
        headers,
        order_id,
        "PATCH /api/ltl/orders/:order_id/appointments/:appointment_id",
        payload,
        can_manage_ltl_appointments,
        |db, user, headers, order_id, company_name, payload| async move {
            let appointment_id =
                value_uuid(&payload, "appointment_id", "ltl_appointment_required")?;
            let request: LtlAppointmentRequest = serde_json::from_value(payload["request"].clone())
                .map_err(|_| api_error(StatusCode::BAD_REQUEST, "ltl_appointment_invalid"))?;
            upsert_ltl_appointment_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                Some(appointment_id),
                &request,
                "scheduled",
            )
            .await
        },
        StatusCode::OK,
    )
    .await
}

async fn confirm_ltl_appointment(
    State(state): State<AppState>,
    Path((order_id, appointment_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
) -> Response {
    ltl_appointment_state_action(
        state,
        headers,
        order_id,
        appointment_id,
        "confirmed",
        "POST /api/ltl/orders/:order_id/appointments/:appointment_id/confirm",
    )
    .await
}

async fn cancel_ltl_appointment(
    State(state): State<AppState>,
    Path((order_id, appointment_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
) -> Response {
    ltl_appointment_state_action(
        state,
        headers,
        order_id,
        appointment_id,
        "canceled",
        "POST /api/ltl/orders/:order_id/appointments/:appointment_id/cancel",
    )
    .await
}

async fn list_ltl_documents(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_document_list_response(
        state,
        headers,
        order_id,
        "GET /api/ltl/orders/:order_id/documents",
    )
    .await
}

async fn link_ltl_document(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlDocumentRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/documents",
        request,
        can_manage_ltl_documents,
        |db, user, headers, order_id, company_name, request| async move {
            link_or_generate_ltl_document_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                &request,
                false,
            )
            .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn generate_ltl_document(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlDocumentRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/documents/generate",
        request,
        can_manage_ltl_documents,
        |db, user, headers, order_id, company_name, request| async move {
            link_or_generate_ltl_document_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                &request,
                true,
            )
            .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn list_ltl_labels(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_document_list_response(
        state,
        headers,
        order_id,
        "GET /api/ltl/orders/:order_id/labels",
    )
    .await
}

async fn record_ltl_label(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(mut request): Json<LtlDocumentRequest>,
) -> Response {
    request.document_type = "shipping_label".to_string();
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/labels",
        request,
        can_manage_ltl_documents,
        |db, user, headers, order_id, company_name, request| async move {
            link_or_generate_ltl_document_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                &request,
                true,
            )
            .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn list_ltl_tracking_events(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match fetch_ltl_tracking_events(db, &company_name, order_id).await {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_tracking_event_query_failed",
            )
        }
    };
    Json(LtlTrackingEventsResponse {
        rows,
        route: "GET /api/ltl/orders/:order_id/tracking-events",
    })
    .into_response()
}

async fn create_ltl_tracking_event(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlTrackingEventRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/tracking-events",
        request,
        can_manage_ltl_tracking,
        |db, user, headers, order_id, company_name, request| async move {
            create_ltl_tracking_event_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                &request,
            )
            .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn get_ltl_billing_readiness(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_billing).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let snapshot = match select_ltl_execution_snapshot(db, &company_name, order_id).await {
        Ok(Some(snapshot)) => snapshot,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_billing_readiness_failed",
            )
        }
    };
    let mut blockers = ltl_billing_readiness_blockers(&snapshot);
    match fetch_ltl_billing_controls(db, &company_name, order_id, None).await {
        Ok(rows) => blockers.extend(ltl_customer_billing_handoff_blockers_from_rows(&rows)),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_customer_billing_controls_query_failed",
            )
        }
    }
    match fetch_ltl_pod_osd_controls(db, &company_name, order_id, None).await {
        Ok(rows) => blockers.extend(ltl_pod_osd_handoff_blockers_from_rows(&rows)),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_pod_osd_query_failed",
            )
        }
    }
    match fetch_ltl_reweigh_reclass_controls(db, &company_name, order_id).await {
        Ok(rows) => blockers.extend(ltl_reweigh_reclass_handoff_blockers_from_rows(&rows)),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_reweigh_reclass_query_failed",
            )
        }
    }
    match fetch_ltl_carrier_invoice_audit_controls(db, &company_name, order_id, None).await {
        Ok(rows) => blockers.extend(ltl_carrier_invoice_handoff_blockers_from_rows(&rows)),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_carrier_invoice_audit_query_failed",
            )
        }
    }
    match fetch_ltl_overcharge_dispute_controls(db, &company_name, order_id, None).await {
        Ok(rows) => blockers.extend(ltl_overcharge_handoff_blockers_from_rows(&rows)),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_overcharge_dispute_query_failed",
            )
        }
    }
    match fetch_ltl_customer_rebill_controls(db, &company_name, order_id, None).await {
        Ok(rows) => blockers.extend(ltl_customer_rebill_handoff_blockers_from_rows(&rows)),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_customer_rebill_query_failed",
            )
        }
    }
    blockers.sort();
    blockers.dedup();
    Json(LtlBillingReadinessResponse {
        order_id,
        billing_state: if blockers.is_empty() {
            "billing_ready".to_string()
        } else {
            "billing_hold".to_string()
        },
        blockers,
        sensitive_financials_redacted: !can_view_ltl_financials(&user),
        route: "GET /api/ltl/orders/:order_id/billing-readiness",
    })
    .into_response()
}

async fn create_ltl_billing_handoff(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlBillingHandoffRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/billing-handoff",
        request,
        can_manage_ltl_billing,
        |db, user, headers, order_id, company_name, request| async move {
            create_ltl_billing_handoff_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                &request,
            )
            .await
        },
        StatusCode::OK,
    )
    .await
}

async fn cancel_ltl_order(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlCancellationApiRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/cancel",
        request,
        can_cancel_ltl_orders,
        |db, user, headers, order_id, company_name, request| async move {
            cancel_ltl_order_transaction(db, user, headers, order_id, &company_name, &request).await
        },
        StatusCode::OK,
    )
    .await
}

async fn list_ltl_claims(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_manage_ltl_claims).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match fetch_ltl_claims(db, &company_name, order_id).await {
        Ok(rows) => rows,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_claim_query_failed"),
    };
    Json(LtlClaimsResponse {
        rows: rows.into_iter().map(LtlClaimResponseItem::from).collect(),
        route: "GET /api/ltl/orders/:order_id/claims",
    })
    .into_response()
}

async fn create_ltl_claim(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlClaimRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/claims",
        request,
        can_manage_ltl_claims,
        |db, user, headers, order_id, company_name, request| async move {
            create_ltl_claim_transaction(db, user, headers, order_id, &company_name, &request).await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn update_ltl_claim(
    State(state): State<AppState>,
    Path((order_id, claim_id)): Path<(Uuid, String)>,
    headers: HeaderMap,
    Json(request): Json<LtlClaimRequest>,
) -> Response {
    let payload = json!({"claim_id": claim_id, "request": request});
    ltl_mutation(
        state,
        headers,
        order_id,
        "PATCH /api/ltl/orders/:order_id/claims/:claim_id",
        payload,
        can_manage_ltl_claims,
        |db, user, headers, order_id, company_name, payload| async move {
            let claim_id = payload
                .get("claim_id")
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_claim_required"))?;
            let request: LtlClaimRequest =
                serde_json::from_value(payload.get("request").cloned().unwrap_or(Value::Null))
                    .map_err(|_| api_error(StatusCode::BAD_REQUEST, "ltl_claim_invalid"))?;
            update_ltl_claim_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                &claim_id,
                &request,
            )
            .await
        },
        StatusCode::OK,
    )
    .await
}

async fn attach_ltl_claim_document(
    State(state): State<AppState>,
    Path((order_id, claim_id)): Path<(Uuid, String)>,
    headers: HeaderMap,
    Json(request): Json<LtlClaimDocumentRequest>,
) -> Response {
    let payload = json!({"claim_id": claim_id, "request": request});
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/claims/:claim_id/documents",
        payload,
        can_manage_ltl_claims,
        |db, user, headers, order_id, company_name, payload| async move {
            let claim_id = payload
                .get("claim_id")
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_claim_required"))?;
            let request: LtlClaimDocumentRequest =
                serde_json::from_value(payload.get("request").cloned().unwrap_or(Value::Null))
                    .map_err(|_| {
                        api_error(StatusCode::BAD_REQUEST, "ltl_claim_document_invalid")
                    })?;
            attach_ltl_claim_document_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                &claim_id,
                &request,
            )
            .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn list_ltl_exceptions(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_manage_ltl_exceptions).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match fetch_ltl_exceptions(db, &company_name, order_id).await {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_exception_query_failed",
            )
        }
    };
    Json(LtlExceptionsResponse {
        rows,
        route: "GET /api/ltl/orders/:order_id/exceptions",
    })
    .into_response()
}

async fn create_ltl_exception(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlExceptionRequest>,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/exceptions",
        request,
        can_manage_ltl_exceptions,
        |db, user, headers, order_id, company_name, request| async move {
            create_ltl_exception_transaction(db, user, headers, order_id, &company_name, &request)
                .await
        },
        StatusCode::CREATED,
    )
    .await
}

async fn escalate_ltl_exception(
    State(state): State<AppState>,
    Path((order_id, exception_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(request): Json<LtlExceptionEscalationRequest>,
) -> Response {
    let payload = json!({"exception_id": exception_id, "request": request});
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/exceptions/:exception_id/escalations",
        payload,
        can_manage_ltl_exceptions,
        |db, user, headers, order_id, company_name, payload| async move {
            let exception_id = value_uuid(&payload, "exception_id", "ltl_exception_required")?;
            let request: LtlExceptionEscalationRequest =
                serde_json::from_value(payload.get("request").cloned().unwrap_or(Value::Null))
                    .map_err(|_| api_error(StatusCode::BAD_REQUEST, "ltl_exception_invalid"))?;
            update_ltl_exception_state_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                exception_id,
                "escalated",
                json!({"owner": request.owner, "reason": request.reason, "severity": request.severity, "due_at": request.due_at, "actor": request.actor}),
            )
            .await
        },
        StatusCode::OK,
    )
    .await
}

async fn resolve_ltl_exception(
    State(state): State<AppState>,
    Path((order_id, exception_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(request): Json<LtlExceptionResolutionRequest>,
) -> Response {
    let payload = json!({"exception_id": exception_id, "request": request});
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/exceptions/:exception_id/resolution",
        payload,
        can_manage_ltl_exceptions,
        |db, user, headers, order_id, company_name, payload| async move {
            let exception_id = value_uuid(&payload, "exception_id", "ltl_exception_required")?;
            let request: LtlExceptionResolutionRequest =
                serde_json::from_value(payload.get("request").cloned().unwrap_or(Value::Null))
                    .map_err(|_| api_error(StatusCode::BAD_REQUEST, "ltl_exception_invalid"))?;
            if request.resolution.trim().is_empty() {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "ltl_exception_reason_required",
                ));
            }
            update_ltl_exception_state_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                exception_id,
                "resolved",
                json!({"resolution": request.resolution, "actor": request.actor}),
            )
            .await
        },
        StatusCode::OK,
    )
    .await
}

async fn request_ltl_pickup(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlPickupExecutionRequest>,
) -> Response {
    ltl_pickup_event_action(
        state,
        headers,
        order_id,
        request,
        "request",
        "POST /api/ltl/orders/:order_id/pickup/request",
        can_manage_ltl_appointments,
        StatusCode::CREATED,
    )
    .await
}

async fn confirm_ltl_pickup(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlPickupExecutionRequest>,
) -> Response {
    ltl_pickup_event_action(
        state,
        headers,
        order_id,
        request,
        "confirm",
        "POST /api/ltl/orders/:order_id/pickup/confirm",
        can_manage_ltl_appointments,
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_pickup_dock_ready(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlPickupExecutionRequest>,
) -> Response {
    ltl_pickup_event_action(
        state,
        headers,
        order_id,
        request,
        "dock_ready",
        "POST /api/ltl/orders/:order_id/pickup/dock-ready",
        can_manage_ltl_appointments,
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_pickup_missed(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlPickupExecutionRequest>,
) -> Response {
    ltl_pickup_event_action(
        state,
        headers,
        order_id,
        request,
        "missed",
        "POST /api/ltl/orders/:order_id/pickup/missed",
        can_manage_ltl_appointments,
        StatusCode::OK,
    )
    .await
}

async fn reschedule_ltl_pickup(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlPickupExecutionRequest>,
) -> Response {
    ltl_pickup_event_action(
        state,
        headers,
        order_id,
        request,
        "reschedule",
        "POST /api/ltl/orders/:order_id/pickup/reschedule",
        can_manage_ltl_appointments,
        StatusCode::OK,
    )
    .await
}

async fn list_ltl_pickup_documents(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_pickup_event_list(
        state,
        headers,
        order_id,
        "documents",
        "GET /api/ltl/orders/:order_id/pickup/documents",
        can_manage_ltl_documents,
    )
    .await
}

async fn link_ltl_pickup_document(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlPickupExecutionRequest>,
) -> Response {
    ltl_pickup_event_action(
        state,
        headers,
        order_id,
        request,
        "documents",
        "POST /api/ltl/orders/:order_id/pickup/documents",
        can_manage_ltl_documents,
        StatusCode::CREATED,
    )
    .await
}

async fn create_ltl_pickup_exception(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlPickupExecutionRequest>,
) -> Response {
    ltl_pickup_event_action(
        state,
        headers,
        order_id,
        request,
        "exceptions",
        "POST /api/ltl/orders/:order_id/pickup/exceptions",
        can_manage_ltl_tracking,
        StatusCode::CREATED,
    )
    .await
}

async fn list_ltl_pickup_manifests(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_pickup_event_list(
        state,
        headers,
        order_id,
        "manifest",
        "GET /api/ltl/orders/:order_id/pickup/manifests",
        can_manage_ltl_appointments,
    )
    .await
}

async fn create_ltl_pickup_manifest(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlPickupExecutionRequest>,
) -> Response {
    ltl_pickup_event_action(
        state,
        headers,
        order_id,
        request,
        "manifest",
        "POST /api/ltl/orders/:order_id/pickup/manifests",
        can_manage_ltl_appointments,
        StatusCode::CREATED,
    )
    .await
}

async fn list_ltl_pickup_signoffs(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_pickup_event_list(
        state,
        headers,
        order_id,
        "signoff",
        "GET /api/ltl/orders/:order_id/pickup/signoffs",
        can_manage_ltl_appointments,
    )
    .await
}

async fn signoff_ltl_pickup(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlPickupExecutionRequest>,
) -> Response {
    ltl_pickup_event_action(
        state,
        headers,
        order_id,
        request,
        "signoff",
        "POST /api/ltl/orders/:order_id/pickup/signoffs",
        can_manage_ltl_appointments,
        StatusCode::OK,
    )
    .await
}

async fn list_ltl_pickup_dock_events(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_pickup_event_list(
        state,
        headers,
        order_id,
        "dock_event",
        "GET /api/ltl/orders/:order_id/pickup/dock-events",
        can_manage_ltl_tracking,
    )
    .await
}

async fn record_ltl_pickup_dock_event(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlPickupExecutionRequest>,
) -> Response {
    ltl_pickup_event_action(
        state,
        headers,
        order_id,
        request,
        "dock_event",
        "POST /api/ltl/orders/:order_id/pickup/dock-events",
        can_manage_ltl_tracking,
        StatusCode::CREATED,
    )
    .await
}

async fn link_ltl_pickup_appointment(
    State(state): State<AppState>,
    Path((order_id, appointment_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(request): Json<LtlPickupExecutionRequest>,
) -> Response {
    let payload = json!({"appointment_id": appointment_id, "request": request});
    ltl_mutation(
        state,
        headers,
        order_id,
        "POST /api/ltl/orders/:order_id/pickup/appointments/:appointment_id/link",
        payload,
        can_manage_ltl_appointments,
        |db, user, headers, order_id, company_name, payload| async move {
            let appointment_id =
                value_uuid(&payload, "appointment_id", "ltl_appointment_required")?;
            let request: LtlPickupExecutionRequest =
                serde_json::from_value(payload.get("request").cloned().unwrap_or(Value::Null))
                    .map_err(|_| {
                        api_error(StatusCode::BAD_REQUEST, "ltl_pickup_request_invalid")
                    })?;
            record_ltl_pickup_execution_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                "appointment_link",
                "POST /api/ltl/orders/:order_id/pickup/appointments/:appointment_id/link",
                Some(appointment_id),
                &request,
            )
            .await
        },
        StatusCode::OK,
    )
    .await
}

async fn ltl_pickup_event_action(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    request: LtlPickupExecutionRequest,
    event_type: &'static str,
    route: &'static str,
    permission: fn(&AuthUser) -> bool,
    status: StatusCode,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        route,
        request,
        permission,
        move |db, user, headers, order_id, company_name, request| async move {
            record_ltl_pickup_execution_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                event_type,
                route,
                None,
                &request,
            )
            .await
        },
        status,
    )
    .await
}

async fn ltl_pickup_event_list(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    event_type: &'static str,
    route: &'static str,
    permission: fn(&AuthUser) -> bool,
) -> Response {
    let user = match require_ltl_user(&state, &headers, permission).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match fetch_ltl_pickup_execution_events(db, &company_name, order_id, event_type)
        .await
    {
        Ok(rows) => rows,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_pickup_query_failed"),
    };
    Json(LtlPickupExecutionListResponse { route, rows }).into_response()
}

async fn get_ltl_provider_credentials(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_provider_account_list(
        state,
        headers,
        order_id,
        "GET /api/ltl/orders/:order_id/providers/credentials",
    )
    .await
}

async fn upsert_ltl_provider_credentials(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderGovernanceRequest>,
) -> Response {
    ltl_provider_governance_action(
        state,
        headers,
        order_id,
        request,
        "credential",
        "credentials_upserted",
        "PUT /api/ltl/orders/:order_id/providers/credentials",
        StatusCode::OK,
    )
    .await
}

async fn validate_ltl_provider_credentials(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderGovernanceRequest>,
) -> Response {
    ltl_provider_governance_action(
        state,
        headers,
        order_id,
        request,
        "credential",
        "credentials_validated",
        "POST /api/ltl/orders/:order_id/providers/credentials/validate",
        StatusCode::OK,
    )
    .await
}

async fn get_ltl_provider_capabilities(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_provider_account_list(
        state,
        headers,
        order_id,
        "GET /api/ltl/orders/:order_id/providers/capabilities",
    )
    .await
}

async fn upsert_ltl_provider_capabilities(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderGovernanceRequest>,
) -> Response {
    ltl_provider_governance_action(
        state,
        headers,
        order_id,
        request,
        "capability",
        "capabilities_upserted",
        "PUT /api/ltl/orders/:order_id/providers/capabilities",
        StatusCode::OK,
    )
    .await
}

async fn get_ltl_provider_health(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_provider_account_list(
        state,
        headers,
        order_id,
        "GET /api/ltl/orders/:order_id/providers/health",
    )
    .await
}

async fn record_ltl_provider_outage(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderGovernanceRequest>,
) -> Response {
    ltl_provider_governance_action(
        state,
        headers,
        order_id,
        request,
        "health",
        "outage_recorded",
        "POST /api/ltl/orders/:order_id/providers/outages",
        StatusCode::CREATED,
    )
    .await
}

async fn record_ltl_provider_maintenance_window(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderGovernanceRequest>,
) -> Response {
    ltl_provider_governance_action(
        state,
        headers,
        order_id,
        request,
        "health",
        "maintenance_recorded",
        "POST /api/ltl/orders/:order_id/providers/maintenance-windows",
        StatusCode::CREATED,
    )
    .await
}

async fn upsert_ltl_provider_account_mapping(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderGovernanceRequest>,
) -> Response {
    ltl_provider_governance_action(
        state,
        headers,
        order_id,
        request,
        "capability",
        "account_mapping_upserted",
        "PUT /api/ltl/orders/:order_id/providers/account-mapping",
        StatusCode::OK,
    )
    .await
}

async fn dispatch_ltl_provider_edi(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "tender_dispatch",
        "edi_dispatch",
        "POST /api/ltl/orders/:order_id/providers/edi/dispatch",
        StatusCode::CREATED,
    )
    .await
}

async fn send_ltl_provider_edi_204(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "tender_dispatch",
        "edi_204_sent",
        "POST /api/ltl/orders/:order_id/providers/edi/204",
        StatusCode::CREATED,
    )
    .await
}

async fn acknowledge_ltl_provider_tender(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "tender_dispatch",
        "tender_acknowledged",
        "POST /api/ltl/orders/:order_id/providers/edi/990/acknowledge",
        StatusCode::OK,
    )
    .await
}

async fn reject_ltl_provider_tender(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "tender_dispatch",
        "tender_rejected",
        "POST /api/ltl/orders/:order_id/providers/edi/990/reject",
        StatusCode::OK,
    )
    .await
}

async fn send_ltl_provider_api_tender(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "tender_dispatch",
        "api_tender_sent",
        "POST /api/ltl/orders/:order_id/providers/api/tender/send",
        StatusCode::CREATED,
    )
    .await
}

async fn retry_ltl_provider_api_tender(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "tender_dispatch",
        "api_tender_retried",
        "POST /api/ltl/orders/:order_id/providers/api/tender/retry",
        StatusCode::CREATED,
    )
    .await
}

async fn cancel_ltl_provider_tender(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "tender_dispatch",
        "tender_canceled",
        "POST /api/ltl/orders/:order_id/providers/api/tender/cancel",
        StatusCode::OK,
    )
    .await
}

async fn timeout_ltl_provider_tender(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "tender_dispatch",
        "tender_timeout",
        "POST /api/ltl/orders/:order_id/providers/api/tender/timeout",
        StatusCode::OK,
    )
    .await
}

async fn reconcile_ltl_provider_tender_status(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "tender_dispatch",
        "tender_status_reconciled",
        "POST /api/ltl/orders/:order_id/providers/tender/status-reconciliation",
        StatusCode::OK,
    )
    .await
}

async fn list_ltl_provider_retry_queue(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_provider_operation_list(
        state,
        headers,
        order_id,
        "retry",
        "GET /api/ltl/orders/:order_id/providers/retry-queue",
    )
    .await
}

async fn preview_ltl_provider_retry(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "retry",
        "retry_previewed",
        "POST /api/ltl/orders/:order_id/providers/retry-queue/preview",
        StatusCode::OK,
    )
    .await
}

async fn execute_ltl_provider_retry(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "retry",
        "retry_executed",
        "POST /api/ltl/orders/:order_id/providers/retry-queue/execute",
        StatusCode::CREATED,
    )
    .await
}

async fn dead_letter_ltl_provider_retry(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "retry",
        "dead_lettered",
        "POST /api/ltl/orders/:order_id/providers/retry-queue/dead-letter",
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_provider_manual_recovery(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "retry",
        "manual_recovery_recorded",
        "POST /api/ltl/orders/:order_id/providers/retry-queue/manual-recovery",
        StatusCode::OK,
    )
    .await
}

async fn replay_ltl_provider_operation(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "retry",
        "provider_operation_replayed",
        "POST /api/ltl/orders/:order_id/providers/retry-queue/replay",
        StatusCode::CREATED,
    )
    .await
}

async fn record_ltl_provider_incident(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "incident",
        "provider_incident_recorded",
        "POST /api/ltl/orders/:order_id/providers/incidents",
        StatusCode::CREATED,
    )
    .await
}

async fn ingest_ltl_provider_inbound_event(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "webhook",
        "provider_event_ingested",
        "POST /api/ltl/orders/:order_id/providers/events/inbound",
        StatusCode::CREATED,
    )
    .await
}

async fn poll_ltl_provider_events(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "tracking",
        "provider_polling_recorded",
        "POST /api/ltl/orders/:order_id/providers/polling",
        StatusCode::CREATED,
    )
    .await
}

async fn sync_ltl_provider_tracking(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "tracking",
        "tracking_sync_recorded",
        "POST /api/ltl/orders/:order_id/providers/tracking-sync",
        StatusCode::CREATED,
    )
    .await
}

async fn reconcile_ltl_provider_status(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "status",
        "status_reconciled",
        "POST /api/ltl/orders/:order_id/providers/status-reconciliation",
        StatusCode::OK,
    )
    .await
}

async fn ingest_ltl_provider_document(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "document",
        "document_ingested",
        "POST /api/ltl/orders/:order_id/providers/documents/ingest",
        StatusCode::CREATED,
    )
    .await
}

async fn ingest_ltl_provider_label(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "document",
        "label_ingested",
        "POST /api/ltl/orders/:order_id/providers/labels/ingest",
        StatusCode::CREATED,
    )
    .await
}

async fn ingest_ltl_provider_pod(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlProviderOperationRequest>,
) -> Response {
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "document",
        "pod_ingested",
        "POST /api/ltl/orders/:order_id/providers/pod/ingest",
        StatusCode::CREATED,
    )
    .await
}

async fn ingest_ltl_provider_webhook(
    State(state): State<AppState>,
    Path((order_id, provider_key)): Path<(Uuid, String)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlProviderOperationRequest>,
) -> Response {
    request.provider_key = Some(provider_key);
    ltl_provider_operation_action(
        state,
        headers,
        order_id,
        request,
        "webhook",
        "provider_webhook_ingested",
        "POST /api/ltl/orders/:order_id/providers/webhooks/:provider_key",
        StatusCode::CREATED,
    )
    .await
}

async fn ltl_provider_account_list(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    route: &'static str,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_manage_ltl_provider_operations).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match fetch_ltl_provider_accounts(db, &company_name, order_id).await {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_provider_accounts_query_failed",
            )
        }
    };
    Json(LtlProviderAccountResponse {
        route,
        order_id,
        rows,
        redacted_fields: ltl_provider_redacted_fields(),
    })
    .into_response()
}

async fn ltl_provider_operation_list(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    family: &'static str,
    route: &'static str,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_manage_ltl_provider_operations).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match fetch_ltl_provider_operations(db, &company_name, order_id, family).await {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_provider_retry_query_failed",
            )
        }
    };
    Json(LtlProviderOperationListResponse {
        route,
        order_id,
        rows,
        redacted_fields: ltl_provider_redacted_fields(),
    })
    .into_response()
}

async fn ltl_provider_governance_action(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    request: LtlProviderGovernanceRequest,
    family: &'static str,
    operation_type: &'static str,
    route: &'static str,
    status: StatusCode,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        route,
        request,
        can_manage_ltl_provider_operations,
        move |db, user, headers, order_id, company_name, request| async move {
            upsert_ltl_provider_governance_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                family,
                operation_type,
                route,
                &request,
            )
            .await
        },
        status,
    )
    .await
}

async fn ltl_provider_operation_action(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    request: LtlProviderOperationRequest,
    family: &'static str,
    operation_type: &'static str,
    route: &'static str,
    status: StatusCode,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        route,
        request,
        can_manage_ltl_provider_operations,
        move |db, user, headers, order_id, company_name, request| async move {
            record_ltl_provider_operation_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                family,
                operation_type,
                route,
                &request,
            )
            .await
        },
        status,
    )
    .await
}

async fn list_ltl_accessorial_controls(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_accessorial_control_list(
        state,
        headers,
        order_id,
        None,
        false,
        "GET /api/ltl/orders/:order_id/accessorials",
        can_view_ltl_billing,
    )
    .await
}

async fn get_ltl_accessorial_customer_visible(
    State(state): State<AppState>,
    Path((order_id, accessorial_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
) -> Response {
    ltl_accessorial_control_list(
        state,
        headers,
        order_id,
        Some(accessorial_id),
        true,
        "GET /api/ltl/orders/:order_id/accessorials/:accessorial_id/customer-visible",
        can_view_ltl_customer_accessorials,
    )
    .await
}

async fn create_ltl_accessorial_control(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlAccessorialControlRequest>,
) -> Response {
    ltl_accessorial_control_action(
        state,
        headers,
        order_id,
        None,
        request,
        "accessorial_created",
        "POST /api/ltl/orders/:order_id/accessorials",
        can_manage_ltl_accessorial_controls,
        StatusCode::CREATED,
    )
    .await
}

async fn approve_ltl_accessorial_control(
    State(state): State<AppState>,
    Path((order_id, accessorial_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlAccessorialControlRequest>,
) -> Response {
    request.accessorial_id = Some(accessorial_id);
    request.approval_state = Some("approved".to_string());
    ltl_accessorial_control_action(
        state,
        headers,
        order_id,
        Some(accessorial_id),
        request,
        "accessorial_approved",
        "POST /api/ltl/orders/:order_id/accessorials/:accessorial_id/approve",
        can_manage_ltl_billing,
        StatusCode::OK,
    )
    .await
}

async fn reject_ltl_accessorial_control(
    State(state): State<AppState>,
    Path((order_id, accessorial_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlAccessorialControlRequest>,
) -> Response {
    request.accessorial_id = Some(accessorial_id);
    request.approval_state = Some("rejected".to_string());
    ltl_accessorial_control_action(
        state,
        headers,
        order_id,
        Some(accessorial_id),
        request,
        "accessorial_rejected",
        "POST /api/ltl/orders/:order_id/accessorials/:accessorial_id/reject",
        can_manage_ltl_billing,
        StatusCode::OK,
    )
    .await
}

async fn dispute_ltl_accessorial_control(
    State(state): State<AppState>,
    Path((order_id, accessorial_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlAccessorialControlRequest>,
) -> Response {
    request.accessorial_id = Some(accessorial_id);
    ltl_accessorial_control_action(
        state,
        headers,
        order_id,
        Some(accessorial_id),
        request,
        "accessorial_disputed",
        "POST /api/ltl/orders/:order_id/accessorials/:accessorial_id/dispute",
        can_manage_ltl_billing,
        StatusCode::OK,
    )
    .await
}

async fn upload_ltl_accessorial_evidence(
    State(state): State<AppState>,
    Path((order_id, accessorial_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlAccessorialControlRequest>,
) -> Response {
    request.accessorial_id = Some(accessorial_id);
    ltl_accessorial_control_action(
        state,
        headers,
        order_id,
        Some(accessorial_id),
        request,
        "accessorial_evidence_uploaded",
        "POST /api/ltl/orders/:order_id/accessorials/:accessorial_id/evidence",
        can_manage_ltl_accessorial_controls,
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_accessorial_provider_evidence(
    State(state): State<AppState>,
    Path((order_id, accessorial_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlAccessorialControlRequest>,
) -> Response {
    request.accessorial_id = Some(accessorial_id);
    ltl_accessorial_control_action(
        state,
        headers,
        order_id,
        Some(accessorial_id),
        request,
        "accessorial_provider_evidence_recorded",
        "POST /api/ltl/orders/:order_id/accessorials/:accessorial_id/provider-evidence",
        can_manage_ltl_accessorial_controls,
        StatusCode::OK,
    )
    .await
}

async fn handoff_ltl_accessorial_billing(
    State(state): State<AppState>,
    Path((order_id, accessorial_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlAccessorialControlRequest>,
) -> Response {
    request.accessorial_id = Some(accessorial_id);
    request.billing_handoff_state = Some(
        request
            .billing_handoff_state
            .clone()
            .unwrap_or_else(|| "handed_off".to_string()),
    );
    ltl_accessorial_control_action(
        state,
        headers,
        order_id,
        Some(accessorial_id),
        request,
        "accessorial_billing_handoff_recorded",
        "POST /api/ltl/orders/:order_id/accessorials/:accessorial_id/billing-handoff",
        can_manage_ltl_billing,
        StatusCode::OK,
    )
    .await
}

async fn ltl_accessorial_control_action(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    accessorial_id: Option<Uuid>,
    request: LtlAccessorialControlRequest,
    operation_type: &'static str,
    route: &'static str,
    permission: fn(&AuthUser) -> bool,
    status: StatusCode,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        route,
        request,
        permission,
        move |db, user, headers, order_id, company_name, request| async move {
            record_ltl_accessorial_control_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                accessorial_id,
                operation_type,
                route,
                &request,
            )
            .await
        },
        status,
    )
    .await
}

async fn get_ltl_third_party_billing(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_billing_control_list(
        state,
        headers,
        order_id,
        Some("third_party_billing"),
        "GET /api/ltl/orders/:order_id/third-party-billing",
    )
    .await
}

async fn upsert_ltl_third_party_billing(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlBillingControlRequest>,
) -> Response {
    ltl_billing_control_action(
        state,
        headers,
        order_id,
        request,
        "third_party_billing",
        "PUT /api/ltl/orders/:order_id/third-party-billing",
        StatusCode::OK,
    )
    .await
}

async fn validate_ltl_third_party_billing(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlBillingControlRequest>,
) -> Response {
    ltl_billing_control_action(
        state,
        headers,
        order_id,
        request,
        "billing_validation",
        "POST /api/ltl/orders/:order_id/third-party-billing/validate",
        StatusCode::OK,
    )
    .await
}

async fn approve_ltl_billing_account(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(mut request): Json<LtlBillingControlRequest>,
) -> Response {
    request.approval_state = Some("approved".to_string());
    ltl_billing_control_action(
        state,
        headers,
        order_id,
        request,
        "billing_account_approval",
        "POST /api/ltl/orders/:order_id/third-party-billing/account-approval",
        StatusCode::OK,
    )
    .await
}

async fn override_ltl_billing_terms(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlBillingControlRequest>,
) -> Response {
    ltl_billing_control_action(
        state,
        headers,
        order_id,
        request,
        "terms_override",
        "POST /api/ltl/orders/:order_id/third-party-billing/terms-override",
        StatusCode::OK,
    )
    .await
}

async fn upsert_ltl_customer_billing_rule(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlBillingControlRequest>,
) -> Response {
    ltl_billing_control_action(
        state,
        headers,
        order_id,
        request,
        "customer_billing_rule",
        "PUT /api/ltl/orders/:order_id/customer-billing-rules",
        StatusCode::OK,
    )
    .await
}

async fn upsert_ltl_tax_surcharge_rule(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlBillingControlRequest>,
) -> Response {
    ltl_billing_control_action(
        state,
        headers,
        order_id,
        request,
        "tax_surcharge",
        "PUT /api/ltl/orders/:order_id/customer-billing-rules/tax-surcharge",
        StatusCode::OK,
    )
    .await
}

async fn upsert_ltl_currency_rule(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlBillingControlRequest>,
) -> Response {
    ltl_billing_control_action(
        state,
        headers,
        order_id,
        request,
        "currency",
        "PUT /api/ltl/orders/:order_id/customer-billing-rules/currency",
        StatusCode::OK,
    )
    .await
}

async fn upsert_ltl_billing_contact(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlBillingControlRequest>,
) -> Response {
    ltl_billing_control_action(
        state,
        headers,
        order_id,
        request,
        "billing_contact",
        "PUT /api/ltl/orders/:order_id/customer-billing-rules/contact",
        StatusCode::OK,
    )
    .await
}

async fn ltl_billing_control_action(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    request: LtlBillingControlRequest,
    control_type: &'static str,
    route: &'static str,
    status: StatusCode,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        route,
        request,
        can_manage_ltl_billing,
        move |db, user, headers, order_id, company_name, request| async move {
            record_ltl_billing_control_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                control_type,
                route,
                &request,
            )
            .await
        },
        status,
    )
    .await
}

async fn list_ltl_carrier_invoice_audits(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_carrier_invoice_audit_list(
        state,
        headers,
        order_id,
        None,
        "GET /api/ltl/orders/:order_id/carrier-invoice-audit",
    )
    .await
}

async fn export_ltl_carrier_invoice_audit(
    State(state): State<AppState>,
    Path((order_id, invoice_audit_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
) -> Response {
    ltl_carrier_invoice_audit_list(
        state,
        headers,
        order_id,
        Some(invoice_audit_id),
        "GET /api/ltl/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/export",
    )
    .await
}

async fn create_ltl_carrier_invoice_audit(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlCarrierInvoiceAuditRequest>,
) -> Response {
    ltl_carrier_invoice_audit_action(
        state,
        headers,
        order_id,
        None,
        request,
        "carrier_invoice_intake_recorded",
        "POST /api/ltl/orders/:order_id/carrier-invoice-audit",
        StatusCode::CREATED,
    )
    .await
}

async fn match_ltl_carrier_invoice_audit(
    State(state): State<AppState>,
    Path((order_id, invoice_audit_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlCarrierInvoiceAuditRequest>,
) -> Response {
    request.invoice_audit_id = Some(invoice_audit_id);
    ltl_carrier_invoice_audit_action(
        state,
        headers,
        order_id,
        Some(invoice_audit_id),
        request,
        "carrier_invoice_matched",
        "POST /api/ltl/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/match",
        StatusCode::OK,
    )
    .await
}

async fn review_ltl_carrier_invoice_variance(
    State(state): State<AppState>,
    Path((order_id, invoice_audit_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlCarrierInvoiceAuditRequest>,
) -> Response {
    request.invoice_audit_id = Some(invoice_audit_id);
    ltl_carrier_invoice_audit_action(
        state,
        headers,
        order_id,
        Some(invoice_audit_id),
        request,
        "carrier_invoice_variance_reviewed",
        "POST /api/ltl/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/variance-review",
        StatusCode::OK,
    )
    .await
}

async fn approve_ltl_carrier_invoice_audit(
    State(state): State<AppState>,
    Path((order_id, invoice_audit_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlCarrierInvoiceAuditRequest>,
) -> Response {
    request.invoice_audit_id = Some(invoice_audit_id);
    request.manager_approval_state = Some("approved".to_string());
    ltl_carrier_invoice_audit_action(
        state,
        headers,
        order_id,
        Some(invoice_audit_id),
        request,
        "carrier_invoice_approved",
        "POST /api/ltl/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/approve",
        StatusCode::OK,
    )
    .await
}

async fn reject_ltl_carrier_invoice_audit(
    State(state): State<AppState>,
    Path((order_id, invoice_audit_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlCarrierInvoiceAuditRequest>,
) -> Response {
    request.invoice_audit_id = Some(invoice_audit_id);
    request.manager_approval_state = Some("rejected".to_string());
    ltl_carrier_invoice_audit_action(
        state,
        headers,
        order_id,
        Some(invoice_audit_id),
        request,
        "carrier_invoice_rejected",
        "POST /api/ltl/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/reject",
        StatusCode::OK,
    )
    .await
}

async fn dispute_ltl_carrier_invoice_audit(
    State(state): State<AppState>,
    Path((order_id, invoice_audit_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlCarrierInvoiceAuditRequest>,
) -> Response {
    request.invoice_audit_id = Some(invoice_audit_id);
    ltl_carrier_invoice_audit_action(
        state,
        headers,
        order_id,
        Some(invoice_audit_id),
        request,
        "carrier_invoice_disputed",
        "POST /api/ltl/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/dispute",
        StatusCode::OK,
    )
    .await
}

async fn link_ltl_carrier_invoice_document(
    State(state): State<AppState>,
    Path((order_id, invoice_audit_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlCarrierInvoiceAuditRequest>,
) -> Response {
    request.invoice_audit_id = Some(invoice_audit_id);
    ltl_carrier_invoice_audit_action(
        state,
        headers,
        order_id,
        Some(invoice_audit_id),
        request,
        "carrier_invoice_document_linked",
        "POST /api/ltl/orders/:order_id/carrier-invoice-audit/:invoice_audit_id/documents",
        StatusCode::OK,
    )
    .await
}

async fn ltl_carrier_invoice_audit_action(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    invoice_audit_id: Option<Uuid>,
    request: LtlCarrierInvoiceAuditRequest,
    operation_type: &'static str,
    route: &'static str,
    status: StatusCode,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        route,
        request,
        can_manage_ltl_accounting_audit,
        move |db, user, headers, order_id, company_name, request| async move {
            record_ltl_carrier_invoice_audit_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                invoice_audit_id,
                operation_type,
                route,
                &request,
            )
            .await
        },
        status,
    )
    .await
}

async fn list_ltl_overcharge_disputes(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_overcharge_dispute_list(
        state,
        headers,
        order_id,
        None,
        "GET /api/ltl/orders/:order_id/overcharge-disputes",
    )
    .await
}

async fn create_ltl_overcharge_dispute(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlOverchargeDisputeRequest>,
) -> Response {
    ltl_overcharge_dispute_action(
        state,
        headers,
        order_id,
        None,
        request,
        "overcharge_dispute_created",
        "POST /api/ltl/orders/:order_id/overcharge-disputes",
        StatusCode::CREATED,
    )
    .await
}

async fn update_ltl_overcharge_dispute(
    State(state): State<AppState>,
    Path((order_id, dispute_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlOverchargeDisputeRequest>,
) -> Response {
    request.dispute_id = Some(dispute_id);
    ltl_overcharge_dispute_action(
        state,
        headers,
        order_id,
        Some(dispute_id),
        request,
        "overcharge_dispute_updated",
        "PATCH /api/ltl/orders/:order_id/overcharge-disputes/:dispute_id",
        StatusCode::OK,
    )
    .await
}

async fn submit_ltl_overcharge_dispute(
    State(state): State<AppState>,
    Path((order_id, dispute_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlOverchargeDisputeRequest>,
) -> Response {
    request.dispute_id = Some(dispute_id);
    ltl_overcharge_dispute_action(
        state,
        headers,
        order_id,
        Some(dispute_id),
        request,
        "overcharge_dispute_submitted",
        "POST /api/ltl/orders/:order_id/overcharge-disputes/:dispute_id/submit",
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_overcharge_carrier_response(
    State(state): State<AppState>,
    Path((order_id, dispute_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlOverchargeDisputeRequest>,
) -> Response {
    request.dispute_id = Some(dispute_id);
    ltl_overcharge_dispute_action(
        state,
        headers,
        order_id,
        Some(dispute_id),
        request,
        "overcharge_dispute_carrier_response_recorded",
        "POST /api/ltl/orders/:order_id/overcharge-disputes/:dispute_id/carrier-response",
        StatusCode::OK,
    )
    .await
}

async fn accept_ltl_overcharge_dispute(
    State(state): State<AppState>,
    Path((order_id, dispute_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlOverchargeDisputeRequest>,
) -> Response {
    request.dispute_id = Some(dispute_id);
    request.dispute_state = Some("accepted".to_string());
    ltl_overcharge_dispute_action(
        state,
        headers,
        order_id,
        Some(dispute_id),
        request,
        "overcharge_dispute_accepted",
        "POST /api/ltl/orders/:order_id/overcharge-disputes/:dispute_id/accept",
        StatusCode::OK,
    )
    .await
}

async fn deny_ltl_overcharge_dispute(
    State(state): State<AppState>,
    Path((order_id, dispute_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlOverchargeDisputeRequest>,
) -> Response {
    request.dispute_id = Some(dispute_id);
    request.dispute_state = Some("denied".to_string());
    ltl_overcharge_dispute_action(
        state,
        headers,
        order_id,
        Some(dispute_id),
        request,
        "overcharge_dispute_denied",
        "POST /api/ltl/orders/:order_id/overcharge-disputes/:dispute_id/deny",
        StatusCode::OK,
    )
    .await
}

async fn escalate_ltl_overcharge_dispute(
    State(state): State<AppState>,
    Path((order_id, dispute_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlOverchargeDisputeRequest>,
) -> Response {
    request.dispute_id = Some(dispute_id);
    request.escalation_state = Some("escalated".to_string());
    ltl_overcharge_dispute_action(
        state,
        headers,
        order_id,
        Some(dispute_id),
        request,
        "overcharge_dispute_escalated",
        "POST /api/ltl/orders/:order_id/overcharge-disputes/:dispute_id/escalate",
        StatusCode::OK,
    )
    .await
}

async fn close_ltl_overcharge_dispute(
    State(state): State<AppState>,
    Path((order_id, dispute_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlOverchargeDisputeRequest>,
) -> Response {
    request.dispute_id = Some(dispute_id);
    request.dispute_state = Some("closed".to_string());
    ltl_overcharge_dispute_action(
        state,
        headers,
        order_id,
        Some(dispute_id),
        request,
        "overcharge_dispute_closed",
        "POST /api/ltl/orders/:order_id/overcharge-disputes/:dispute_id/close",
        StatusCode::OK,
    )
    .await
}

async fn link_ltl_overcharge_dispute_document(
    State(state): State<AppState>,
    Path((order_id, dispute_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlOverchargeDisputeRequest>,
) -> Response {
    request.dispute_id = Some(dispute_id);
    ltl_overcharge_dispute_action(
        state,
        headers,
        order_id,
        Some(dispute_id),
        request,
        "overcharge_dispute_document_linked",
        "POST /api/ltl/orders/:order_id/overcharge-disputes/:dispute_id/documents",
        StatusCode::OK,
    )
    .await
}

async fn ltl_overcharge_dispute_action(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    dispute_id: Option<Uuid>,
    request: LtlOverchargeDisputeRequest,
    operation_type: &'static str,
    route: &'static str,
    status: StatusCode,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        route,
        request,
        can_manage_ltl_reweigh_reclass,
        move |db, user, headers, order_id, company_name, request| async move {
            record_ltl_overcharge_dispute_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                dispute_id,
                operation_type,
                route,
                &request,
            )
            .await
        },
        status,
    )
    .await
}

async fn list_ltl_customer_rebills(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_customer_rebill_list(
        state,
        headers,
        order_id,
        None,
        "GET /api/ltl/orders/:order_id/customer-rebills",
    )
    .await
}

async fn export_ltl_customer_rebill(
    State(state): State<AppState>,
    Path((order_id, rebill_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
) -> Response {
    ltl_customer_rebill_list(
        state,
        headers,
        order_id,
        Some(rebill_id),
        "GET /api/ltl/orders/:order_id/customer-rebills/:rebill_id/export",
    )
    .await
}

async fn create_ltl_customer_rebill(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlCustomerRebillRequest>,
) -> Response {
    ltl_customer_rebill_action(
        state,
        headers,
        order_id,
        None,
        request,
        "customer_rebill_created",
        "POST /api/ltl/orders/:order_id/customer-rebills",
        StatusCode::CREATED,
    )
    .await
}

async fn decide_ltl_customer_rebill_approval(
    State(state): State<AppState>,
    Path((order_id, rebill_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlCustomerRebillRequest>,
) -> Response {
    request.rebill_id = Some(rebill_id);
    ltl_customer_rebill_action(
        state,
        headers,
        order_id,
        Some(rebill_id),
        request,
        "customer_rebill_approval_decided",
        "POST /api/ltl/orders/:order_id/customer-rebills/:rebill_id/approval",
        StatusCode::OK,
    )
    .await
}

async fn approve_ltl_customer_rebill(
    State(state): State<AppState>,
    Path((order_id, rebill_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlCustomerRebillRequest>,
) -> Response {
    request.rebill_id = Some(rebill_id);
    request.approval_state = Some("approved".to_string());
    ltl_customer_rebill_action(
        state,
        headers,
        order_id,
        Some(rebill_id),
        request,
        "customer_rebill_approved",
        "POST /api/ltl/orders/:order_id/customer-rebills/:rebill_id/approve",
        StatusCode::OK,
    )
    .await
}

async fn reject_ltl_customer_rebill(
    State(state): State<AppState>,
    Path((order_id, rebill_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlCustomerRebillRequest>,
) -> Response {
    request.rebill_id = Some(rebill_id);
    request.approval_state = Some("rejected".to_string());
    ltl_customer_rebill_action(
        state,
        headers,
        order_id,
        Some(rebill_id),
        request,
        "customer_rebill_rejected",
        "POST /api/ltl/orders/:order_id/customer-rebills/:rebill_id/reject",
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_customer_credit(
    State(state): State<AppState>,
    Path((order_id, rebill_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlCustomerRebillRequest>,
) -> Response {
    request.rebill_id = Some(rebill_id);
    request.source_type = Some("credit".to_string());
    ltl_customer_rebill_action(
        state,
        headers,
        order_id,
        Some(rebill_id),
        request,
        "customer_credit_recorded",
        "POST /api/ltl/orders/:order_id/customer-rebills/:rebill_id/credit",
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_customer_rebill_dispute(
    State(state): State<AppState>,
    Path((order_id, rebill_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlCustomerRebillRequest>,
) -> Response {
    request.rebill_id = Some(rebill_id);
    request.customer_dispute_state = Some("opened".to_string());
    ltl_customer_rebill_action(
        state,
        headers,
        order_id,
        Some(rebill_id),
        request,
        "customer_rebill_dispute_recorded",
        "POST /api/ltl/orders/:order_id/customer-rebills/:rebill_id/customer-dispute",
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_customer_invoice_adjustment(
    State(state): State<AppState>,
    Path((order_id, rebill_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlCustomerRebillRequest>,
) -> Response {
    request.rebill_id = Some(rebill_id);
    ltl_customer_rebill_action(
        state,
        headers,
        order_id,
        Some(rebill_id),
        request,
        "customer_invoice_adjustment_recorded",
        "POST /api/ltl/orders/:order_id/customer-rebills/:rebill_id/invoice-adjustment",
        StatusCode::OK,
    )
    .await
}

async fn ltl_customer_rebill_action(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    rebill_id: Option<Uuid>,
    request: LtlCustomerRebillRequest,
    operation_type: &'static str,
    route: &'static str,
    status: StatusCode,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        route,
        request,
        can_manage_ltl_billing,
        move |db, user, headers, order_id, company_name, request| async move {
            record_ltl_customer_rebill_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                rebill_id,
                operation_type,
                route,
                &request,
            )
            .await
        },
        status,
    )
    .await
}

async fn list_ltl_delivery_receipts(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_pod_osd_control_list(
        state,
        headers,
        order_id,
        "delivery_receipt",
        "GET /api/ltl/orders/:order_id/delivery-receipts",
    )
    .await
}

async fn create_ltl_delivery_receipt(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlPodOsdControlRequest>,
) -> Response {
    ltl_pod_osd_control_action(
        state,
        headers,
        order_id,
        None,
        request,
        "delivery_receipt_created",
        "POST /api/ltl/orders/:order_id/delivery-receipts",
        StatusCode::CREATED,
    )
    .await
}

async fn upload_ltl_pod_document(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlPodOsdControlRequest>,
) -> Response {
    ltl_pod_osd_control_action(
        state,
        headers,
        order_id,
        None,
        request,
        "pod_uploaded",
        "POST /api/ltl/orders/:order_id/pod/upload",
        StatusCode::CREATED,
    )
    .await
}

async fn ingest_ltl_pod_provider_document(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlPodOsdControlRequest>,
) -> Response {
    ltl_pod_osd_control_action(
        state,
        headers,
        order_id,
        None,
        request,
        "pod_provider_ingested",
        "POST /api/ltl/orders/:order_id/pod/provider-ingestion",
        StatusCode::CREATED,
    )
    .await
}

async fn review_ltl_delivery_receipt(
    State(state): State<AppState>,
    Path((order_id, receipt_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlPodOsdControlRequest>,
) -> Response {
    request.receipt_id = Some(receipt_id);
    ltl_pod_osd_control_action(
        state,
        headers,
        order_id,
        Some(receipt_id),
        request,
        "delivery_receipt_reviewed",
        "POST /api/ltl/orders/:order_id/delivery-receipts/:receipt_id/review",
        StatusCode::OK,
    )
    .await
}

async fn list_ltl_osd_details(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_pod_osd_control_list(
        state,
        headers,
        order_id,
        "osd",
        "GET /api/ltl/orders/:order_id/osd-details",
    )
    .await
}

async fn create_ltl_osd_detail(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlPodOsdControlRequest>,
) -> Response {
    ltl_pod_osd_control_action(
        state,
        headers,
        order_id,
        None,
        request,
        "osd_detail_created",
        "POST /api/ltl/orders/:order_id/osd-details",
        StatusCode::CREATED,
    )
    .await
}

async fn link_ltl_osd_claim(
    State(state): State<AppState>,
    Path((order_id, osd_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlPodOsdControlRequest>,
) -> Response {
    request.osd_id = Some(osd_id);
    ltl_pod_osd_control_action(
        state,
        headers,
        order_id,
        Some(osd_id),
        request,
        "osd_claim_linked",
        "POST /api/ltl/orders/:order_id/osd-details/:osd_id/claim-link",
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_osd_shortage(
    State(state): State<AppState>,
    Path((order_id, osd_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlPodOsdControlRequest>,
) -> Response {
    request.osd_id = Some(osd_id);
    request.osd_type = Some("shortage".to_string());
    ltl_pod_osd_control_action(
        state,
        headers,
        order_id,
        Some(osd_id),
        request,
        "osd_shortage_recorded",
        "POST /api/ltl/orders/:order_id/osd-details/:osd_id/shortage",
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_osd_overage(
    State(state): State<AppState>,
    Path((order_id, osd_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlPodOsdControlRequest>,
) -> Response {
    request.osd_id = Some(osd_id);
    request.osd_type = Some("overage".to_string());
    ltl_pod_osd_control_action(
        state,
        headers,
        order_id,
        Some(osd_id),
        request,
        "osd_overage_recorded",
        "POST /api/ltl/orders/:order_id/osd-details/:osd_id/overage",
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_osd_damage(
    State(state): State<AppState>,
    Path((order_id, osd_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlPodOsdControlRequest>,
) -> Response {
    request.osd_id = Some(osd_id);
    request.osd_type = Some("damage".to_string());
    ltl_pod_osd_control_action(
        state,
        headers,
        order_id,
        Some(osd_id),
        request,
        "osd_damage_recorded",
        "POST /api/ltl/orders/:order_id/osd-details/:osd_id/damage",
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_osd_refusal(
    State(state): State<AppState>,
    Path((order_id, osd_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlPodOsdControlRequest>,
) -> Response {
    request.osd_id = Some(osd_id);
    request.osd_type = Some("refused".to_string());
    ltl_pod_osd_control_action(
        state,
        headers,
        order_id,
        Some(osd_id),
        request,
        "osd_refusal_recorded",
        "POST /api/ltl/orders/:order_id/osd-details/:osd_id/refusal",
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_osd_concealed_damage(
    State(state): State<AppState>,
    Path((order_id, osd_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlPodOsdControlRequest>,
) -> Response {
    request.osd_id = Some(osd_id);
    request.osd_type = Some("concealed_damage".to_string());
    ltl_pod_osd_control_action(
        state,
        headers,
        order_id,
        Some(osd_id),
        request,
        "osd_concealed_damage_recorded",
        "POST /api/ltl/orders/:order_id/osd-details/:osd_id/concealed-damage",
        StatusCode::OK,
    )
    .await
}

async fn ltl_pod_osd_control_action(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    control_id: Option<Uuid>,
    request: LtlPodOsdControlRequest,
    operation_type: &'static str,
    route: &'static str,
    status: StatusCode,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        route,
        request,
        can_manage_ltl_claims,
        move |db, user, headers, order_id, company_name, request| async move {
            record_ltl_pod_osd_control_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                control_id,
                operation_type,
                route,
                &request,
            )
            .await
        },
        status,
    )
    .await
}

async fn list_ltl_reweigh_reclass(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_reweigh_reclass_control_list(
        state,
        headers,
        order_id,
        None,
        "GET /api/ltl/orders/:order_id/reweigh-reclass",
    )
    .await
}

async fn create_ltl_reweigh_reclass(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlReweighReclassControlRequest>,
) -> Response {
    ltl_reweigh_reclass_control_action(
        state,
        headers,
        order_id,
        None,
        request,
        "reweigh_reclass_created",
        "POST /api/ltl/orders/:order_id/reweigh-reclass",
        StatusCode::CREATED,
    )
    .await
}

async fn create_ltl_reweigh_reclass_packet(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(mut request): Json<LtlReweighReclassControlRequest>,
) -> Response {
    request.packet_id = request.packet_id.or_else(|| request.change_id);
    ltl_reweigh_reclass_control_action(
        state,
        headers,
        order_id,
        request.packet_id,
        request,
        "reweigh_reclass_packet_created",
        "POST /api/ltl/orders/:order_id/reweigh-reclass/packets",
        StatusCode::CREATED,
    )
    .await
}

async fn export_ltl_reweigh_reclass_packet(
    State(state): State<AppState>,
    Path((order_id, packet_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
) -> Response {
    ltl_reweigh_reclass_control_export(
        state,
        headers,
        order_id,
        packet_id,
        "GET /api/ltl/orders/:order_id/reweigh-reclass/packets/:packet_id/export",
    )
    .await
}

async fn decide_ltl_reweigh_reclass(
    State(state): State<AppState>,
    Path((order_id, change_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlReweighReclassControlRequest>,
) -> Response {
    request.change_id = Some(change_id);
    ltl_reweigh_reclass_control_action(
        state,
        headers,
        order_id,
        Some(change_id),
        request,
        "reweigh_reclass_decided",
        "POST /api/ltl/orders/:order_id/reweigh-reclass/:change_id/decision",
        StatusCode::OK,
    )
    .await
}

async fn dispute_ltl_reweigh_reclass(
    State(state): State<AppState>,
    Path((order_id, change_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlReweighReclassControlRequest>,
) -> Response {
    request.change_id = Some(change_id);
    ltl_reweigh_reclass_control_action(
        state,
        headers,
        order_id,
        Some(change_id),
        request,
        "reweigh_reclass_disputed",
        "POST /api/ltl/orders/:order_id/reweigh-reclass/:change_id/dispute",
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_reweigh_reclass_carrier_evidence(
    State(state): State<AppState>,
    Path((order_id, change_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlReweighReclassControlRequest>,
) -> Response {
    request.change_id = Some(change_id);
    ltl_reweigh_reclass_control_action(
        state,
        headers,
        order_id,
        Some(change_id),
        request,
        "reweigh_reclass_carrier_evidence_recorded",
        "POST /api/ltl/orders/:order_id/reweigh-reclass/:change_id/carrier-evidence",
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_reweigh_reclass_customer_approval(
    State(state): State<AppState>,
    Path((order_id, change_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlReweighReclassControlRequest>,
) -> Response {
    request.change_id = Some(change_id);
    ltl_reweigh_reclass_control_action(
        state,
        headers,
        order_id,
        Some(change_id),
        request,
        "reweigh_reclass_customer_approval_recorded",
        "POST /api/ltl/orders/:order_id/reweigh-reclass/:change_id/customer-approval",
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_reweigh_reclass_billing_impact(
    State(state): State<AppState>,
    Path((order_id, change_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlReweighReclassControlRequest>,
) -> Response {
    request.change_id = Some(change_id);
    ltl_reweigh_reclass_control_action(
        state,
        headers,
        order_id,
        Some(change_id),
        request,
        "reweigh_reclass_billing_impact_recorded",
        "POST /api/ltl/orders/:order_id/reweigh-reclass/:change_id/billing-impact",
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_reweigh_reclass_document_packet(
    State(state): State<AppState>,
    Path((order_id, change_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlReweighReclassControlRequest>,
) -> Response {
    request.change_id = Some(change_id);
    ltl_reweigh_reclass_control_action(
        state,
        headers,
        order_id,
        Some(change_id),
        request,
        "reweigh_reclass_document_packet_recorded",
        "POST /api/ltl/orders/:order_id/reweigh-reclass/:change_id/document-packet",
        StatusCode::OK,
    )
    .await
}

async fn export_ltl_reweigh_reclass_change(
    State(state): State<AppState>,
    Path((order_id, change_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
) -> Response {
    ltl_reweigh_reclass_control_export(
        state,
        headers,
        order_id,
        change_id,
        "GET /api/ltl/orders/:order_id/reweigh-reclass/:change_id/export",
    )
    .await
}

async fn ltl_reweigh_reclass_control_action(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    control_id: Option<Uuid>,
    request: LtlReweighReclassControlRequest,
    operation_type: &'static str,
    route: &'static str,
    status: StatusCode,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        route,
        request,
        can_manage_ltl_reweigh_reclass,
        move |db, user, headers, order_id, company_name, request| async move {
            record_ltl_reweigh_reclass_control_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                control_id,
                operation_type,
                route,
                &request,
            )
            .await
        },
        status,
    )
    .await
}

async fn get_ltl_data_quality_dashboard(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        None,
        "data_quality",
        "GET /api/ltl/orders/data-quality",
        can_manage_ltl_accounting_audit,
    )
    .await
}

async fn review_ltl_data_quality_bulk(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_global_action(
        state,
        headers,
        request,
        "data_quality",
        "bulk_reviewed",
        "POST /api/ltl/orders/data-quality/bulk-review",
        can_manage_ltl_accounting_audit,
        StatusCode::OK,
    )
    .await
}

async fn get_ltl_global_freeze_readiness(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        None,
        "freeze",
        "GET /api/ltl/orders/freeze-readiness",
        can_manage_ltl_closeout,
    )
    .await
}

async fn get_ltl_insurance_liability(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        Some(order_id),
        "liability",
        "GET /api/ltl/orders/:order_id/insurance-liability",
        can_manage_ltl_claims,
    )
    .await
}

async fn record_ltl_insurance_liability(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "liability",
        "liability_recorded",
        "POST /api/ltl/orders/:order_id/insurance-liability",
        can_manage_ltl_claims,
        StatusCode::CREATED,
    )
    .await
}

async fn approve_ltl_insurance_liability(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "liability",
        "liability_approved",
        "POST /api/ltl/orders/:order_id/insurance-liability/approval",
        can_manage_ltl_claims,
        StatusCode::OK,
    )
    .await
}

async fn update_ltl_declared_value(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "liability",
        "declared_value_updated",
        "PUT /api/ltl/orders/:order_id/insurance-liability/declared-value",
        can_manage_ltl_claims,
        StatusCode::OK,
    )
    .await
}

async fn update_ltl_carrier_liability(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "liability",
        "carrier_liability_updated",
        "PUT /api/ltl/orders/:order_id/insurance-liability/carrier-liability",
        can_manage_ltl_claims,
        StatusCode::OK,
    )
    .await
}

async fn get_ltl_claim_exposure(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        Some(order_id),
        "liability",
        "GET /api/ltl/orders/:order_id/insurance-liability/claim-exposure",
        can_view_ltl_financials,
    )
    .await
}

async fn approve_ltl_settlement(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "liability",
        "settlement_approved",
        "POST /api/ltl/orders/:order_id/insurance-liability/settlement-approval",
        can_manage_ltl_claims,
        StatusCode::OK,
    )
    .await
}

async fn update_ltl_restricted_commodities(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "liability",
        "restricted_commodity_updated",
        "PUT /api/ltl/orders/:order_id/restricted-commodities",
        can_manage_ltl_claims,
        StatusCode::OK,
    )
    .await
}

async fn get_ltl_high_value_controls(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        Some(order_id),
        "liability",
        "GET /api/ltl/orders/:order_id/high-value-controls",
        can_manage_ltl_claims,
    )
    .await
}

async fn upsert_ltl_high_value_controls(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "liability",
        "high_value_controls_updated",
        "PUT /api/ltl/orders/:order_id/high-value-controls",
        can_manage_ltl_claims,
        StatusCode::OK,
    )
    .await
}

async fn approve_ltl_high_value_controls(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "liability",
        "high_value_approved",
        "POST /api/ltl/orders/:order_id/high-value-controls/approval",
        can_manage_ltl_claims,
        StatusCode::OK,
    )
    .await
}

async fn create_ltl_carrier_communication(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "notification",
        "carrier_communication_created",
        "POST /api/ltl/orders/:order_id/carrier-communications",
        can_manage_ltl_notifications,
        StatusCode::CREATED,
    )
    .await
}

async fn record_ltl_carrier_communication_response(
    State(state): State<AppState>,
    Path((order_id, communication_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(mut request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    request.communication_id = Some(communication_id);
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "notification",
        "carrier_response_recorded",
        "POST /api/ltl/orders/:order_id/carrier-communications/:communication_id/response",
        can_manage_ltl_notifications,
        StatusCode::OK,
    )
    .await
}

async fn create_ltl_customer_notification(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "notification",
        "customer_notification_sent",
        "POST /api/ltl/orders/:order_id/customer-notifications",
        can_manage_ltl_notifications,
        StatusCode::CREATED,
    )
    .await
}

async fn preview_ltl_customer_notification(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "notification",
        "customer_notification_previewed",
        "POST /api/ltl/orders/:order_id/customer-notifications/preview",
        can_manage_ltl_notifications,
        StatusCode::OK,
    )
    .await
}

async fn create_ltl_provider_notification(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "notification",
        "provider_notification_sent",
        "POST /api/ltl/orders/:order_id/provider-notifications",
        can_manage_ltl_notifications,
        StatusCode::CREATED,
    )
    .await
}

async fn retry_ltl_notification(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "notification",
        "notification_retried",
        "POST /api/ltl/orders/:order_id/notifications/retry",
        can_manage_ltl_notifications,
        StatusCode::CREATED,
    )
    .await
}

async fn list_ltl_notification_audit(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        Some(order_id),
        "notification",
        "GET /api/ltl/orders/:order_id/notifications/audit",
        can_view_ltl_audit,
    )
    .await
}

async fn get_ltl_margin_controls(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        Some(order_id),
        "margin",
        "GET /api/ltl/orders/:order_id/margin-controls",
        can_view_ltl_financials,
    )
    .await
}

async fn update_ltl_margin_controls(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "margin",
        "margin_controls_updated",
        "PATCH /api/ltl/orders/:order_id/margin-controls",
        can_manage_ltl_billing,
        StatusCode::OK,
    )
    .await
}

async fn approve_ltl_margin_controls(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "margin",
        "margin_approved",
        "POST /api/ltl/orders/:order_id/margin-controls/approval",
        can_manage_ltl_billing,
        StatusCode::OK,
    )
    .await
}

async fn record_ltl_margin_exception(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "margin",
        "margin_exception_recorded",
        "POST /api/ltl/orders/:order_id/margin-controls/exception",
        can_manage_ltl_billing,
        StatusCode::CREATED,
    )
    .await
}

async fn get_ltl_restricted_rates_visibility(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        Some(order_id),
        "margin",
        "GET /api/ltl/orders/:order_id/margin-controls/restricted-rates",
        can_view_ltl_financials,
    )
    .await
}

async fn get_ltl_cost_visibility(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        Some(order_id),
        "margin",
        "GET /api/ltl/orders/:order_id/margin-controls/cost-visibility",
        can_view_ltl_financials,
    )
    .await
}

async fn get_ltl_sell_visibility(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        Some(order_id),
        "margin",
        "GET /api/ltl/orders/:order_id/margin-controls/sell-visibility",
        can_view_ltl_financials,
    )
    .await
}

async fn record_ltl_margin_export_redaction(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "margin",
        "margin_export_redacted",
        "POST /api/ltl/orders/:order_id/margin-controls/export-redaction",
        can_manage_ltl_billing,
        StatusCode::OK,
    )
    .await
}

async fn remediate_ltl_data_quality_issue(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "data_quality",
        "data_quality_remediated",
        "POST /api/ltl/orders/:order_id/data-quality/remediate",
        can_manage_ltl_accounting_audit,
        StatusCode::OK,
    )
    .await
}

async fn get_ltl_provider_readiness(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        Some(order_id),
        "data_quality",
        "GET /api/ltl/orders/:order_id/provider-readiness",
        can_manage_ltl_accounting_audit,
    )
    .await
}

async fn get_ltl_accounting_readiness(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        Some(order_id),
        "data_quality",
        "GET /api/ltl/orders/:order_id/accounting-readiness",
        can_manage_ltl_accounting_audit,
    )
    .await
}

async fn get_ltl_route_mismatches(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        Some(order_id),
        "data_quality",
        "GET /api/ltl/orders/:order_id/route-mismatches",
        can_manage_ltl_accounting_audit,
    )
    .await
}

async fn get_ltl_stale_events(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        Some(order_id),
        "data_quality",
        "GET /api/ltl/orders/:order_id/stale-events",
        can_manage_ltl_accounting_audit,
    )
    .await
}

async fn get_ltl_missing_evidence(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        Some(order_id),
        "data_quality",
        "GET /api/ltl/orders/:order_id/missing-evidence",
        can_manage_ltl_accounting_audit,
    )
    .await
}

async fn get_ltl_release_blockers(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        Some(order_id),
        "data_quality",
        "GET /api/ltl/orders/:order_id/release-blockers",
        can_manage_ltl_accounting_audit,
    )
    .await
}

async fn get_ltl_closeout_checklist(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        Some(order_id),
        "closeout",
        "GET /api/ltl/orders/:order_id/closeout-checklist",
        can_manage_ltl_closeout,
    )
    .await
}

async fn execute_ltl_closeout(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "closeout",
        "closeout_recorded",
        "POST /api/ltl/orders/:order_id/closeout",
        can_manage_ltl_closeout,
        StatusCode::OK,
    )
    .await
}

async fn override_ltl_closeout(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(mut request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    request.manager_override = Some(true);
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "closeout",
        "closeout_override_recorded",
        "POST /api/ltl/orders/:order_id/closeout/manager-override",
        can_manage_ltl_closeout,
        StatusCode::OK,
    )
    .await
}

async fn reopen_ltl_closeout(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
    Json(request): Json<LtlEnterpriseControlRequest>,
) -> Response {
    ltl_enterprise_order_action(
        state,
        headers,
        order_id,
        request,
        "closeout",
        "closeout_reopened",
        "POST /api/ltl/orders/:order_id/closeout/reopen",
        can_manage_ltl_closeout,
        StatusCode::OK,
    )
    .await
}

async fn get_ltl_order_freeze_readiness(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    ltl_enterprise_control_list(
        state,
        headers,
        Some(order_id),
        "freeze",
        "GET /api/ltl/orders/:order_id/freeze-readiness",
        can_manage_ltl_closeout,
    )
    .await
}

async fn list_ltl_audit_events(
    State(state): State<AppState>,
    Path(order_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_audit).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match sqlx::query_as::<_, LtlAuditEventRow>(
        r#"
        select id, route, operation, actor_email, correlation_id, idempotency_key,
            before_snapshot, after_snapshot, changed_fields, redacted_fields, metadata, created_at
        from ltl_order_audit_events
        where company_name = $1 and order_id = $2
        order by created_at desc, id desc
        limit 250
        "#,
    )
    .bind(&company_name)
    .bind(order_id)
    .fetch_all(db)
    .await
    {
        Ok(rows) => rows,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_audit_query_failed"),
    };
    Json(LtlAuditEventsResponse {
        rows: rows.into_iter().map(redact_ltl_audit_event).collect(),
        route: "GET /api/ltl/orders/:order_id/audit",
    })
    .into_response()
}

async fn update_ltl_order_transaction(
    db: &sqlx::PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &NormalizedLtlOrderUpdateRequest,
) -> Result<LtlOrderUpdateResponse, Response> {
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;

    let before = select_ltl_order_edit_snapshot(&mut transaction, company_name, order_id)
        .await?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;

    if before.updated_at != request.expected_updated_at {
        return Err(api_error(StatusCode::CONFLICT, "ltl_update_stale"));
    }

    if let Some(code) = ltl_update_status_blocker(
        &before.status,
        before.tender_state.as_deref().unwrap_or("not_tendered"),
        &before.billing_state,
        before.claim_state.as_deref().unwrap_or("none"),
        before.locked_document_count > 0,
        before.rate_state.as_deref().unwrap_or("not_requested"),
    ) {
        return Err(api_error(StatusCode::CONFLICT, code));
    }

    let changed_fields = ltl_update_changed_fields(&before, request);
    if changed_fields.is_empty() {
        return Err(api_error(StatusCode::BAD_REQUEST, "ltl_update_no_changes"));
    }

    let now = Utc::now();
    let updated = update_ltl_order_core(&mut transaction, user, order_id, &before, request, now)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;

    if let Some(freight_lines) = request.freight_lines.as_ref() {
        delete_ltl_freight_lines(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;
        insert_ltl_update_freight_lines(&mut transaction, company_name, order_id, freight_lines)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;
    }

    if let Some(references) = request.references.as_ref() {
        delete_ltl_references(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;
        insert_ltl_update_references(&mut transaction, company_name, order_id, references)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;
    }

    if let Some(accessorials) = request.accessorials.as_ref() {
        delete_ltl_accessorials(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;
        insert_ltl_update_accessorials(&mut transaction, company_name, order_id, accessorials)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;
    }

    insert_ltl_update_audit(
        &mut transaction,
        user,
        headers,
        &before,
        &updated,
        &changed_fields,
        request,
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_update_audit_failed"))?;

    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_update_failed"))?;

    Ok(LtlOrderUpdateResponse {
        order_id,
        order_number: updated.order_number,
        status: updated.status,
        updated_at: updated.updated_at,
        changed_fields,
        audit_state: "recorded",
        route: "PATCH /api/ltl/orders/:order_id",
    })
}

async fn require_ltl_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: fn(&AuthUser) -> bool,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    if !permission(&user) {
        return Err(api_error(StatusCode::FORBIDDEN, "forbidden"));
    }
    if normalized_company_name(&user).is_none() {
        return Err(api_error(StatusCode::FORBIDDEN, "missing_company_scope"));
    }
    Ok(user)
}

async fn ltl_mutation<T, R, F, Fut>(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    route: &'static str,
    request: T,
    permission: fn(&AuthUser) -> bool,
    operation: F,
    success_status: StatusCode,
) -> Response
where
    T: Serialize + Clone + Send + 'static,
    R: Serialize,
    F: FnOnce(sqlx::PgPool, AuthUser, HeaderMap, Uuid, String, T) -> Fut,
    Fut: std::future::Future<Output = Result<R, Response>>,
{
    let user = match require_ltl_user(&state, &headers, permission).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = ltl_require_csrf(&headers) {
        return response;
    }
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let payload = json!({"order_id": order_id, "request": request.clone()});
    let idempotency = match ltl_idempotency_claim(db, &user, &headers, route, &payload).await {
        Ok(LtlIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(LtlIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };
    let response_body = match operation(
        db.clone(),
        user.clone(),
        headers.clone(),
        order_id,
        company_name,
        request,
    )
    .await
    {
        Ok(response) => response,
        Err(response) => return response,
    };
    if ltl_store_idempotency_json(db, &idempotency, success_status, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_idempotency_store_failed",
        );
    }
    (success_status, Json(response_body)).into_response()
}

async fn ltl_global_mutation<T, R, F, Fut>(
    state: AppState,
    headers: HeaderMap,
    route: &'static str,
    request: T,
    permission: fn(&AuthUser) -> bool,
    operation: F,
    success_status: StatusCode,
) -> Response
where
    T: Serialize + Clone + Send + 'static,
    R: Serialize,
    F: FnOnce(sqlx::PgPool, AuthUser, HeaderMap, String, T) -> Fut,
    Fut: std::future::Future<Output = Result<R, Response>>,
{
    let user = match require_ltl_user(&state, &headers, permission).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = ltl_require_csrf(&headers) {
        return response;
    }
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let payload = json!({"request": request.clone()});
    let idempotency = match ltl_idempotency_claim(db, &user, &headers, route, &payload).await {
        Ok(LtlIdempotencyClaim::Reserved(reservation)) => reservation,
        Ok(LtlIdempotencyClaim::Replay(response)) => return response,
        Err(response) => return response,
    };
    let response_body = match operation(
        db.clone(),
        user.clone(),
        headers.clone(),
        company_name,
        request,
    )
    .await
    {
        Ok(response) => response,
        Err(response) => return response,
    };
    if ltl_store_idempotency_json(db, &idempotency, success_status, &response_body)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_idempotency_store_failed",
        );
    }
    (success_status, Json(response_body)).into_response()
}

async fn ltl_enterprise_control_list(
    state: AppState,
    headers: HeaderMap,
    order_id: Option<Uuid>,
    control_domain: &'static str,
    route: &'static str,
    permission: fn(&AuthUser) -> bool,
) -> Response {
    let user = match require_ltl_user(&state, &headers, permission).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Some(order_id) = order_id {
        if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
            return response;
        }
    }
    let rows =
        match fetch_ltl_enterprise_controls(db, &company_name, order_id, control_domain).await {
            Ok(rows) => rows,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ltl_enterprise_controls_query_failed",
                )
            }
        };
    let summary =
        match ltl_enterprise_control_summary(db, &company_name, order_id, control_domain).await {
            Ok(summary) => summary,
            Err(_) => json!({"summary_state": "unavailable", "control_domain": control_domain}),
        };
    Json(LtlEnterpriseControlListResponse {
        route,
        order_id,
        control_domain,
        rows,
        summary,
        redacted_fields: ltl_enterprise_redacted_fields(),
    })
    .into_response()
}

async fn ltl_enterprise_order_action(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    request: LtlEnterpriseControlRequest,
    control_domain: &'static str,
    control_type: &'static str,
    route: &'static str,
    permission: fn(&AuthUser) -> bool,
    status: StatusCode,
) -> Response {
    ltl_mutation(
        state,
        headers,
        order_id,
        route,
        request,
        permission,
        move |db, user, headers, order_id, company_name, request| async move {
            record_ltl_enterprise_control_transaction(
                db,
                user,
                headers,
                &company_name,
                Some(order_id),
                control_domain,
                control_type,
                route,
                &request,
            )
            .await
        },
        status,
    )
    .await
}

async fn ltl_enterprise_global_action(
    state: AppState,
    headers: HeaderMap,
    request: LtlEnterpriseControlRequest,
    control_domain: &'static str,
    control_type: &'static str,
    route: &'static str,
    permission: fn(&AuthUser) -> bool,
    status: StatusCode,
) -> Response {
    ltl_global_mutation(
        state,
        headers,
        route,
        request,
        permission,
        move |db, user, headers, company_name, request| async move {
            record_ltl_enterprise_control_transaction(
                db,
                user,
                headers,
                &company_name,
                None,
                control_domain,
                control_type,
                route,
                &request,
            )
            .await
        },
        status,
    )
    .await
}

async fn ensure_ltl_order_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
) -> Result<(), Response> {
    let exists: Option<(Uuid,)> =
        sqlx::query_as("select id from ltl_orders where company_name = $1 and id = $2")
            .bind(company_name)
            .bind(order_id)
            .fetch_optional(db)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?;
    exists
        .map(|_| ())
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))
}

async fn select_ltl_execution_snapshot(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
) -> Result<Option<LtlOrderExecutionSnapshot>, sqlx::Error> {
    sqlx::query_as::<_, LtlOrderExecutionSnapshot>(
        r#"
        select o.id, o.company_name, o.order_number, o.status, o.billing_state, o.updated_at,
            rs.rate_state,
            (select id from ltl_order_manual_quotes mq
             where mq.company_name = o.company_name and mq.order_id = o.id and mq.quote_state = 'selected'
             order by mq.selected_at desc nulls last, mq.created_at desc limit 1) as selected_quote_id,
            rs.selected_carrier,
            ts.tender_state,
            (select count(*) from ltl_order_appointments ap
             where ap.company_name = o.company_name and ap.order_id = o.id
               and ap.appointment_type = 'pickup' and ap.status = 'confirmed') as confirmed_pickup_count,
            (select count(*) from ltl_order_tracking_events te
             where te.company_name = o.company_name and te.order_id = o.id
               and te.event_type = 'delivered') as delivered_event_count,
            (select count(*) from ltl_order_document_links dl
             where dl.company_name = o.company_name and dl.order_id = o.id
               and dl.document_type in ('pod', 'delivery_receipt')
               and dl.document_state in ('generated', 'linked', 'uploaded', 'approved')) as pod_document_count,
            (select count(*) from ltl_order_document_links dl
             where dl.company_name = o.company_name and dl.order_id = o.id
               and dl.document_type = 'carrier_invoice'
               and dl.document_state in ('generated', 'linked', 'uploaded', 'approved')) as carrier_invoice_count,
            (select count(*) from ltl_order_document_links dl
             where dl.company_name = o.company_name and dl.order_id = o.id
               and dl.document_state = 'required') as required_document_missing_count,
            case when o.exception_state in ('blocked', 'exception') then 1 else 0 end as unresolved_exception_count,
            case when coalesce(cs.claim_state, 'none') not in ('none', 'closed') then 1 else 0 end as open_claim_blocker_count,
            (select count(*) from ltl_order_accessorials ac
             where ac.company_name = o.company_name and ac.order_id = o.id
               and ac.approval_state in ('pending', 'rejected')) as unapproved_accessorial_count
        from ltl_orders o
        left join ltl_order_rating_state rs on rs.company_name = o.company_name and rs.order_id = o.id
        left join ltl_order_tender_state ts on ts.company_name = o.company_name and ts.order_id = o.id
        left join ltl_order_claims_state cs on cs.company_name = o.company_name and cs.order_id = o.id
        where o.company_name = $1 and o.id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_optional(db)
    .await
}

async fn select_ltl_execution_snapshot_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<Option<LtlOrderExecutionSnapshot>, sqlx::Error> {
    sqlx::query_as::<_, LtlOrderExecutionSnapshot>(
        r#"
        select o.id, o.company_name, o.order_number, o.status, o.billing_state, o.updated_at,
            rs.rate_state,
            (select id from ltl_order_manual_quotes mq
             where mq.company_name = o.company_name and mq.order_id = o.id and mq.quote_state = 'selected'
             order by mq.selected_at desc nulls last, mq.created_at desc limit 1) as selected_quote_id,
            rs.selected_carrier,
            ts.tender_state,
            (select count(*) from ltl_order_appointments ap
             where ap.company_name = o.company_name and ap.order_id = o.id
               and ap.appointment_type = 'pickup' and ap.status = 'confirmed') as confirmed_pickup_count,
            (select count(*) from ltl_order_tracking_events te
             where te.company_name = o.company_name and te.order_id = o.id
               and te.event_type = 'delivered') as delivered_event_count,
            (select count(*) from ltl_order_document_links dl
             where dl.company_name = o.company_name and dl.order_id = o.id
               and dl.document_type in ('pod', 'delivery_receipt')
               and dl.document_state in ('generated', 'linked', 'uploaded', 'approved')) as pod_document_count,
            (select count(*) from ltl_order_document_links dl
             where dl.company_name = o.company_name and dl.order_id = o.id
               and dl.document_type = 'carrier_invoice'
               and dl.document_state in ('generated', 'linked', 'uploaded', 'approved')) as carrier_invoice_count,
            (select count(*) from ltl_order_document_links dl
             where dl.company_name = o.company_name and dl.order_id = o.id
               and dl.document_state = 'required') as required_document_missing_count,
            case when o.exception_state in ('blocked', 'exception') then 1 else 0 end as unresolved_exception_count,
            case when coalesce(cs.claim_state, 'none') not in ('none', 'closed') then 1 else 0 end as open_claim_blocker_count,
            (select count(*) from ltl_order_accessorials ac
             where ac.company_name = o.company_name and ac.order_id = o.id
               and ac.approval_state in ('pending', 'rejected')) as unapproved_accessorial_count
        from ltl_orders o
        left join ltl_order_rating_state rs on rs.company_name = o.company_name and rs.order_id = o.id
        left join ltl_order_tender_state ts on ts.company_name = o.company_name and ts.order_id = o.id
        left join ltl_order_claims_state cs on cs.company_name = o.company_name and cs.order_id = o.id
        where o.company_name = $1 and o.id = $2
        for update of o
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_optional(&mut **transaction)
    .await
}

async fn ltl_transition_transaction(
    db: &sqlx::PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &LtlLifecycleTransitionRequest,
) -> Result<LtlLifecycleTransitionResponse, Response> {
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_transition_failed"))?;
    let before = select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    if before.updated_at != request.expected_updated_at {
        return Err(api_error(StatusCode::CONFLICT, "ltl_transition_stale"));
    }
    if matches!(before.status.as_str(), "closed" | "canceled") {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_transition_terminal_state",
        ));
    }
    if !ltl_transition_allowed(&before.status, &request.next_status) {
        return Err(api_error(StatusCode::BAD_REQUEST, "ltl_transition_invalid"));
    }
    if let Some(code) = ltl_transition_prerequisite_missing(&before, &request.next_status) {
        return Err(api_error(StatusCode::CONFLICT, code));
    }
    let now = Utc::now();
    let billing_state = match request.next_status.as_str() {
        "billing_ready" => "ready",
        "billing_hold" => "blocked",
        "closed" => "closed",
        _ => before.billing_state.as_str(),
    };
    sqlx::query(
        r#"
        update ltl_orders
        set status = $1, billing_state = $2, updated_at = $3, updated_by_user_id = $4, updated_by = $5
        where company_name = $6 and id = $7
        "#,
    )
    .bind(&request.next_status)
    .bind(billing_state)
    .bind(now)
    .bind(user.id)
    .bind(&user.email)
    .bind(company_name)
    .bind(order_id)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_transition_failed"))?;
    sqlx::query(
        r#"
        insert into ltl_order_lifecycle_state (
            id, company_name, order_id, current_status, previous_status, reason_code, reason_note,
            actor_user_id, actor_email, correlation_id, idempotency_key
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(&request.next_status)
    .bind(&before.status)
    .bind(&request.reason_code)
    .bind(&request.reason_note)
    .bind(user.id)
    .bind(&user.email)
    .bind(ltl_correlation_id(headers))
    .bind(ltl_idempotency_key(headers).ok())
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_transition_failed"))?;
    insert_ltl_audit_event(
        &mut transaction,
        user,
        headers,
        company_name,
        order_id,
        "POST /api/ltl/orders/:order_id/lifecycle-transitions",
        "lifecycle_transition_created",
        json!({"status": before.status, "billing_state": before.billing_state}),
        json!({"status": request.next_status, "billing_state": billing_state}),
        json!(["status", "billing_state"]),
        json!(["private_notes", "raw_provider_payload", "restricted_margin"]),
        json!({"reason_code": request.reason_code, "operator_safe": true}),
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_transition_audit_failed",
        )
    })?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_transition_failed"))?;
    Ok(LtlLifecycleTransitionResponse {
        order_id,
        order_number: before.order_number,
        previous_status: before.status,
        status: request.next_status.clone(),
        billing_state: billing_state.to_string(),
        updated_at: now,
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/lifecycle-transitions",
    })
}

async fn create_ltl_manual_quote_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &LtlManualQuoteRequest,
) -> Result<LtlManualQuoteMutationResponse, Response> {
    let carrier_name = clean_required(&request.carrier_name, "ltl_manual_quote_carrier_required")?;
    let service_level =
        clean_required(&request.service_level, "ltl_manual_quote_service_required")?;
    if request.linehaul_cents < 0
        || request.fuel_cents < 0
        || request.accessorial_cents < 0
        || request.customer_revenue_cents < 0
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_manual_quote_amount_invalid",
        ));
    }
    let total_cost_cents = request.linehaul_cents + request.fuel_cents + request.accessorial_cents;
    let margin_cents = request.customer_revenue_cents - total_cost_cents;
    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_manual_quote_create_failed",
        )
    })?;
    let snapshot =
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    if matches!(snapshot.status.as_str(), "closed" | "canceled") {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_transition_terminal_state",
        ));
    }
    let quote_id = Uuid::new_v4();
    sqlx::query(
        r#"
        insert into ltl_order_manual_quotes (
            id, company_name, order_id, carrier_id, carrier_name, service_level,
            linehaul_cents, fuel_cents, accessorial_cents, total_cost_cents,
            customer_revenue_cents, margin_cents, expires_at, transit_days, notes,
            quote_state, created_by_user_id, created_by
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, 'created', $16, $17)
        "#,
    )
    .bind(quote_id)
    .bind(company_name)
    .bind(order_id)
    .bind(request.carrier_id)
    .bind(&carrier_name)
    .bind(&service_level)
    .bind(request.linehaul_cents)
    .bind(request.fuel_cents)
    .bind(request.accessorial_cents)
    .bind(total_cost_cents)
    .bind(request.customer_revenue_cents)
    .bind(margin_cents)
    .bind(request.expires_at)
    .bind(request.transit_days)
    .bind(clean_optional(&request.notes))
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_manual_quote_create_failed"))?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        "POST /api/ltl/orders/:order_id/manual-quotes",
        "manual_quote_created",
        Value::Null,
        json!({"manual_quote_id": quote_id, "carrier_name": carrier_name, "service_level": service_level}),
        json!(["manual_quote"]),
        json!(["linehaul_cents", "fuel_cents", "accessorial_cents", "total_cost_cents", "margin_cents", "private_pricing_strategy"]),
        json!({"pricing_redacted": true, "source": "manual"}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_manual_quote_audit_failed"))?;
    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_manual_quote_create_failed",
        )
    })?;
    Ok(LtlManualQuoteMutationResponse {
        manual_quote_id: quote_id,
        order_id,
        quote_state: "created".to_string(),
        rate_state: snapshot
            .rate_state
            .unwrap_or_else(|| "not_requested".to_string()),
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/manual-quotes",
    })
}

async fn select_ltl_manual_quote_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    manual_quote_id: Uuid,
) -> Result<LtlManualQuoteMutationResponse, Response> {
    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_manual_quote_select_failed",
        )
    })?;
    let snapshot =
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    if matches!(snapshot.status.as_str(), "closed" | "canceled") {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_transition_terminal_state",
        ));
    }
    let quote: Option<LtlManualQuoteRow> = sqlx::query_as(
        r#"
        select id, carrier_id, carrier_name, service_level, linehaul_cents, fuel_cents,
            accessorial_cents, total_cost_cents, customer_revenue_cents, margin_cents,
            expires_at, transit_days, notes, quote_state, selected_at, created_by, created_at
        from ltl_order_manual_quotes
        where company_name = $1 and order_id = $2 and id = $3
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(manual_quote_id)
    .fetch_optional(&mut *transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_manual_quote_select_failed",
        )
    })?;
    let quote = quote.ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    if quote.quote_state == "expired" || quote.quote_state == "voided" {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_manual_quote_not_selectable",
        ));
    }
    sqlx::query(
        "update ltl_order_manual_quotes set quote_state = 'created', selected_at = null where company_name = $1 and order_id = $2",
    )
    .bind(company_name)
    .bind(order_id)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_manual_quote_select_failed"))?;
    sqlx::query(
        "update ltl_order_manual_quotes set quote_state = 'selected', selected_at = now(), updated_at = now() where company_name = $1 and order_id = $2 and id = $3",
    )
    .bind(company_name)
    .bind(order_id)
    .bind(manual_quote_id)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_manual_quote_select_failed"))?;
    sqlx::query(
        r#"
        update ltl_order_rating_state
        set quote_id = $3, rate_id = $3, rate_state = 'rated',
            selected_carrier = $4, selected_service_level = $5,
            customer_total_cents = $6, carrier_cost_cents = $7,
            fuel_surcharge_cents = $8, accessorial_total_cents = $9,
            expires_at = $10, blockers = '[]'::jsonb, updated_at = now()
        where company_name = $1 and order_id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(manual_quote_id.to_string())
    .bind(&quote.carrier_name)
    .bind(&quote.service_level)
    .bind(quote.customer_revenue_cents)
    .bind(quote.total_cost_cents)
    .bind(quote.fuel_cents)
    .bind(quote.accessorial_cents)
    .bind(quote.expires_at)
    .execute(&mut *transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_manual_quote_select_failed",
        )
    })?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        "POST /api/ltl/orders/:order_id/manual-quotes/:manual_quote_id/select",
        "manual_quote_selected",
        json!({"rate_state": snapshot.rate_state}),
        json!({"manual_quote_id": manual_quote_id, "rate_state": "rated", "carrier_name": quote.carrier_name}),
        json!(["rating_state", "selected_quote"]),
        json!(["carrier_cost_cents", "margin_cents", "private_pricing_strategy"]),
        json!({"pricing_redacted": true}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_manual_quote_audit_failed"))?;
    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_manual_quote_select_failed",
        )
    })?;
    Ok(LtlManualQuoteMutationResponse {
        manual_quote_id,
        order_id,
        quote_state: "selected".to_string(),
        rate_state: "rated".to_string(),
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/manual-quotes/:manual_quote_id/select",
    })
}

async fn fetch_ltl_quote_lifecycle_rows(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Option<Uuid>,
) -> Result<Vec<LtlQuoteLifecycleRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlQuoteLifecycleRow>(
        r#"
        select id, order_id, quote_id, quote_state, carrier_name, service_level,
            customer_total_cents, carrier_cost_cents, fuel_surcharge_cents,
            accessorial_total_cents, transit_days, expires_at, provider_state,
            approval_state, guaranteed_service, volume_quote, dimensional_rating,
            linear_feet::float8 as linear_feet, lane_reliability_score,
            converted_order_id, metadata, created_at, updated_at
        from ltl_quote_lifecycle
        where company_name = $1 and ($2::uuid is null or order_id = $2)
        order by created_at desc, id
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_all(db)
    .await
}

async fn fetch_ltl_quote_audit_events(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
) -> Result<Vec<LtlAuditEventRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlAuditEventRow>(
        r#"
        select id, route, operation, actor_email, correlation_id, idempotency_key,
            before_snapshot, after_snapshot, changed_fields, redacted_fields, metadata, created_at
        from ltl_order_audit_events
        where company_name = $1 and order_id = $2 and route like '%/quotes/%'
        order by created_at desc, id desc
        limit 250
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_all(db)
    .await
}

async fn record_ltl_quote_compare_audit(
    db: &sqlx::PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    company_name: &str,
    order_id: Uuid,
    quote_count: usize,
) -> Result<(), Response> {
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_audit_failed"))?;
    insert_ltl_audit_event(
        &mut transaction,
        user,
        headers,
        company_name,
        order_id,
        "GET /api/ltl/orders/:order_id/quotes/compare",
        ltl_quote_workflow_audit_event("compare"),
        Value::Null,
        json!({"quote_count": quote_count, "rate_visibility": "permission_redacted"}),
        json!(["quote_compare"]),
        json!(ltl_quote_redacted_field_names()),
        json!({"customer_tariff_rules": "enforced", "operator_safe": true}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_audit_failed"))?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_audit_failed"))?;
    Ok(())
}

async fn create_ltl_quote_lifecycle_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Option<Uuid>,
    company_name: &str,
    request: &LtlQuoteLifecycleRequest,
    quote_state: &'static str,
    route: &'static str,
) -> Result<LtlQuoteLifecycleMutationResponse, Response> {
    let carrier_name = clean_optional(&request.carrier_name)
        .unwrap_or_else(|| "Saber LTL Rating Desk".to_string());
    let service_level =
        clean_optional(&request.service_level).unwrap_or_else(|| "Standard LTL".to_string());
    let provider_state = ltl_quote_provider_state(request)?;
    let approval_state = ltl_quote_approval_state(request)?;
    let customer_total_cents = non_negative_cents(
        request.customer_total_cents.unwrap_or(25_000),
        "ltl_quote_amount_invalid",
    )?;
    let carrier_cost_cents = non_negative_cents(
        request.carrier_cost_cents.unwrap_or(18_000),
        "ltl_quote_amount_invalid",
    )?;
    let fuel_surcharge_cents = non_negative_cents(
        request.fuel_surcharge_cents.unwrap_or(3_500),
        "ltl_quote_amount_invalid",
    )?;
    let accessorial_total_cents = non_negative_cents(
        request.accessorial_total_cents.unwrap_or(1_500),
        "ltl_quote_amount_invalid",
    )?;
    if request.linear_feet.is_some_and(|value| value < 0.0) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_quote_linear_feet_invalid",
        ));
    }
    if request
        .lane_reliability_score
        .is_some_and(|value| !(0..=100).contains(&value))
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_quote_lane_reliability_invalid",
        ));
    }
    let expires_at = request
        .expires_at
        .unwrap_or_else(|| Utc::now() + Duration::hours(72));
    if expires_at <= Utc::now() {
        return Err(api_error(StatusCode::CONFLICT, "ltl_quote_expired"));
    }

    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_failed"))?;
    if let Some(order_id) = order_id {
        let snapshot =
            select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
                .await
                .map_err(|_| {
                    api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed")
                })?
                .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
        if matches!(snapshot.status.as_str(), "closed" | "canceled") {
            return Err(api_error(StatusCode::CONFLICT, "ltl_quote_terminal_order"));
        }
    }
    let quote_id = format!("ltlq-{}", Uuid::new_v4().simple());
    let quote_row_id = Uuid::new_v4();
    let metadata = json!({
        "guaranteed_service": request.guaranteed_service.unwrap_or(false),
        "volume_quote": request.volume_quote.unwrap_or(false),
        "dimensional_rating": request.dimensional_rating.unwrap_or(false),
        "linear_feet": request.linear_feet,
        "lane_reliability_score": request.lane_reliability_score,
        "customer_tariff_rules": "enforced",
        "rate_visibility": "permission_redacted",
        "actor": request.actor,
        "reason": request.reason,
        "correlation_id": ltl_correlation_id(&headers)
    });
    sqlx::query(
        r#"
        insert into ltl_quote_lifecycle (
            id, company_name, order_id, quote_id, quote_state, carrier_name, service_level,
            customer_total_cents, carrier_cost_cents, fuel_surcharge_cents,
            accessorial_total_cents, transit_days, expires_at, provider_state,
            approval_state, guaranteed_service, volume_quote, dimensional_rating,
            linear_feet, lane_reliability_score, source, metadata, created_by_user_id, created_by
        )
        values (
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14,
            $15, $16, $17, $18, $19, $20, 'operator', $21, $22, $23
        )
        "#,
    )
    .bind(quote_row_id)
    .bind(company_name)
    .bind(order_id)
    .bind(&quote_id)
    .bind(quote_state)
    .bind(&carrier_name)
    .bind(&service_level)
    .bind(customer_total_cents)
    .bind(carrier_cost_cents)
    .bind(fuel_surcharge_cents)
    .bind(accessorial_total_cents)
    .bind(request.transit_days)
    .bind(expires_at)
    .bind(&provider_state)
    .bind(&approval_state)
    .bind(request.guaranteed_service.unwrap_or(false))
    .bind(request.volume_quote.unwrap_or(false))
    .bind(request.dimensional_rating.unwrap_or(false))
    .bind(request.linear_feet)
    .bind(request.lane_reliability_score)
    .bind(&metadata)
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_failed"))?;

    if let Some(order_id) = order_id {
        insert_ltl_audit_event(
            &mut transaction,
            &user,
            &headers,
            company_name,
            order_id,
            route,
            ltl_quote_workflow_audit_event("request"),
            Value::Null,
            json!({"quote_id": quote_id, "quote_state": quote_state, "provider_state": provider_state, "approval_state": approval_state}),
            json!(["quote_lifecycle"]),
            json!(ltl_quote_redacted_field_names()),
            metadata,
        )
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_audit_failed"))?;
    }
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_failed"))?;
    Ok(LtlQuoteLifecycleMutationResponse {
        route,
        order_id,
        quote_id,
        quote_state: quote_state.to_string(),
        converted_order_id: None,
        blockers: Vec::new(),
        audit_state: "recorded",
        redacted_fields: ltl_quote_redacted_field_names(),
    })
}

async fn update_ltl_quote_lifecycle_state_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    quote_id: &str,
    next_state: &'static str,
    request: &LtlQuoteLifecycleRequest,
    route: &'static str,
) -> Result<LtlQuoteLifecycleMutationResponse, Response> {
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_failed"))?;
    select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    let row =
        select_ltl_quote_lifecycle_for_update(&mut transaction, company_name, order_id, quote_id)
            .await?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "ltl_quote_not_found"))?;
    if matches!(
        row.provider_state.as_str(),
        "failed" | "unavailable" | "disabled"
    ) {
        return Err(api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "ltl_quote_provider_unavailable",
        ));
    }
    if row.approval_state == "rejected" {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_quote_customer_unapproved",
        ));
    }
    if row
        .expires_at
        .is_some_and(|expires_at| expires_at <= Utc::now())
        && !matches!(next_state, "expired" | "requote")
    {
        return Err(api_error(StatusCode::CONFLICT, "ltl_quote_expired"));
    }
    if matches!(
        row.quote_state.as_str(),
        "expired" | "rejected" | "converted"
    ) && !matches!(next_state, "requote")
    {
        return Err(api_error(StatusCode::CONFLICT, "ltl_quote_terminal_state"));
    }

    let response_quote_id = if next_state == "requote" {
        sqlx::query(
            r#"
            update ltl_quote_lifecycle
            set quote_state = 'requote', updated_at = now()
            where company_name = $1 and order_id = $2 and quote_id = $3
            "#,
        )
        .bind(company_name)
        .bind(order_id)
        .bind(quote_id)
        .execute(&mut *transaction)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_failed"))?;
        let new_quote_id = format!("ltlq-{}", Uuid::new_v4().simple());
        sqlx::query(
            r#"
            insert into ltl_quote_lifecycle (
                id, company_name, order_id, quote_id, quote_state, carrier_name, service_level,
                customer_total_cents, carrier_cost_cents, fuel_surcharge_cents,
                accessorial_total_cents, transit_days, expires_at, provider_state,
                approval_state, guaranteed_service, volume_quote, dimensional_rating,
                linear_feet, lane_reliability_score, source, metadata, created_by_user_id, created_by
            )
            values ($1, $2, $3, $4, 'requested', $5, $6, $7, $8, $9, $10, $11, $12, 'requested',
                $13, $14, $15, $16, $17, $18, 'operator', $19, $20, $21)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(&new_quote_id)
        .bind(&row.carrier_name)
        .bind(&row.service_level)
        .bind(row.customer_total_cents)
        .bind(row.carrier_cost_cents)
        .bind(row.fuel_surcharge_cents)
        .bind(row.accessorial_total_cents)
        .bind(row.transit_days)
        .bind(Utc::now() + Duration::hours(72))
        .bind(&row.approval_state)
        .bind(row.guaranteed_service)
        .bind(row.volume_quote)
        .bind(row.dimensional_rating)
        .bind(row.linear_feet)
        .bind(row.lane_reliability_score)
        .bind(json!({"parent_quote_id": quote_id, "reason": request.reason, "rerate": true}))
        .bind(user.id)
        .bind(&user.email)
        .execute(&mut *transaction)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_failed"))?;
        new_quote_id
    } else {
        sqlx::query(
            r#"
            update ltl_quote_lifecycle
            set quote_state = $4, updated_at = now()
            where company_name = $1 and order_id = $2 and quote_id = $3
            "#,
        )
        .bind(company_name)
        .bind(order_id)
        .bind(quote_id)
        .bind(next_state)
        .execute(&mut *transaction)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_failed"))?;
        quote_id.to_string()
    };

    if next_state == "selected" {
        record_ltl_quote_selection_bridge(
            &mut transaction,
            &user,
            company_name,
            order_id,
            &row,
            quote_id,
        )
        .await?;
    }

    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        route,
        ltl_quote_workflow_audit_event(ltl_quote_audit_action(next_state)),
        json!({"quote_id": quote_id, "quote_state": row.quote_state}),
        json!({"quote_id": response_quote_id, "quote_state": if next_state == "requote" { "requested" } else { next_state }}),
        json!(["quote_lifecycle"]),
        json!(ltl_quote_redacted_field_names()),
        json!({"reason": request.reason, "customer_tariff_rules": "enforced", "rate_visibility": "permission_redacted"}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_audit_failed"))?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_failed"))?;
    Ok(LtlQuoteLifecycleMutationResponse {
        route,
        order_id: Some(order_id),
        quote_id: response_quote_id,
        quote_state: if next_state == "requote" {
            "requested".to_string()
        } else {
            next_state.to_string()
        },
        converted_order_id: None,
        blockers: Vec::new(),
        audit_state: "recorded",
        redacted_fields: ltl_quote_redacted_field_names(),
    })
}

async fn convert_ltl_quote_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    company_name: &str,
    quote_id: &str,
    request: &LtlQuoteLifecycleRequest,
) -> Result<LtlQuoteLifecycleMutationResponse, Response> {
    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_quote_convert_failed",
        )
    })?;
    let row = sqlx::query_as::<_, LtlQuoteLifecycleRow>(
        r#"
        select id, order_id, quote_id, quote_state, carrier_name, service_level,
            customer_total_cents, carrier_cost_cents, fuel_surcharge_cents,
            accessorial_total_cents, transit_days, expires_at, provider_state,
            approval_state, guaranteed_service, volume_quote, dimensional_rating,
            linear_feet::float8 as linear_feet, lane_reliability_score,
            converted_order_id, metadata, created_at, updated_at
        from ltl_quote_lifecycle
        where company_name = $1 and quote_id = $2
        for update
        "#,
    )
    .bind(company_name)
    .bind(quote_id)
    .fetch_optional(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_lookup_failed"))?
    .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "ltl_quote_not_found"))?;
    if matches!(
        row.provider_state.as_str(),
        "failed" | "unavailable" | "disabled"
    ) {
        return Err(api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "ltl_quote_provider_unavailable",
        ));
    }
    if row.approval_state == "rejected" {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_quote_customer_unapproved",
        ));
    }
    if row
        .expires_at
        .is_some_and(|expires_at| expires_at <= Utc::now())
    {
        return Err(api_error(StatusCode::CONFLICT, "ltl_quote_expired"));
    }
    let order_id = if let Some(order_id) = row.order_id {
        order_id
    } else {
        drop(transaction);
        let shipment = request.shipment.clone().ok_or_else(|| {
            api_error(
                StatusCode::BAD_REQUEST,
                "ltl_quote_conversion_payload_required",
            )
        })?;
        let normalized = normalize_ltl_create_order_request(shipment, company_name)
            .map_err(|code| api_error(StatusCode::BAD_REQUEST, code))?;
        let created = insert_ltl_order_transaction(&db, &user, &headers, &normalized)
            .await
            .map_err(|_| {
                api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ltl_quote_convert_failed",
                )
            })?;
        let mut update = db.begin().await.map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_quote_convert_failed",
            )
        })?;
        sqlx::query(
            r#"
            update ltl_quote_lifecycle
            set order_id = $3, converted_order_id = $3, quote_state = 'converted', updated_at = now()
            where company_name = $1 and quote_id = $2
            "#,
        )
        .bind(company_name)
        .bind(quote_id)
        .bind(created.id)
        .execute(&mut *update)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_convert_failed"))?;
        insert_ltl_audit_event(
            &mut update,
            &user,
            &headers,
            company_name,
            created.id,
            "POST /api/ltl/orders/quotes/:quote_id/convert",
            ltl_quote_workflow_audit_event("convert"),
            json!({"quote_id": quote_id, "order_id": Value::Null}),
            json!({"quote_id": quote_id, "converted_order_id": created.id}),
            json!(["quote_lifecycle", "order_id"]),
            json!(ltl_quote_redacted_field_names()),
            json!({"standalone_quote": true}),
        )
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_audit_failed"))?;
        update.commit().await.map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_quote_convert_failed",
            )
        })?;
        return Ok(LtlQuoteLifecycleMutationResponse {
            route: "POST /api/ltl/orders/quotes/:quote_id/convert",
            order_id: Some(created.id),
            quote_id: quote_id.to_string(),
            quote_state: "converted".to_string(),
            converted_order_id: Some(created.id),
            blockers: Vec::new(),
            audit_state: "recorded",
            redacted_fields: ltl_quote_redacted_field_names(),
        });
    };
    sqlx::query(
        r#"
        update ltl_quote_lifecycle
        set converted_order_id = $3, quote_state = 'converted', updated_at = now()
        where company_name = $1 and quote_id = $2
        "#,
    )
    .bind(company_name)
    .bind(quote_id)
    .bind(order_id)
    .execute(&mut *transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_quote_convert_failed",
        )
    })?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        "POST /api/ltl/orders/quotes/:quote_id/convert",
        ltl_quote_workflow_audit_event("convert"),
        json!({"quote_id": quote_id, "quote_state": row.quote_state}),
        json!({"quote_id": quote_id, "quote_state": "converted", "converted_order_id": order_id}),
        json!(["quote_lifecycle"]),
        json!(ltl_quote_redacted_field_names()),
        json!({"standalone_quote": false}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_audit_failed"))?;
    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_quote_convert_failed",
        )
    })?;
    Ok(LtlQuoteLifecycleMutationResponse {
        route: "POST /api/ltl/orders/quotes/:quote_id/convert",
        order_id: Some(order_id),
        quote_id: quote_id.to_string(),
        quote_state: "converted".to_string(),
        converted_order_id: Some(order_id),
        blockers: Vec::new(),
        audit_state: "recorded",
        redacted_fields: ltl_quote_redacted_field_names(),
    })
}

async fn select_ltl_quote_lifecycle_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    quote_id: &str,
) -> Result<Option<LtlQuoteLifecycleRow>, Response> {
    sqlx::query_as::<_, LtlQuoteLifecycleRow>(
        r#"
        select id, order_id, quote_id, quote_state, carrier_name, service_level,
            customer_total_cents, carrier_cost_cents, fuel_surcharge_cents,
            accessorial_total_cents, transit_days, expires_at, provider_state,
            approval_state, guaranteed_service, volume_quote, dimensional_rating,
            linear_feet::float8 as linear_feet, lane_reliability_score,
            converted_order_id, metadata, created_at, updated_at
        from ltl_quote_lifecycle
        where company_name = $1 and order_id = $2 and quote_id = $3
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(quote_id)
    .fetch_optional(&mut **transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_lookup_failed"))
}

async fn record_ltl_quote_selection_bridge(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    company_name: &str,
    order_id: Uuid,
    row: &LtlQuoteLifecycleRow,
    quote_id: &str,
) -> Result<(), Response> {
    let manual_quote_id = Uuid::new_v4();
    sqlx::query(
        r#"
        update ltl_order_manual_quotes
        set quote_state = 'created', selected_at = null, updated_at = now()
        where company_name = $1 and order_id = $2 and quote_state = 'selected'
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .execute(&mut **transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_select_failed"))?;
    sqlx::query(
        r#"
        insert into ltl_order_manual_quotes (
            id, company_name, order_id, carrier_name, service_level, linehaul_cents,
            fuel_cents, accessorial_cents, total_cost_cents, customer_revenue_cents,
            margin_cents, expires_at, transit_days, notes, quote_state, selected_at,
            created_by_user_id, created_by
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, 'selected', now(), $15, $16)
        "#,
    )
    .bind(manual_quote_id)
    .bind(company_name)
    .bind(order_id)
    .bind(&row.carrier_name)
    .bind(&row.service_level)
    .bind(row.carrier_cost_cents)
    .bind(row.fuel_surcharge_cents)
    .bind(row.accessorial_total_cents)
    .bind(row.carrier_cost_cents + row.fuel_surcharge_cents + row.accessorial_total_cents)
    .bind(row.customer_total_cents)
    .bind(row.customer_total_cents - row.carrier_cost_cents - row.fuel_surcharge_cents - row.accessorial_total_cents)
    .bind(row.expires_at)
    .bind(row.transit_days)
    .bind(format!("Selected from quote lifecycle {quote_id}"))
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut **transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_select_failed"))?;
    sqlx::query(
        r#"
        insert into ltl_order_rating_state (
            id, company_name, order_id, quote_id, rate_state, selected_carrier, selected_service_level,
            customer_total_cents, carrier_cost_cents, fuel_surcharge_cents, accessorial_total_cents,
            expires_at, source_responses, blockers, updated_at
        )
        values ($1, $2, $3, $4, 'rated', $5, $6, $7, $8, $9, $10, $11, $12, '[]'::jsonb, now())
        on conflict (company_name, order_id) do update set
            quote_id = excluded.quote_id,
            rate_state = 'rated',
            selected_carrier = excluded.selected_carrier,
            selected_service_level = excluded.selected_service_level,
            customer_total_cents = excluded.customer_total_cents,
            carrier_cost_cents = excluded.carrier_cost_cents,
            fuel_surcharge_cents = excluded.fuel_surcharge_cents,
            accessorial_total_cents = excluded.accessorial_total_cents,
            expires_at = excluded.expires_at,
            source_responses = excluded.source_responses,
            blockers = '[]'::jsonb,
            updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(quote_id)
    .bind(&row.carrier_name)
    .bind(&row.service_level)
    .bind(row.customer_total_cents)
    .bind(row.carrier_cost_cents)
    .bind(row.fuel_surcharge_cents)
    .bind(row.accessorial_total_cents)
    .bind(row.expires_at)
    .bind(json!([{"quote_id": quote_id, "source": "ltl_quote_lifecycle"}]))
    .execute(&mut **transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_select_failed"))?;
    sqlx::query(
        r#"
        update ltl_orders
        set status = case when status = 'draft' then 'rated' else status end,
            carrier_name = $3,
            updated_at = now(),
            updated_by_user_id = $4,
            updated_by = $5
        where company_name = $1 and id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(&row.carrier_name)
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut **transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_quote_select_failed"))?;
    Ok(())
}

async fn select_ltl_carrier_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &LtlCarrierSelectionRequest,
) -> Result<LtlCarrierSelectionResponse, Response> {
    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_carrier_selection_failed",
        )
    })?;
    let snapshot =
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    if snapshot.selected_quote_id.is_none() && !request.manual_override {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_selected_quote_required",
        ));
    }
    if request.manual_override && !can_admin_ltl_orders(&user) {
        return Err(api_error(StatusCode::FORBIDDEN, "forbidden"));
    }
    let carrier_name = request
        .carrier_name
        .as_ref()
        .and_then(|value| clean_opt(value))
        .or(snapshot.selected_carrier.clone())
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_carrier_required"))?;
    if carrier_name.to_ascii_lowercase().contains("do not use")
        || carrier_name.to_ascii_lowercase().contains("blocked")
    {
        return Err(api_error(StatusCode::CONFLICT, "ltl_carrier_not_eligible"));
    }
    sqlx::query(
        r#"
        update ltl_orders
        set carrier_id = $1, carrier_name = $2, updated_at = now(), updated_by_user_id = $3, updated_by = $4
        where company_name = $5 and id = $6
        "#,
    )
    .bind(request.carrier_id)
    .bind(&carrier_name)
    .bind(user.id)
    .bind(&user.email)
    .bind(company_name)
    .bind(order_id)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_carrier_selection_failed"))?;
    sqlx::query(
        r#"
        update ltl_order_tender_state
        set carrier_id = $3, carrier_name = $4, blockers = '[]'::jsonb, updated_at = now()
        where company_name = $1 and order_id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(request.carrier_id)
    .bind(&carrier_name)
    .execute(&mut *transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_carrier_selection_failed",
        )
    })?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        "POST /api/ltl/orders/:order_id/carrier-selection",
        "carrier_selected",
        json!({"carrier": snapshot.selected_carrier}),
        json!({"carrier": carrier_name, "manual_override": request.manual_override}),
        json!(["carrier_selection"]),
        json!(["private_pricing_strategy", "restricted_margin"]),
        json!({"reason": request.reason, "manual_override": request.manual_override}),
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_carrier_selection_audit_failed",
        )
    })?;
    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_carrier_selection_failed",
        )
    })?;
    Ok(LtlCarrierSelectionResponse {
        order_id,
        carrier_id: request.carrier_id,
        carrier_name,
        status_available: "carrier_selected",
        tender_state: snapshot
            .tender_state
            .unwrap_or_else(|| "not_tendered".to_string()),
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/carrier-selection",
    })
}

async fn create_ltl_tender_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &LtlTenderRequest,
) -> Result<LtlTenderMutationResponse, Response> {
    create_or_retry_ltl_tender(db, user, headers, order_id, company_name, None, request).await
}

async fn retry_ltl_tender_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    tender_id: Uuid,
    request: &LtlTenderRequest,
) -> Result<LtlTenderMutationResponse, Response> {
    create_or_retry_ltl_tender(
        db,
        user,
        headers,
        order_id,
        company_name,
        Some(tender_id),
        request,
    )
    .await
}

async fn create_or_retry_ltl_tender(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    retry_parent: Option<Uuid>,
    request: &LtlTenderRequest,
) -> Result<LtlTenderMutationResponse, Response> {
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_tender_failed"))?;
    let snapshot =
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    if snapshot.selected_quote_id.is_none()
        || snapshot
            .selected_carrier
            .as_deref()
            .unwrap_or("")
            .trim()
            .is_empty()
    {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_tender_prerequisite_missing",
        ));
    }
    let (retry_parent, attempt_number, operation, state) = if let Some(parent_id) = retry_parent {
        let parent =
            select_ltl_tender_for_update(&mut transaction, company_name, order_id, parent_id)
                .await
                .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_tender_failed"))?
                .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
        (
            Some(parent.id),
            parent.attempt_number + 1,
            "tender_retried",
            "retried".to_string(),
        )
    } else {
        (
            None,
            1,
            "tender_created",
            request
                .tender_state
                .clone()
                .unwrap_or_else(|| "pending".to_string()),
        )
    };
    if !ltl_tender_state_allowed(&state) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_tender_state_invalid",
        ));
    }
    let tender_id = Uuid::new_v4();
    sqlx::query(
        r#"
        insert into ltl_order_tenders (
            id, company_name, order_id, tender_state, provider_handoff_state,
            carrier_name, selected_quote_id, retry_parent_tender_id, attempt_number,
            reason, created_by_user_id, created_by
        )
        values ($1, $2, $3, $4, 'local_recorded', $5, $6, $7, $8, $9, $10, $11)
        "#,
    )
    .bind(tender_id)
    .bind(company_name)
    .bind(order_id)
    .bind(&state)
    .bind(snapshot.selected_carrier.clone())
    .bind(snapshot.selected_quote_id)
    .bind(retry_parent)
    .bind(attempt_number)
    .bind(clean_optional(&request.reason))
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_tender_failed"))?;
    sqlx::query(
        r#"
        update ltl_order_tender_state
        set tender_id = $3, tender_state = $4, provider = $5,
            provider_response_state = 'local_recorded', sent_at = case when $4 in ('sent', 'accepted') then now() else sent_at end,
            retry_parent_tender_id = $6, blockers = '[]'::jsonb, updated_at = now()
        where company_name = $1 and order_id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(tender_id.to_string())
    .bind(&state)
    .bind(clean_optional(&request.provider).unwrap_or_else(|| "local_recorded".to_string()))
    .bind(retry_parent.map(|id| id.to_string()))
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_tender_failed"))?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        if retry_parent.is_some() {
            "POST /api/ltl/orders/:order_id/tenders/:tender_id/retry"
        } else {
            "POST /api/ltl/orders/:order_id/tenders"
        },
        operation,
        json!({"tender_state": snapshot.tender_state}),
        json!({"tender_id": tender_id, "tender_state": state, "provider_handoff_state": "local_recorded"}),
        json!(["tender_state"]),
        json!(["raw_provider_payload", "credentials", "tokens"]),
        json!({"provider_integration": "not_mutated", "handoff": "local_recorded"}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_tender_audit_failed"))?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_tender_failed"))?;
    Ok(LtlTenderMutationResponse {
        tender_id,
        order_id,
        tender_state: state,
        provider_handoff_state: "local_recorded".to_string(),
        attempt_number,
        audit_state: "recorded",
        route: if retry_parent.is_some() {
            "POST /api/ltl/orders/:order_id/tenders/:tender_id/retry"
        } else {
            "POST /api/ltl/orders/:order_id/tenders"
        },
    })
}

async fn select_ltl_tender_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    tender_id: Uuid,
) -> Result<Option<LtlTenderRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlTenderRow>(
        r#"
        select id, tender_state, provider_handoff_state, carrier_id, carrier_name,
            selected_quote_id, retry_parent_tender_id, attempt_number, reason,
            created_by, created_at, updated_at
        from ltl_order_tenders
        where company_name = $1 and order_id = $2 and id = $3
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(tender_id)
    .fetch_optional(&mut **transaction)
    .await
}

async fn fetch_ltl_appointments(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
) -> Result<Vec<LtlAppointmentRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlAppointmentRow>(
        r#"
        select id, appointment_type, appointment_at, appointment_window_start,
            appointment_window_end, contact_name, contact_phone, confirmation_number,
            status, created_by, created_at, updated_at
        from ltl_order_appointments
        where company_name = $1 and order_id = $2
        order by appointment_at asc nulls last, created_at desc
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_all(db)
    .await
}

async fn upsert_ltl_appointment_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    appointment_id: Option<Uuid>,
    request: &LtlAppointmentRequest,
    status: &str,
) -> Result<LtlAppointmentMutationResponse, Response> {
    let appointment_type =
        clean_optional(&request.appointment_type).unwrap_or_else(|| "pickup".to_string());
    if !matches!(
        appointment_type.as_str(),
        "pickup" | "delivery" | "terminal" | "redelivery" | "will_call"
    ) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_appointment_type_invalid",
        ));
    }
    if let (Some(start), Some(end)) = (
        request.appointment_window_start,
        request.appointment_window_end,
    ) {
        if end < start {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "ltl_appointment_window_invalid",
            ));
        }
    }
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_appointment_failed"))?;
    select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    let appointment_id = if let Some(appointment_id) = appointment_id {
        let updated = sqlx::query(
            r#"
            update ltl_order_appointments
            set appointment_type = $4, appointment_at = $5, appointment_window_start = $6,
                appointment_window_end = $7, contact_name = $8, contact_phone = $9,
                confirmation_number = $10, status = $11, updated_at = now()
            where company_name = $1 and order_id = $2 and id = $3
            "#,
        )
        .bind(company_name)
        .bind(order_id)
        .bind(appointment_id)
        .bind(&appointment_type)
        .bind(request.appointment_at)
        .bind(request.appointment_window_start)
        .bind(request.appointment_window_end)
        .bind(clean_optional(&request.contact_name))
        .bind(clean_optional(&request.contact_phone))
        .bind(clean_optional(&request.confirmation_number))
        .bind(status)
        .execute(&mut *transaction)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_appointment_failed"))?;
        if updated.rows_affected() == 0 {
            return Err(api_error(StatusCode::NOT_FOUND, "not_found"));
        }
        appointment_id
    } else {
        let appointment_id = Uuid::new_v4();
        sqlx::query(
            r#"
            insert into ltl_order_appointments (
                id, company_name, order_id, appointment_type, appointment_at,
                appointment_window_start, appointment_window_end, contact_name, contact_phone,
                confirmation_number, status, created_by
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            "#,
        )
        .bind(appointment_id)
        .bind(company_name)
        .bind(order_id)
        .bind(&appointment_type)
        .bind(request.appointment_at)
        .bind(request.appointment_window_start)
        .bind(request.appointment_window_end)
        .bind(clean_optional(&request.contact_name))
        .bind(clean_optional(&request.contact_phone))
        .bind(clean_optional(&request.confirmation_number))
        .bind(status)
        .bind(&user.email)
        .execute(&mut *transaction)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_appointment_failed"))?;
        appointment_id
    };
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        if status == "confirmed" {
            "POST /api/ltl/orders/:order_id/appointments/:appointment_id/confirm"
        } else if appointment_id.is_nil() {
            "PATCH /api/ltl/orders/:order_id/appointments/:appointment_id"
        } else {
            "POST /api/ltl/orders/:order_id/appointments"
        },
        "appointment_saved",
        Value::Null,
        json!({"appointment_id": appointment_id, "appointment_type": appointment_type, "status": status}),
        json!(["appointment"]),
        json!(["contact_private_notes"]),
        json!({"timezone": request.timezone, "notes_present": request.notes.as_ref().is_some_and(|v| !v.trim().is_empty())}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_appointment_audit_failed"))?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_appointment_failed"))?;
    Ok(LtlAppointmentMutationResponse {
        appointment_id,
        order_id,
        status: status.to_string(),
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/appointments",
    })
}

async fn ltl_appointment_state_action(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    appointment_id: Uuid,
    status: &'static str,
    route: &'static str,
) -> Response {
    let payload = json!({"appointment_id": appointment_id, "status": status});
    ltl_mutation(
        state,
        headers,
        order_id,
        route,
        payload,
        can_manage_ltl_appointments,
        move |db, user, headers, order_id, company_name, payload| async move {
            let appointment_id =
                value_uuid(&payload, "appointment_id", "ltl_appointment_required")?;
            update_ltl_appointment_status_transaction(
                db,
                user,
                headers,
                order_id,
                &company_name,
                appointment_id,
                status,
            )
            .await
        },
        StatusCode::OK,
    )
    .await
}

async fn update_ltl_appointment_status_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    appointment_id: Uuid,
    status: &str,
) -> Result<LtlAppointmentMutationResponse, Response> {
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_appointment_failed"))?;
    select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    let updated = sqlx::query(
        "update ltl_order_appointments set status = $4, updated_at = now() where company_name = $1 and order_id = $2 and id = $3",
    )
    .bind(company_name)
    .bind(order_id)
    .bind(appointment_id)
    .bind(status)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_appointment_failed"))?;
    if updated.rows_affected() == 0 {
        return Err(api_error(StatusCode::NOT_FOUND, "not_found"));
    }
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        if status == "confirmed" {
            "POST /api/ltl/orders/:order_id/appointments/:appointment_id/confirm"
        } else {
            "POST /api/ltl/orders/:order_id/appointments/:appointment_id/cancel"
        },
        "appointment_status_changed",
        Value::Null,
        json!({"appointment_id": appointment_id, "status": status}),
        json!(["appointment_status"]),
        json!(["contact_private_notes"]),
        json!({}),
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_appointment_audit_failed",
        )
    })?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_appointment_failed"))?;
    Ok(LtlAppointmentMutationResponse {
        appointment_id,
        order_id,
        status: status.to_string(),
        audit_state: "recorded",
        route: if status == "confirmed" {
            "POST /api/ltl/orders/:order_id/appointments/:appointment_id/confirm"
        } else {
            "POST /api/ltl/orders/:order_id/appointments/:appointment_id/cancel"
        },
    })
}

async fn ltl_document_list_response(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    route: &'static str,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_orders).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows =
        match fetch_ltl_documents(db, &company_name, order_id, route.contains("labels")).await {
            Ok(rows) => rows,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ltl_document_query_failed",
                )
            }
        };
    Json(LtlDocumentsResponse { rows, route }).into_response()
}

async fn fetch_ltl_documents(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
    labels_only: bool,
) -> Result<Vec<LtlDocumentRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlDocumentRow>(
        r#"
        select id, document_id, document_type, document_state, file_name, generated,
            generated_by, generated_at, version, export_state, created_at, updated_at
        from ltl_order_document_links
        where company_name = $1 and order_id = $2
          and ($3::boolean = false or document_type = 'shipping_label')
        order by document_type asc, created_at desc
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(labels_only)
    .fetch_all(db)
    .await
}

async fn link_or_generate_ltl_document_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &LtlDocumentRequest,
    generate: bool,
) -> Result<LtlDocumentMutationResponse, Response> {
    let document_type = normalize_ltl_document_type(&request.document_type)?;
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_document_failed"))?;
    select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    let state = if generate {
        "generated"
    } else {
        request.document_state.as_deref().unwrap_or("linked")
    };
    if !matches!(
        state,
        "generated" | "linked" | "uploaded" | "review_required" | "approved" | "required"
    ) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_document_state_invalid",
        ));
    }
    let link_id = Uuid::new_v4();
    sqlx::query(
        r#"
        insert into ltl_order_document_links (
            id, company_name, order_id, document_id, document_type, document_state, file_name,
            generated, generated_by, generated_at, export_state
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, case when $8 then now() else null end, 'not_exported')
        "#,
    )
    .bind(link_id)
    .bind(company_name)
    .bind(order_id)
    .bind(request.document_id)
    .bind(&document_type)
    .bind(state)
    .bind(clean_optional(&request.file_name))
    .bind(generate)
    .bind(if generate { Some(user.email.clone()) } else { None })
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_document_failed"))?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        if generate {
            "POST /api/ltl/orders/:order_id/documents/generate"
        } else {
            "POST /api/ltl/orders/:order_id/documents"
        },
        if generate { "document_generation_recorded" } else { "document_linked" },
        Value::Null,
        json!({"document_link_id": link_id, "document_type": document_type, "document_state": state, "generation_state": if generate { "metadata_recorded" } else { "linked" }}),
        json!(["document"]),
        json!(["document_contents", "unsafe_scan_payload"]),
        json!({"document_system": "ltl_order_document_links", "pdf_render_state": if generate { "metadata_recorded" } else { "not_requested" }}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_document_audit_failed"))?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_document_failed"))?;
    Ok(LtlDocumentMutationResponse {
        document_link_id: link_id,
        order_id,
        document_type,
        document_state: state.to_string(),
        generation_state: if generate {
            "metadata_recorded"
        } else {
            "linked"
        }
        .to_string(),
        audit_state: "recorded",
        route: if generate {
            "POST /api/ltl/orders/:order_id/documents/generate"
        } else {
            "POST /api/ltl/orders/:order_id/documents"
        },
    })
}

async fn fetch_ltl_tracking_events(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
) -> Result<Vec<LtlTrackingEventRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlTrackingEventRow>(
        r#"
        select id, event_type, source, event_at, notes, location_name, city, state,
            correlation_id, actor_email, created_at
        from ltl_order_tracking_events
        where company_name = $1 and order_id = $2
        order by event_at desc, created_at desc
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_all(db)
    .await
}

async fn fetch_ltl_pickup_execution_events(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
    event_type: &str,
) -> Result<Vec<LtlPickupExecutionEventRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlPickupExecutionEventRow>(
        r#"
        select id, event_type, event_state, appointment_id, manifest_id, document_id,
            reason, timezone, occurred_at, actor_email, metadata, created_at
        from ltl_order_pickup_execution_events
        where company_name = $1 and order_id = $2 and event_type = $3
        order by occurred_at desc, created_at desc
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(event_type)
    .fetch_all(db)
    .await
}

async fn fetch_ltl_provider_accounts(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
) -> Result<Vec<LtlProviderAccountRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlProviderAccountRow>(
        r#"
        select id, provider_key, provider_name, account_reference, credential_state,
            capability_state, health_state, outage_state, maintenance_window_start,
            maintenance_window_end, capabilities, account_mapping, credential_fingerprint,
            updated_at
        from ltl_provider_accounts
        where company_name = $1 and (order_id = $2 or order_id is null)
        order by case when order_id = $2 then 0 else 1 end, provider_key asc
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_all(db)
    .await
}

async fn fetch_ltl_provider_operations(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
    family: &str,
) -> Result<Vec<LtlProviderOperationRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlProviderOperationRow>(
        r#"
        select id, provider_key, operation_family, operation_type, operation_state,
            provider_correlation_id, provider_request_id, provider_response_state,
            retry_parent_operation_id, attempt_number, failure_class, payload_hash,
            response_summary, duplicate_key, timeout_at, next_retry_at, dead_letter_reason,
            manual_recovery_reason, actor_email, created_at, updated_at
        from ltl_provider_operations
        where company_name = $1 and order_id = $2 and operation_family = $3
        order by created_at desc, updated_at desc
        limit 250
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(family)
    .fetch_all(db)
    .await
}

async fn select_ltl_provider_account_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    provider_key: &str,
) -> Result<Option<LtlProviderAccountRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlProviderAccountRow>(
        r#"
        select id, provider_key, provider_name, account_reference, credential_state,
            capability_state, health_state, outage_state, maintenance_window_start,
            maintenance_window_end, capabilities, account_mapping, credential_fingerprint,
            updated_at
        from ltl_provider_accounts
        where company_name = $1 and order_id = $2 and provider_key = $3
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(provider_key)
    .fetch_optional(&mut **transaction)
    .await
}

async fn upsert_ltl_provider_governance_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    family: &'static str,
    operation_type: &'static str,
    route: &'static str,
    request: &LtlProviderGovernanceRequest,
) -> Result<LtlProviderMutationResponse, Response> {
    let provider_key = ltl_provider_key(&request.provider_key)?;
    let credential_secret_ref = ltl_provider_secret_reference(&request.credential_secret_ref)?;
    if operation_type == "credentials_validated" && credential_secret_ref.is_none() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_provider_secret_reference_required",
        ));
    }
    if let (Some(start), Some(end)) = (
        request.maintenance_window_start,
        request.maintenance_window_end,
    ) {
        if end < start {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "ltl_provider_maintenance_window_invalid",
            ));
        }
    }

    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_provider_failed"))?;
    select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;

    let existing = select_ltl_provider_account_for_update(
        &mut transaction,
        company_name,
        order_id,
        &provider_key,
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_provider_lookup_failed",
        )
    })?;

    let provider_name = clean_optional(&request.provider_name)
        .or_else(|| existing.as_ref().map(|row| row.provider_name.clone()))
        .unwrap_or_else(|| provider_key.replace('_', " "));
    let account_reference = clean_optional(&request.account_reference)
        .or_else(|| existing.as_ref().map(|row| row.account_reference.clone()))
        .unwrap_or_else(|| format!("ltl:{company_name}:{provider_key}"));
    let credential_state =
        ltl_provider_credential_state(request, existing.as_ref(), operation_type)?;
    let capability_state =
        ltl_provider_capability_state(request, existing.as_ref(), operation_type)?;
    let health_state = ltl_provider_health_state(request, existing.as_ref(), operation_type)?;
    let outage_state = ltl_provider_outage_state(request, existing.as_ref(), operation_type)?;
    let capabilities =
        ltl_provider_capability_payload(request.capabilities.as_ref(), existing.as_ref())?;
    let account_mapping = request
        .account_mapping
        .clone()
        .or_else(|| existing.as_ref().map(|row| row.account_mapping.clone()))
        .unwrap_or_else(|| json!({}));
    if ltl_provider_payload_contains_secret(&account_mapping) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_provider_payload_secret_forbidden",
        ));
    }

    sqlx::query(
        r#"
        insert into ltl_provider_accounts (
            id, company_name, order_id, provider_key, provider_name, account_reference,
            credential_secret_ref, credential_state, capability_state, health_state,
            outage_state, maintenance_window_start, maintenance_window_end, capabilities,
            account_mapping, credential_fingerprint, created_by, updated_by
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $17)
        on conflict (company_name, order_id, provider_key) where order_id is not null do update set
            provider_name = excluded.provider_name,
            account_reference = excluded.account_reference,
            credential_secret_ref = coalesce(excluded.credential_secret_ref, ltl_provider_accounts.credential_secret_ref),
            credential_state = excluded.credential_state,
            capability_state = excluded.capability_state,
            health_state = excluded.health_state,
            outage_state = excluded.outage_state,
            maintenance_window_start = excluded.maintenance_window_start,
            maintenance_window_end = excluded.maintenance_window_end,
            capabilities = excluded.capabilities,
            account_mapping = excluded.account_mapping,
            credential_fingerprint = coalesce(excluded.credential_fingerprint, ltl_provider_accounts.credential_fingerprint),
            updated_by = excluded.updated_by,
            updated_at = now()
        "#,
    )
    .bind(existing.as_ref().map(|row| row.id).unwrap_or_else(Uuid::new_v4))
    .bind(company_name)
    .bind(order_id)
    .bind(&provider_key)
    .bind(&provider_name)
    .bind(&account_reference)
    .bind(credential_secret_ref)
    .bind(&credential_state)
    .bind(&capability_state)
    .bind(&health_state)
    .bind(&outage_state)
    .bind(request.maintenance_window_start)
    .bind(request.maintenance_window_end)
    .bind(&capabilities)
    .bind(&account_mapping)
    .bind(clean_optional(&request.credential_fingerprint))
    .bind(&user.email)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_provider_account_failed"))?;

    let operation_id = Uuid::new_v4();
    let response_summary = json!({
        "provider_name": provider_name,
        "credential_state": credential_state,
        "capability_state": capability_state,
        "health_state": health_state,
        "outage_state": outage_state,
        "maintenance_window_start": request.maintenance_window_start,
        "maintenance_window_end": request.maintenance_window_end,
        "account_mapping": "stored_redacted"
    });
    sqlx::query(
        r#"
        insert into ltl_provider_operations (
            id, company_name, order_id, provider_key, operation_family, operation_type,
            operation_state, response_summary, actor_email
        )
        values ($1, $2, $3, $4, $5, $6, 'accepted', $7, $8)
        "#,
    )
    .bind(operation_id)
    .bind(company_name)
    .bind(order_id)
    .bind(&provider_key)
    .bind(family)
    .bind(operation_type)
    .bind(&response_summary)
    .bind(&user.email)
    .execute(&mut *transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_provider_operation_failed",
        )
    })?;

    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        route,
        operation_type,
        json!({"provider_key": provider_key, "previous_account": existing.is_some()}),
        json!({"operation_id": operation_id, "credential_state": credential_state, "capability_state": capability_state, "health_state": health_state, "outage_state": outage_state}),
        json!(["provider_governance", "provider_account"]),
        json!(ltl_provider_redacted_fields()),
        json!({
            "reason": request.reason,
            "actor": request.actor,
            "correlation_id": ltl_correlation_id(&headers),
            "credential_secret_ref": "redacted",
            "account_mapping": "stored_redacted"
        }),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_provider_audit_failed"))?;

    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_provider_failed"))?;

    Ok(LtlProviderMutationResponse {
        route,
        order_id,
        provider_key,
        operation_id: Some(operation_id),
        operation_family: family.to_string(),
        operation_type: operation_type.to_string(),
        operation_state: "accepted".to_string(),
        failure_class: None,
        retry_required: false,
        manual_fallback_available: false,
        blockers: Vec::new(),
        audit_state: "recorded",
        redacted_fields: ltl_provider_redacted_fields(),
    })
}

async fn record_ltl_provider_operation_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    family: &'static str,
    operation_type: &'static str,
    route: &'static str,
    request: &LtlProviderOperationRequest,
) -> Result<LtlProviderMutationResponse, Response> {
    let provider_key = ltl_provider_key(&request.provider_key)?;
    let sanitized_payload = request
        .sanitized_payload
        .clone()
        .unwrap_or_else(|| json!({}));
    if ltl_provider_payload_contains_secret(&sanitized_payload) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_provider_payload_secret_forbidden",
        ));
    }
    if matches!(
        operation_type,
        "document_ingested" | "label_ingested" | "pod_ingested"
    ) && request.attachment_safe == Some(false)
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_provider_attachment_unsafe",
        ));
    }
    let signature_state = ltl_provider_signature_state(route, request)?;
    let event_type = ltl_provider_tracking_event_type(operation_type, request)?;
    let event_at = request.event_at.unwrap_or_else(Utc::now);
    let failure_class = ltl_provider_failure_class(operation_type, request)?;
    let operation_state = ltl_provider_operation_state(operation_type, request)?;
    let provider_correlation_id = clean_optional(&request.provider_correlation_id)
        .or_else(|| Some(ltl_correlation_id(&headers)));
    let duplicate_key = ltl_provider_duplicate_key(&provider_key, family, operation_type, request);
    let payload_hash = Some(ltl_provider_payload_hash(&sanitized_payload));
    let response_summary = request.response_summary.clone().unwrap_or_else(|| {
        json!({
            "operation_type": operation_type,
            "provider_response_state": request.provider_response_state,
            "event_type": event_type,
            "document_type": request.document_type,
            "raw_payload": "redacted"
        })
    });
    if ltl_provider_payload_contains_secret(&response_summary) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_provider_payload_secret_forbidden",
        ));
    }

    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_provider_operation_failed",
        )
    })?;
    select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;

    let account = select_ltl_provider_account_for_update(
        &mut transaction,
        company_name,
        order_id,
        &provider_key,
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_provider_lookup_failed",
        )
    })?
    .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "ltl_provider_account_unknown"))?;

    if ltl_provider_operation_requires_valid_credentials(operation_type)
        && account.credential_state != "valid"
    {
        let code = if account.credential_state == "missing" {
            "ltl_provider_credentials_missing"
        } else {
            "ltl_provider_credentials_invalid"
        };
        return Err(api_error(StatusCode::CONFLICT, code));
    }
    if !ltl_provider_capability_allowed(&account, family, operation_type) {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_provider_capability_disabled",
        ));
    }
    if ltl_provider_outage_blocks(&account, operation_type) {
        return Err(api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "ltl_provider_outage_active",
        ));
    }
    if let Some(duplicate_key) = duplicate_key.as_ref() {
        if !request.allow_duplicate.unwrap_or(false) {
            let existing: Option<(Uuid,)> = sqlx::query_as(
                r#"
                select id from ltl_provider_operations
                where company_name = $1 and order_id = $2 and duplicate_key = $3
                limit 1
                "#,
            )
            .bind(company_name)
            .bind(order_id)
            .bind(duplicate_key)
            .fetch_optional(&mut *transaction)
            .await
            .map_err(|_| {
                api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ltl_provider_duplicate_check_failed",
                )
            })?;
            if existing.is_some() {
                return Err(api_error(
                    StatusCode::CONFLICT,
                    "ltl_provider_duplicate_event",
                ));
            }
        }
    }
    if ltl_provider_is_event_ingestion(family, operation_type)
        && !request.allow_stale.unwrap_or(false)
        && ltl_provider_event_is_stale(&mut transaction, company_name, order_id, event_at)
            .await
            .map_err(|_| {
                api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ltl_provider_stale_check_failed",
                )
            })?
    {
        return Err(api_error(StatusCode::CONFLICT, "ltl_provider_event_stale"));
    }

    let attempt_number =
        ltl_provider_attempt_number(&mut transaction, company_name, order_id, request).await?;
    let operation_id = Uuid::new_v4();
    sqlx::query(
        r#"
        insert into ltl_provider_operations (
            id, company_name, order_id, provider_key, operation_family, operation_type,
            operation_state, provider_correlation_id, provider_request_id,
            provider_response_state, retry_parent_operation_id, attempt_number,
            failure_class, payload_hash, sanitized_payload, response_summary, duplicate_key,
            timeout_at, next_retry_at, dead_letter_reason, manual_recovery_reason, actor_email
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16,
            $17, $18, $19, $20, $21, $22)
        "#,
    )
    .bind(operation_id)
    .bind(company_name)
    .bind(order_id)
    .bind(&provider_key)
    .bind(family)
    .bind(operation_type)
    .bind(&operation_state)
    .bind(&provider_correlation_id)
    .bind(clean_optional(&request.provider_request_id))
    .bind(clean_optional(&request.provider_response_state))
    .bind(request.retry_parent_operation_id)
    .bind(attempt_number)
    .bind(&failure_class)
    .bind(&payload_hash)
    .bind(&sanitized_payload)
    .bind(&response_summary)
    .bind(&duplicate_key)
    .bind(request.timeout_at)
    .bind(request.next_retry_at)
    .bind(clean_optional(&request.reason).filter(|_| operation_state == "dead_letter"))
    .bind(clean_optional(&request.reason).filter(|_| operation_state == "manual_recovery"))
    .bind(&user.email)
    .execute(&mut *transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_provider_operation_failed",
        )
    })?;

    if matches!(family, "webhook") {
        insert_ltl_provider_inbound_event(
            &mut transaction,
            company_name,
            order_id,
            &provider_key,
            operation_type,
            event_type.as_deref().unwrap_or("in_transit"),
            event_at,
            signature_state,
            payload_hash.as_deref(),
            &sanitized_payload,
            request,
        )
        .await?;
    }
    if family == "tender_dispatch" {
        record_ltl_provider_tender_side_effect(
            &mut transaction,
            &user,
            company_name,
            order_id,
            &provider_key,
            operation_id,
            operation_type,
            request,
        )
        .await?;
    }
    if matches!(family, "tracking" | "status" | "webhook")
        || matches!(operation_type, "pod_ingested")
    {
        record_ltl_provider_tracking_side_effect(
            &mut transaction,
            &user,
            &headers,
            company_name,
            order_id,
            &provider_key,
            operation_type,
            event_type.as_deref(),
            event_at,
            request,
        )
        .await?;
    }
    if family == "document" {
        record_ltl_provider_document_side_effect(
            &mut transaction,
            &user,
            company_name,
            order_id,
            &provider_key,
            operation_type,
            request,
        )
        .await?;
    }

    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        route,
        operation_type,
        json!({"provider_key": provider_key, "operation_family": family}),
        json!({"operation_id": operation_id, "operation_state": operation_state, "failure_class": failure_class, "attempt_number": attempt_number}),
        json!(["provider_operation", family]),
        json!(ltl_provider_redacted_fields()),
        json!({
            "provider_correlation_id": provider_correlation_id,
            "provider_event_id": request.provider_event_id,
            "duplicate_key": duplicate_key,
            "payload_hash": payload_hash,
            "signature_state": signature_state,
            "raw_payload": "redacted",
            "response_summary": "stored_redacted"
        }),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_provider_audit_failed"))?;

    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_provider_operation_failed",
        )
    })?;

    Ok(LtlProviderMutationResponse {
        route,
        order_id,
        provider_key,
        operation_id: Some(operation_id),
        operation_family: family.to_string(),
        operation_type: operation_type.to_string(),
        operation_state: operation_state.clone(),
        failure_class: failure_class.clone(),
        retry_required: failure_class.as_deref().is_some_and(|value| {
            matches!(
                value,
                "retryable" | "provider_outage" | "manual_recovery_required"
            )
        }),
        manual_fallback_available: matches!(
            failure_class.as_deref(),
            Some("manual_recovery_required" | "credential_failure" | "provider_outage")
        ),
        blockers: ltl_provider_operation_blockers(&operation_state, failure_class.as_deref()),
        audit_state: "recorded",
        redacted_fields: ltl_provider_redacted_fields(),
    })
}

async fn ltl_accessorial_control_list(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    accessorial_id: Option<Uuid>,
    customer_visible_only: bool,
    route: &'static str,
    permission: fn(&AuthUser) -> bool,
) -> Response {
    let user = match require_ltl_user(&state, &headers, permission).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match fetch_ltl_accessorial_controls(
        db,
        &company_name,
        order_id,
        accessorial_id,
        customer_visible_only,
    )
    .await
    {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_accessorial_controls_query_failed",
            )
        }
    };
    let summary = match ltl_accessorial_control_summary(db, &company_name, order_id).await {
        Ok(summary) => summary,
        Err(_) => json!({"summary_state": "unavailable"}),
    };
    Json(LtlAccessorialControlListResponse {
        route,
        order_id,
        rows,
        summary,
        redacted_fields: ltl_accessorial_redacted_fields(),
    })
    .into_response()
}

async fn ltl_billing_control_list(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    control_group: Option<&'static str>,
    route: &'static str,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_billing).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match fetch_ltl_billing_controls(db, &company_name, order_id, control_group).await {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_customer_billing_controls_query_failed",
            )
        }
    };
    let summary = match ltl_billing_control_summary(db, &company_name, order_id).await {
        Ok(summary) => summary,
        Err(_) => json!({"summary_state": "unavailable"}),
    };
    Json(LtlBillingControlListResponse {
        route,
        order_id,
        rows,
        summary,
        redacted_fields: ltl_billing_redacted_fields(),
    })
    .into_response()
}

async fn fetch_ltl_accessorial_controls(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
    accessorial_id: Option<Uuid>,
    customer_visible_only: bool,
) -> Result<Vec<LtlAccessorialControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlAccessorialControlRow>(
        r#"
        select id, order_id, accessorial_code, accessorial_label, accessorial_state,
            accessorial_cents, billing_handoff_state, customer_visible, blockers, evidence,
            redacted_fields, actor_email, reason, duplicate_key, created_at, updated_at
        from ltl_accessorial_controls
        where company_name = $1
          and order_id = $2
          and ($3::uuid is null or id = $3)
          and ($4::boolean = false or customer_visible = true)
        order by updated_at desc, created_at desc, id
        limit 250
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(accessorial_id)
    .bind(customer_visible_only)
    .fetch_all(db)
    .await
}

async fn ltl_accessorial_control_summary(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
) -> Result<Value, sqlx::Error> {
    let totals: (i64, i64, i64, i64, i64) = sqlx::query_as(
        r#"
        select
            count(*) as total_accessorials,
            count(*) filter (where accessorial_state = 'approved') as approved_accessorials,
            count(*) filter (where accessorial_state = 'disputed') as disputed_accessorials,
            count(*) filter (where billing_handoff_state = 'blocked') as billing_blockers,
            count(*) filter (where customer_visible) as customer_visible_accessorials
        from ltl_accessorial_controls
        where company_name = $1 and order_id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_one(db)
    .await?;

    Ok(json!({
        "summary_state": if totals.3 == 0 { "ready" } else { "blocked" },
        "total_accessorials": totals.0,
        "approved_accessorials": totals.1,
        "disputed_accessorials": totals.2,
        "billing_blockers": totals.3,
        "customer_visible_accessorials": totals.4,
    }))
}

async fn fetch_ltl_billing_controls(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
    control_group: Option<&str>,
) -> Result<Vec<LtlBillingControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlBillingControlRow>(
        r#"
        select id, order_id, control_type, billing_terms, payer, billing_account,
            third_party_payer, invoice_recipient, remittance_profile, tax_jurisdiction,
            surcharge_visibility, currency, billing_contact_name, billing_contact_email,
            validation_state, approval_state, blockers, evidence, redacted_fields,
            actor_email, reason, duplicate_key, created_at, updated_at
        from ltl_customer_billing_controls
        where company_name = $1
          and order_id = $2
          and (
            $3::text is null
            or ($3 = 'third_party_billing' and control_type in (
                'third_party_billing',
                'billing_validation',
                'billing_account_approval',
                'terms_override'
            ))
            or control_type = $3
          )
        order by updated_at desc, created_at desc, id
        limit 250
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(control_group)
    .fetch_all(db)
    .await
}

async fn fetch_ltl_billing_controls_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<Vec<LtlBillingControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlBillingControlRow>(
        r#"
        select id, order_id, control_type, billing_terms, payer, billing_account,
            third_party_payer, invoice_recipient, remittance_profile, tax_jurisdiction,
            surcharge_visibility, currency, billing_contact_name, billing_contact_email,
            validation_state, approval_state, blockers, evidence, redacted_fields,
            actor_email, reason, duplicate_key, created_at, updated_at
        from ltl_customer_billing_controls
        where company_name = $1 and order_id = $2
        order by updated_at desc, created_at desc, id
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_all(&mut **transaction)
    .await
}

async fn ltl_billing_control_summary(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
) -> Result<Value, sqlx::Error> {
    let totals: (i64, i64, i64, i64) = sqlx::query_as(
        r#"
        select
            count(*) as total_controls,
            count(*) filter (where validation_state in ('valid', 'approved')) as valid_controls,
            count(*) filter (where validation_state in ('blocked', 'invalid')) as blocked_controls,
            count(*) filter (where approval_state = 'approved') as approved_controls
        from ltl_customer_billing_controls
        where company_name = $1 and order_id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_one(db)
    .await?;

    Ok(json!({
        "summary_state": if totals.0 > 0 && totals.2 == 0 { "ready" } else { "blocked" },
        "total_controls": totals.0,
        "valid_controls": totals.1,
        "blocked_controls": totals.2,
        "approved_controls": totals.3,
    }))
}

async fn select_ltl_accessorial_control_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    accessorial_id: Uuid,
) -> Result<Option<LtlAccessorialControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlAccessorialControlRow>(
        r#"
        select id, order_id, accessorial_code, accessorial_label, accessorial_state,
            accessorial_cents, billing_handoff_state, customer_visible, blockers, evidence,
            redacted_fields, actor_email, reason, duplicate_key, created_at, updated_at
        from ltl_accessorial_controls
        where company_name = $1 and order_id = $2 and id = $3
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(accessorial_id)
    .fetch_optional(&mut **transaction)
    .await
}

async fn record_ltl_accessorial_control_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    accessorial_id: Option<Uuid>,
    operation_type: &'static str,
    route: &'static str,
    request: &LtlAccessorialControlRequest,
) -> Result<LtlAccessorialControlMutationResponse, Response> {
    let evidence_input = request.evidence.clone().unwrap_or_else(|| json!({}));
    let provider_evidence = request
        .provider_evidence
        .clone()
        .unwrap_or_else(|| json!({}));
    if ltl_provider_payload_contains_secret(&evidence_input)
        || ltl_provider_payload_contains_secret(&provider_evidence)
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_accessorial_provider_payload_forbidden",
        ));
    }
    if let Some(cents) = request.accessorial_cents {
        non_negative_cents(cents, "ltl_accessorial_amount_invalid")?;
    }

    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_accessorial_control_failed",
        )
    })?;
    let snapshot =
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;

    let existing = if let Some(accessorial_id) = accessorial_id {
        Some(
            select_ltl_accessorial_control_for_update(
                &mut transaction,
                company_name,
                order_id,
                accessorial_id,
            )
            .await
            .map_err(|_| {
                api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ltl_accessorial_lookup_failed",
                )
            })?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?,
        )
    } else {
        None
    };

    let accessorial_id = accessorial_id.unwrap_or_else(Uuid::new_v4);
    let accessorial_code = ltl_accessorial_control_code(request, existing.as_ref())?;
    let accessorial_label = clean_optional(&request.accessorial_label)
        .or_else(|| existing.as_ref().map(|row| row.accessorial_label.clone()))
        .unwrap_or_else(|| ltl_accessorial_label(&accessorial_code).to_string());
    let accessorial_state =
        ltl_accessorial_control_state(operation_type, request, existing.as_ref())?;
    let billing_handoff_state =
        ltl_accessorial_billing_handoff_state(operation_type, request, existing.as_ref())?;
    let customer_visible = request
        .customer_visible
        .or_else(|| existing.as_ref().map(|row| row.customer_visible))
        .unwrap_or(false);
    let accessorial_cents = request
        .accessorial_cents
        .or_else(|| existing.as_ref().and_then(|row| row.accessorial_cents));
    let duplicate_key = clean_optional(&request.duplicate_key);
    let actor_email = clean_optional(&request.actor).unwrap_or_else(|| user.email.clone());
    let reason =
        clean_optional(&request.reason).or_else(|| clean_optional(&request.dispute_reason));

    if let Some(duplicate_key) = duplicate_key.as_ref() {
        if !request.allow_duplicate.unwrap_or(false)
            && ltl_accessorial_duplicate_exists(
                &mut transaction,
                company_name,
                order_id,
                accessorial_id,
                duplicate_key,
            )
            .await?
        {
            return Err(api_error(StatusCode::CONFLICT, "ltl_accessorial_duplicate"));
        }
    }

    let blockers = ltl_accessorial_control_blockers(
        operation_type,
        &accessorial_code,
        &accessorial_state,
        &billing_handoff_state,
        customer_visible,
        request,
        existing.as_ref(),
    )?;
    if operation_type == "accessorial_approved"
        && blockers
            .iter()
            .any(|blocker| blocker == "ltl_accessorial_evidence_required")
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_accessorial_evidence_required",
        ));
    }
    if operation_type == "accessorial_billing_handoff_recorded" && !blockers.is_empty() {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_accessorial_billing_handoff_blocked",
        ));
    }

    let evidence = ltl_accessorial_control_evidence(
        operation_type,
        request,
        &evidence_input,
        &provider_evidence,
    );
    sqlx::query(
        r#"
        insert into ltl_accessorial_controls (
            id, company_name, order_id, accessorial_code, accessorial_label,
            accessorial_state, accessorial_cents, billing_handoff_state, customer_visible,
            blockers, evidence, redacted_fields, actor_email, reason, duplicate_key
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
        on conflict (id) do update set
            accessorial_code = excluded.accessorial_code,
            accessorial_label = excluded.accessorial_label,
            accessorial_state = excluded.accessorial_state,
            accessorial_cents = excluded.accessorial_cents,
            billing_handoff_state = excluded.billing_handoff_state,
            customer_visible = excluded.customer_visible,
            blockers = excluded.blockers,
            evidence = ltl_accessorial_controls.evidence || excluded.evidence,
            redacted_fields = excluded.redacted_fields,
            actor_email = excluded.actor_email,
            reason = excluded.reason,
            duplicate_key = coalesce(excluded.duplicate_key, ltl_accessorial_controls.duplicate_key),
            updated_at = now()
        "#,
    )
    .bind(accessorial_id)
    .bind(company_name)
    .bind(order_id)
    .bind(&accessorial_code)
    .bind(&accessorial_label)
    .bind(&accessorial_state)
    .bind(accessorial_cents)
    .bind(&billing_handoff_state)
    .bind(customer_visible)
    .bind(json!(blockers))
    .bind(&evidence)
    .bind(json!(ltl_accessorial_redacted_fields()))
    .bind(&actor_email)
    .bind(&reason)
    .bind(&duplicate_key)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_accessorial_control_failed"))?;

    upsert_ltl_accessorial_order_row(
        &mut transaction,
        company_name,
        order_id,
        &accessorial_code,
        &accessorial_label,
        accessorial_cents,
        ltl_accessorial_evidence_required(&accessorial_code),
        request,
        &accessorial_state,
    )
    .await?;
    apply_ltl_accessorial_billing_side_effect(
        &mut transaction,
        &user,
        company_name,
        order_id,
        &billing_handoff_state,
        &blockers,
    )
    .await?;

    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        route,
        operation_type,
        json!({
            "status": snapshot.status,
            "billing_state": snapshot.billing_state,
            "existing_accessorial": existing.as_ref().map(|row| row.id),
        }),
        json!({
            "accessorial_id": accessorial_id,
            "accessorial_code": accessorial_code,
            "accessorial_state": accessorial_state,
            "billing_handoff_state": billing_handoff_state,
            "customer_visible": customer_visible,
            "blockers": blockers,
        }),
        json!(["accessorial", "billing_handoff", "customer_visibility"]),
        json!(ltl_accessorial_redacted_fields()),
        json!({
            "actor": actor_email,
            "reason": reason,
            "duplicate_key": duplicate_key,
            "evidence_hash": ltl_provider_payload_hash(&evidence),
            "provider_evidence": "stored_redacted",
        }),
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_accessorial_audit_failed",
        )
    })?;

    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_accessorial_control_failed",
        )
    })?;

    Ok(LtlAccessorialControlMutationResponse {
        route,
        order_id,
        accessorial_id,
        accessorial_code,
        accessorial_state,
        billing_handoff_state,
        blockers,
        audit_state: "recorded",
        redacted_fields: ltl_accessorial_redacted_fields(),
    })
}

async fn ltl_accessorial_duplicate_exists(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    accessorial_id: Uuid,
    duplicate_key: &str,
) -> Result<bool, Response> {
    let existing: Option<(Uuid,)> = sqlx::query_as(
        r#"
        select id from ltl_accessorial_controls
        where company_name = $1 and order_id = $2 and duplicate_key = $3 and id <> $4
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(duplicate_key)
    .bind(accessorial_id)
    .fetch_optional(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_accessorial_duplicate_check_failed",
        )
    })?;
    Ok(existing.is_some())
}

async fn upsert_ltl_accessorial_order_row(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    accessorial_code: &str,
    accessorial_label: &str,
    accessorial_cents: Option<i64>,
    evidence_required: bool,
    request: &LtlAccessorialControlRequest,
    accessorial_state: &str,
) -> Result<(), Response> {
    let evidence_document_ids = request.evidence_document_ids.clone().unwrap_or_default();
    let approval_state = match accessorial_state {
        "approved" | "billed" | "billing_ready" | "customer_visible" => "approved",
        "rejected" => "rejected",
        "requested" | "disputed" | "provider_evidence" | "blocked" => "pending",
        _ => "not_required",
    };
    let updated = sqlx::query(
        r#"
        update ltl_order_accessorials
        set accessorial_label = $4,
            charge_cents = $5,
            evidence_required = $6,
            evidence_document_ids = $7,
            approval_state = $8,
            updated_at = now()
        where company_name = $1 and order_id = $2 and lower(trim(accessorial_code)) = lower(trim($3))
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(accessorial_code)
    .bind(accessorial_label)
    .bind(accessorial_cents)
    .bind(evidence_required)
    .bind(&evidence_document_ids)
    .bind(approval_state)
    .execute(&mut **transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_accessorial_order_update_failed"))?;
    if updated.rows_affected() == 0 {
        sqlx::query(
            r#"
            insert into ltl_order_accessorials (
                id, company_name, order_id, accessorial_code, accessorial_label,
                charge_cents, evidence_required, evidence_document_ids, approval_state
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(accessorial_code)
        .bind(accessorial_label)
        .bind(accessorial_cents)
        .bind(evidence_required)
        .bind(&evidence_document_ids)
        .bind(approval_state)
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_accessorial_order_update_failed",
            )
        })?;
    }
    Ok(())
}

async fn apply_ltl_accessorial_billing_side_effect(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    company_name: &str,
    order_id: Uuid,
    billing_handoff_state: &str,
    blockers: &[String],
) -> Result<(), Response> {
    if billing_handoff_state == "not_ready" {
        return Ok(());
    }
    let billing_state = if blockers.is_empty() {
        "ready"
    } else {
        "blocked"
    };
    sqlx::query(
        r#"
        insert into ltl_order_billing_state (
            id, company_name, order_id, billing_state, readiness_blockers,
            carrier_invoice_state, updated_at
        )
        values ($1, $2, $3, $4, $5::jsonb, 'not_received', now())
        on conflict (company_name, order_id) do update set
            billing_state = excluded.billing_state,
            readiness_blockers = excluded.readiness_blockers,
            updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(billing_state)
    .bind(json!(blockers))
    .execute(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_accessorial_billing_state_failed",
        )
    })?;
    if blockers.is_empty() {
        sqlx::query(
            r#"
            update ltl_orders
            set billing_state = case
                    when billing_state in ('handed_off', 'invoiced', 'closed') then billing_state
                    else 'ready'
                end,
                updated_at = now(),
                updated_by_user_id = $3,
                updated_by = $4
            where company_name = $1 and id = $2
            "#,
        )
        .bind(company_name)
        .bind(order_id)
        .bind(user.id)
        .bind(&user.email)
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_accessorial_billing_state_failed",
            )
        })?;
    }
    Ok(())
}

async fn record_ltl_billing_control_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    control_type: &'static str,
    route: &'static str,
    request: &LtlBillingControlRequest,
) -> Result<LtlBillingControlMutationResponse, Response> {
    let evidence_input = request.evidence.clone().unwrap_or_else(|| json!({}));
    if ltl_provider_payload_contains_secret(&evidence_input) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_billing_payload_secret_forbidden",
        ));
    }
    let billing_terms = ltl_billing_terms_for_control(control_type, request)?;
    let mut validation_state = ltl_billing_validation_state(control_type, request);
    let approval_state = ltl_billing_approval_state(control_type, request)?;
    let blockers = ltl_billing_control_blockers(control_type, request, billing_terms.as_deref())?;
    if !blockers.is_empty() {
        validation_state = "blocked".to_string();
    }
    let duplicate_key = clean_optional(&request.duplicate_key);
    let actor_email = clean_optional(&request.actor).unwrap_or_else(|| user.email.clone());

    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_customer_billing_control_failed",
        )
    })?;
    let snapshot =
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    let control_id = Uuid::new_v4();

    if let Some(duplicate_key) = duplicate_key.as_ref() {
        if !request.allow_duplicate.unwrap_or(false)
            && ltl_customer_billing_duplicate_exists(
                &mut transaction,
                company_name,
                order_id,
                duplicate_key,
            )
            .await?
        {
            return Err(api_error(
                StatusCode::CONFLICT,
                "ltl_customer_billing_duplicate",
            ));
        }
    }

    let evidence = ltl_billing_control_evidence(control_type, request, &evidence_input);
    sqlx::query(
        r#"
        insert into ltl_customer_billing_controls (
            id, company_name, order_id, control_type, billing_terms, payer, billing_account,
            third_party_payer, invoice_recipient, remittance_profile, tax_jurisdiction,
            surcharge_visibility, currency, billing_contact_name, billing_contact_email,
            validation_state, approval_state, blockers, evidence, redacted_fields,
            actor_email, reason, duplicate_key
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13,
            $14, $15, $16, $17, $18, $19, $20, $21, $22, $23)
        "#,
    )
    .bind(control_id)
    .bind(company_name)
    .bind(order_id)
    .bind(control_type)
    .bind(&billing_terms)
    .bind(clean_optional(&request.payer))
    .bind(clean_optional(&request.billing_account))
    .bind(clean_optional(&request.third_party_payer))
    .bind(clean_optional(&request.invoice_recipient))
    .bind(clean_optional(&request.remittance_profile))
    .bind(clean_optional(&request.tax_jurisdiction))
    .bind(clean_optional(&request.surcharge_visibility))
    .bind(ltl_currency_code(&request.currency)?)
    .bind(clean_optional(&request.billing_contact_name))
    .bind(clean_optional(&request.billing_contact_email))
    .bind(&validation_state)
    .bind(&approval_state)
    .bind(json!(blockers))
    .bind(&evidence)
    .bind(json!(ltl_billing_redacted_fields()))
    .bind(&actor_email)
    .bind(clean_optional(&request.reason).or_else(|| clean_optional(&request.override_reason)))
    .bind(&duplicate_key)
    .execute(&mut *transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_customer_billing_control_failed",
        )
    })?;

    apply_ltl_billing_control_side_effect(
        &mut transaction,
        company_name,
        order_id,
        control_type,
        &blockers,
    )
    .await?;

    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        route,
        control_type,
        json!({"status": snapshot.status, "billing_state": snapshot.billing_state}),
        json!({
            "control_id": control_id,
            "control_type": control_type,
            "billing_terms": billing_terms,
            "validation_state": validation_state,
            "approval_state": approval_state,
            "blockers": blockers,
        }),
        json!(["customer_billing", control_type]),
        json!(ltl_billing_redacted_fields()),
        json!({
            "actor": actor_email,
            "duplicate_key": duplicate_key,
            "evidence_hash": ltl_provider_payload_hash(&evidence),
            "billing_account": "redacted",
            "restricted_note": "redacted",
        }),
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_customer_billing_audit_failed",
        )
    })?;

    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_customer_billing_control_failed",
        )
    })?;

    Ok(LtlBillingControlMutationResponse {
        route,
        order_id,
        control_id,
        control_type: control_type.to_string(),
        billing_terms,
        validation_state,
        approval_state,
        blockers,
        audit_state: "recorded",
        redacted_fields: ltl_billing_redacted_fields(),
    })
}

async fn ltl_customer_billing_duplicate_exists(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    duplicate_key: &str,
) -> Result<bool, Response> {
    let existing: Option<(Uuid,)> = sqlx::query_as(
        r#"
        select id from ltl_customer_billing_controls
        where company_name = $1 and order_id = $2 and duplicate_key = $3
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(duplicate_key)
    .fetch_optional(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_customer_billing_duplicate_check_failed",
        )
    })?;
    Ok(existing.is_some())
}

async fn apply_ltl_billing_control_side_effect(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    control_type: &str,
    blockers: &[String],
) -> Result<(), Response> {
    if !matches!(
        control_type,
        "billing_validation"
            | "billing_account_approval"
            | "terms_override"
            | "customer_billing_rule"
            | "tax_surcharge"
            | "currency"
            | "billing_contact"
    ) {
        return Ok(());
    }
    let billing_state = if blockers.is_empty() {
        "ready"
    } else {
        "blocked"
    };
    sqlx::query(
        r#"
        insert into ltl_order_billing_state (
            id, company_name, order_id, billing_state, readiness_blockers,
            carrier_invoice_state, updated_at
        )
        values ($1, $2, $3, $4, $5::jsonb, 'not_received', now())
        on conflict (company_name, order_id) do update set
            billing_state = excluded.billing_state,
            readiness_blockers = excluded.readiness_blockers,
            updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(billing_state)
    .bind(json!(blockers))
    .execute(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_customer_billing_state_failed",
        )
    })?;
    Ok(())
}

async fn ltl_carrier_invoice_audit_list(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    invoice_audit_id: Option<Uuid>,
    route: &'static str,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_billing).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match fetch_ltl_carrier_invoice_audit_controls(
        db,
        &company_name,
        order_id,
        invoice_audit_id,
    )
    .await
    {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_carrier_invoice_audit_query_failed",
            )
        }
    };
    Json(LtlCarrierInvoiceAuditListResponse {
        route,
        order_id,
        summary: ltl_carrier_invoice_audit_summary_from_rows(&rows),
        rows,
        redacted_fields: ltl_carrier_invoice_audit_redacted_fields(),
    })
    .into_response()
}

async fn fetch_ltl_carrier_invoice_audit_controls(
    db: &PgPool,
    company_name: &str,
    order_id: Uuid,
    invoice_audit_id: Option<Uuid>,
) -> Result<Vec<LtlCarrierInvoiceAuditControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlCarrierInvoiceAuditControlRow>(
        r#"
        select id, order_id, invoice_id, carrier, control_type, invoice_state,
            carrier_invoice_cents, selected_quote_cents, tender_cents,
            accessorial_cents, fuel_cents, reweigh_reclass_cents,
            detention_cents, storage_cents, guaranteed_service_cents,
            approved_override_cents, expected_total_cents, variance_cents,
            overcharge_cents, undercharge_cents, variance_state,
            manager_approval_state, lock_state, document_ids, blockers,
            evidence, redacted_fields, actor_email, reason, duplicate_key,
            created_at, updated_at
        from ltl_carrier_invoice_audit_controls
        where company_name = $1 and order_id = $2
          and ($3::uuid is null or id = $3)
        order by updated_at desc, created_at desc, id
        limit 250
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(invoice_audit_id)
    .fetch_all(db)
    .await
}

async fn fetch_ltl_carrier_invoice_audit_controls_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<Vec<LtlCarrierInvoiceAuditControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlCarrierInvoiceAuditControlRow>(
        r#"
        select id, order_id, invoice_id, carrier, control_type, invoice_state,
            carrier_invoice_cents, selected_quote_cents, tender_cents,
            accessorial_cents, fuel_cents, reweigh_reclass_cents,
            detention_cents, storage_cents, guaranteed_service_cents,
            approved_override_cents, expected_total_cents, variance_cents,
            overcharge_cents, undercharge_cents, variance_state,
            manager_approval_state, lock_state, document_ids, blockers,
            evidence, redacted_fields, actor_email, reason, duplicate_key,
            created_at, updated_at
        from ltl_carrier_invoice_audit_controls
        where company_name = $1 and order_id = $2
        order by updated_at desc, created_at desc, id
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_all(&mut **transaction)
    .await
}

async fn select_ltl_carrier_invoice_audit_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    invoice_audit_id: Uuid,
) -> Result<Option<LtlCarrierInvoiceAuditControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlCarrierInvoiceAuditControlRow>(
        r#"
        select id, order_id, invoice_id, carrier, control_type, invoice_state,
            carrier_invoice_cents, selected_quote_cents, tender_cents,
            accessorial_cents, fuel_cents, reweigh_reclass_cents,
            detention_cents, storage_cents, guaranteed_service_cents,
            approved_override_cents, expected_total_cents, variance_cents,
            overcharge_cents, undercharge_cents, variance_state,
            manager_approval_state, lock_state, document_ids, blockers,
            evidence, redacted_fields, actor_email, reason, duplicate_key,
            created_at, updated_at
        from ltl_carrier_invoice_audit_controls
        where company_name = $1 and order_id = $2 and id = $3
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(invoice_audit_id)
    .fetch_optional(&mut **transaction)
    .await
}

async fn ltl_overcharge_dispute_list(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    dispute_id: Option<Uuid>,
    route: &'static str,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_billing).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows = match fetch_ltl_overcharge_dispute_controls(db, &company_name, order_id, dispute_id)
        .await
    {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_overcharge_dispute_query_failed",
            )
        }
    };
    Json(LtlOverchargeDisputeListResponse {
        route,
        order_id,
        summary: ltl_overcharge_dispute_summary_from_rows(&rows),
        rows,
        redacted_fields: ltl_overcharge_dispute_redacted_fields(),
    })
    .into_response()
}

async fn fetch_ltl_overcharge_dispute_controls(
    db: &PgPool,
    company_name: &str,
    order_id: Uuid,
    dispute_id: Option<Uuid>,
) -> Result<Vec<LtlOverchargeDisputeControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlOverchargeDisputeControlRow>(
        r#"
        select id, order_id, carrier_invoice_audit_id, invoice_id, carrier,
            dispute_state, dispute_amount_cents, deadline, submitted_at,
            carrier_response_state, carrier_response_cents, escalation_state,
            accounting_hold_state, document_ids, provider_evidence, blockers,
            evidence, redacted_fields, actor_email, reason, duplicate_key,
            created_at, updated_at
        from ltl_overcharge_dispute_controls
        where company_name = $1 and order_id = $2
          and ($3::uuid is null or id = $3)
        order by updated_at desc, created_at desc, id
        limit 250
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(dispute_id)
    .fetch_all(db)
    .await
}

async fn fetch_ltl_overcharge_dispute_controls_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<Vec<LtlOverchargeDisputeControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlOverchargeDisputeControlRow>(
        r#"
        select id, order_id, carrier_invoice_audit_id, invoice_id, carrier,
            dispute_state, dispute_amount_cents, deadline, submitted_at,
            carrier_response_state, carrier_response_cents, escalation_state,
            accounting_hold_state, document_ids, provider_evidence, blockers,
            evidence, redacted_fields, actor_email, reason, duplicate_key,
            created_at, updated_at
        from ltl_overcharge_dispute_controls
        where company_name = $1 and order_id = $2
        order by updated_at desc, created_at desc, id
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_all(&mut **transaction)
    .await
}

async fn select_ltl_overcharge_dispute_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    dispute_id: Uuid,
) -> Result<Option<LtlOverchargeDisputeControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlOverchargeDisputeControlRow>(
        r#"
        select id, order_id, carrier_invoice_audit_id, invoice_id, carrier,
            dispute_state, dispute_amount_cents, deadline, submitted_at,
            carrier_response_state, carrier_response_cents, escalation_state,
            accounting_hold_state, document_ids, provider_evidence, blockers,
            evidence, redacted_fields, actor_email, reason, duplicate_key,
            created_at, updated_at
        from ltl_overcharge_dispute_controls
        where company_name = $1 and order_id = $2 and id = $3
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(dispute_id)
    .fetch_optional(&mut **transaction)
    .await
}

async fn ltl_customer_rebill_list(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    rebill_id: Option<Uuid>,
    route: &'static str,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_billing).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows =
        match fetch_ltl_customer_rebill_controls(db, &company_name, order_id, rebill_id).await {
            Ok(rows) => rows,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ltl_customer_rebill_query_failed",
                )
            }
        };
    Json(LtlCustomerRebillListResponse {
        route,
        order_id,
        summary: ltl_customer_rebill_summary_from_rows(&rows),
        rows,
        redacted_fields: ltl_customer_rebill_redacted_fields(),
    })
    .into_response()
}

async fn fetch_ltl_customer_rebill_controls(
    db: &PgPool,
    company_name: &str,
    order_id: Uuid,
    rebill_id: Option<Uuid>,
) -> Result<Vec<LtlCustomerRebillControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlCustomerRebillControlRow>(
        r#"
        select id, order_id, invoice_id, source_type, control_type,
            carrier_cost_delta_cents, customer_rebill_cents, credit_cents,
            adjustment_cents, approval_state, customer_dispute_state,
            customer_visibility_state, notification_state, release_state,
            document_ids, linked_overcharge_dispute_id, linked_claim_id,
            blockers, evidence, redacted_fields, actor_email, reason,
            duplicate_key, created_at, updated_at
        from ltl_customer_rebill_controls
        where company_name = $1 and order_id = $2
          and ($3::uuid is null or id = $3)
        order by updated_at desc, created_at desc, id
        limit 250
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(rebill_id)
    .fetch_all(db)
    .await
}

async fn fetch_ltl_customer_rebill_controls_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<Vec<LtlCustomerRebillControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlCustomerRebillControlRow>(
        r#"
        select id, order_id, invoice_id, source_type, control_type,
            carrier_cost_delta_cents, customer_rebill_cents, credit_cents,
            adjustment_cents, approval_state, customer_dispute_state,
            customer_visibility_state, notification_state, release_state,
            document_ids, linked_overcharge_dispute_id, linked_claim_id,
            blockers, evidence, redacted_fields, actor_email, reason,
            duplicate_key, created_at, updated_at
        from ltl_customer_rebill_controls
        where company_name = $1 and order_id = $2
        order by updated_at desc, created_at desc, id
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_all(&mut **transaction)
    .await
}

async fn select_ltl_customer_rebill_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    rebill_id: Uuid,
) -> Result<Option<LtlCustomerRebillControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlCustomerRebillControlRow>(
        r#"
        select id, order_id, invoice_id, source_type, control_type,
            carrier_cost_delta_cents, customer_rebill_cents, credit_cents,
            adjustment_cents, approval_state, customer_dispute_state,
            customer_visibility_state, notification_state, release_state,
            document_ids, linked_overcharge_dispute_id, linked_claim_id,
            blockers, evidence, redacted_fields, actor_email, reason,
            duplicate_key, created_at, updated_at
        from ltl_customer_rebill_controls
        where company_name = $1 and order_id = $2 and id = $3
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(rebill_id)
    .fetch_optional(&mut **transaction)
    .await
}

async fn record_ltl_carrier_invoice_audit_transaction(
    db: PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    invoice_audit_id: Option<Uuid>,
    operation_type: &'static str,
    route: &'static str,
    request: &LtlCarrierInvoiceAuditRequest,
) -> Result<LtlCarrierInvoiceAuditMutationResponse, Response> {
    let evidence_input = request.evidence.clone().unwrap_or_else(|| json!({}));
    if ltl_provider_payload_contains_secret(&evidence_input) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_carrier_invoice_payload_forbidden",
        ));
    }

    let control_id = request
        .invoice_audit_id
        .or(invoice_audit_id)
        .unwrap_or_else(Uuid::new_v4);
    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_carrier_invoice_audit_failed",
        )
    })?;
    let snapshot =
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    let existing = select_ltl_carrier_invoice_audit_for_update(
        &mut transaction,
        company_name,
        order_id,
        control_id,
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_carrier_invoice_lookup_failed",
        )
    })?;

    if existing.as_ref().is_some_and(|row| {
        row.lock_state == "locked" && operation_type != "carrier_invoice_document_linked"
    }) {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_carrier_invoice_locked",
        ));
    }

    let invoice_id = request
        .invoice_id
        .or_else(|| existing.as_ref().map(|row| row.invoice_id))
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_carrier_invoice_id_required"))?;
    let carrier = clean_optional(&request.carrier)
        .or_else(|| existing.as_ref().map(|row| row.carrier.clone()))
        .ok_or_else(|| {
            api_error(
                StatusCode::BAD_REQUEST,
                "ltl_carrier_invoice_carrier_required",
            )
        })?;
    let carrier_invoice_cents = non_negative_cents(
        request
            .carrier_invoice_cents
            .or_else(|| existing.as_ref().map(|row| row.carrier_invoice_cents))
            .unwrap_or(0),
        "ltl_carrier_invoice_amount_invalid",
    )?;
    let selected_quote_cents = non_negative_cents(
        request
            .selected_quote_cents
            .or(request.quoted_total_cents)
            .or_else(|| existing.as_ref().map(|row| row.selected_quote_cents))
            .unwrap_or(0),
        "ltl_carrier_invoice_amount_invalid",
    )?;
    let tender_cents = request
        .tender_cents
        .or_else(|| existing.as_ref().and_then(|row| row.tender_cents));
    if let Some(cents) = tender_cents {
        non_negative_cents(cents, "ltl_carrier_invoice_amount_invalid")?;
    }
    let accessorial_cents = non_negative_cents(
        request
            .accessorial_cents
            .or_else(|| existing.as_ref().map(|row| row.accessorial_cents))
            .unwrap_or(0),
        "ltl_carrier_invoice_amount_invalid",
    )?;
    let fuel_cents = non_negative_cents(
        request
            .fuel_cents
            .or_else(|| existing.as_ref().map(|row| row.fuel_cents))
            .unwrap_or(0),
        "ltl_carrier_invoice_amount_invalid",
    )?;
    let reweigh_reclass_cents = non_negative_cents(
        request
            .reweigh_reclass_cents
            .or_else(|| existing.as_ref().map(|row| row.reweigh_reclass_cents))
            .unwrap_or(0),
        "ltl_carrier_invoice_amount_invalid",
    )?;
    let detention_cents = non_negative_cents(
        request
            .detention_cents
            .or_else(|| existing.as_ref().map(|row| row.detention_cents))
            .unwrap_or(0),
        "ltl_carrier_invoice_amount_invalid",
    )?;
    let storage_cents = non_negative_cents(
        request
            .storage_cents
            .or_else(|| existing.as_ref().map(|row| row.storage_cents))
            .unwrap_or(0),
        "ltl_carrier_invoice_amount_invalid",
    )?;
    let guaranteed_service_cents = non_negative_cents(
        request
            .guaranteed_service_cents
            .or_else(|| existing.as_ref().map(|row| row.guaranteed_service_cents))
            .unwrap_or(0),
        "ltl_carrier_invoice_amount_invalid",
    )?;
    let approved_override_cents = non_negative_cents(
        request
            .approved_override_cents
            .or_else(|| existing.as_ref().map(|row| row.approved_override_cents))
            .unwrap_or(0),
        "ltl_carrier_invoice_amount_invalid",
    )?;
    let expected_total_cents = selected_quote_cents
        + accessorial_cents
        + fuel_cents
        + reweigh_reclass_cents
        + detention_cents
        + storage_cents
        + guaranteed_service_cents
        + approved_override_cents;
    let variance_cents = carrier_invoice_cents - expected_total_cents;
    let overcharge_cents = variance_cents.max(0);
    let undercharge_cents = (-variance_cents).max(0);
    let variance_threshold_cents = non_negative_cents(
        request.variance_threshold_cents.unwrap_or(500),
        "ltl_carrier_invoice_variance_threshold_invalid",
    )?;
    let document_ids = ltl_carrier_invoice_document_ids(request, existing.as_ref());
    let invoice_state = ltl_carrier_invoice_state(
        operation_type,
        request,
        existing.as_ref(),
        variance_cents,
        variance_threshold_cents,
        &document_ids,
    )?;
    let variance_state = ltl_carrier_invoice_variance_state(
        operation_type,
        variance_cents,
        variance_threshold_cents,
        &invoice_state,
    );
    let manager_approval_state = ltl_carrier_invoice_manager_state(
        operation_type,
        request,
        variance_cents,
        variance_threshold_cents,
    )?;
    let lock_state = ltl_carrier_invoice_lock_state(operation_type, request, existing.as_ref())?;
    let duplicate_key = clean_optional(&request.duplicate_key);
    let actor_email = clean_optional(&request.actor).unwrap_or_else(|| user.email.clone());
    let reason = clean_optional(&request.reason);

    if !request.allow_duplicate.unwrap_or(false)
        && ltl_carrier_invoice_duplicate_invoice_exists(
            &mut transaction,
            company_name,
            order_id,
            control_id,
            invoice_id,
        )
        .await?
    {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_carrier_invoice_duplicate",
        ));
    }
    if let Some(duplicate_key) = duplicate_key.as_ref() {
        if !request.allow_duplicate.unwrap_or(false)
            && ltl_carrier_invoice_duplicate_key_exists(
                &mut transaction,
                company_name,
                order_id,
                control_id,
                duplicate_key,
            )
            .await?
        {
            return Err(api_error(
                StatusCode::CONFLICT,
                "ltl_carrier_invoice_duplicate",
            ));
        }
    }

    let blockers = ltl_carrier_invoice_blockers(
        operation_type,
        request,
        variance_cents,
        variance_threshold_cents,
        &invoice_state,
        &manager_approval_state,
        &document_ids,
        tender_cents,
        expected_total_cents,
    )?;
    let evidence = ltl_carrier_invoice_audit_evidence(
        operation_type,
        request,
        &evidence_input,
        expected_total_cents,
        variance_cents,
        overcharge_cents,
        undercharge_cents,
        &document_ids,
    );

    sqlx::query(
        r#"
        insert into ltl_carrier_invoice_audit_controls (
            id, company_name, order_id, invoice_id, carrier, control_type,
            invoice_state, carrier_invoice_cents, selected_quote_cents, tender_cents,
            accessorial_cents, fuel_cents, reweigh_reclass_cents, detention_cents,
            storage_cents, guaranteed_service_cents, approved_override_cents,
            expected_total_cents, variance_cents, overcharge_cents,
            undercharge_cents, variance_state, manager_approval_state,
            lock_state, document_ids, blockers, evidence, redacted_fields,
            actor_email, reason, duplicate_key
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10,
            $11, $12, $13, $14, $15, $16, $17, $18, $19,
            $20, $21, $22, $23, $24, $25, $26, $27, $28,
            $29, $30, $31)
        on conflict (id) do update set
            carrier = excluded.carrier,
            control_type = excluded.control_type,
            invoice_state = excluded.invoice_state,
            carrier_invoice_cents = excluded.carrier_invoice_cents,
            selected_quote_cents = excluded.selected_quote_cents,
            tender_cents = excluded.tender_cents,
            accessorial_cents = excluded.accessorial_cents,
            fuel_cents = excluded.fuel_cents,
            reweigh_reclass_cents = excluded.reweigh_reclass_cents,
            detention_cents = excluded.detention_cents,
            storage_cents = excluded.storage_cents,
            guaranteed_service_cents = excluded.guaranteed_service_cents,
            approved_override_cents = excluded.approved_override_cents,
            expected_total_cents = excluded.expected_total_cents,
            variance_cents = excluded.variance_cents,
            overcharge_cents = excluded.overcharge_cents,
            undercharge_cents = excluded.undercharge_cents,
            variance_state = excluded.variance_state,
            manager_approval_state = excluded.manager_approval_state,
            lock_state = excluded.lock_state,
            document_ids = excluded.document_ids,
            blockers = excluded.blockers,
            evidence = ltl_carrier_invoice_audit_controls.evidence || excluded.evidence,
            redacted_fields = excluded.redacted_fields,
            actor_email = excluded.actor_email,
            reason = excluded.reason,
            duplicate_key = coalesce(excluded.duplicate_key, ltl_carrier_invoice_audit_controls.duplicate_key),
            updated_at = now()
        where ltl_carrier_invoice_audit_controls.company_name = excluded.company_name
          and ltl_carrier_invoice_audit_controls.order_id = excluded.order_id
        "#,
    )
    .bind(control_id)
    .bind(company_name)
    .bind(order_id)
    .bind(invoice_id)
    .bind(&carrier)
    .bind(ltl_carrier_invoice_control_type(operation_type))
    .bind(&invoice_state)
    .bind(carrier_invoice_cents)
    .bind(selected_quote_cents)
    .bind(tender_cents)
    .bind(accessorial_cents)
    .bind(fuel_cents)
    .bind(reweigh_reclass_cents)
    .bind(detention_cents)
    .bind(storage_cents)
    .bind(guaranteed_service_cents)
    .bind(approved_override_cents)
    .bind(expected_total_cents)
    .bind(variance_cents)
    .bind(overcharge_cents)
    .bind(undercharge_cents)
    .bind(&variance_state)
    .bind(&manager_approval_state)
    .bind(&lock_state)
    .bind(&document_ids)
    .bind(json!(blockers))
    .bind(&evidence)
    .bind(json!(ltl_carrier_invoice_audit_redacted_fields()))
    .bind(&actor_email)
    .bind(&reason)
    .bind(&duplicate_key)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_carrier_invoice_audit_failed"))?;

    apply_ltl_carrier_invoice_side_effect(
        &mut transaction,
        &user,
        company_name,
        order_id,
        invoice_id,
        &invoice_state,
        &document_ids,
        &blockers,
    )
    .await?;

    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        route,
        operation_type,
        json!({"status": snapshot.status, "billing_state": snapshot.billing_state}),
        json!({
            "invoice_audit_id": control_id,
            "invoice_id": invoice_id,
            "invoice_state": invoice_state,
            "variance_state": variance_state,
            "expected_total_cents": expected_total_cents,
            "variance_cents": variance_cents,
            "overcharge_cents": overcharge_cents,
            "undercharge_cents": undercharge_cents,
            "document_count": document_ids.len(),
            "blockers": blockers,
        }),
        json!([
            "carrier_invoice",
            "invoice_variance",
            "billing_readiness",
            "documents"
        ]),
        json!(ltl_carrier_invoice_audit_redacted_fields()),
        json!({
            "actor": actor_email,
            "duplicate_key": duplicate_key,
            "evidence_hash": ltl_provider_payload_hash(&evidence),
            "carrier_invoice_private_fields": "redacted",
        }),
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_carrier_invoice_audit_log_failed",
        )
    })?;

    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_carrier_invoice_audit_failed",
        )
    })?;

    Ok(LtlCarrierInvoiceAuditMutationResponse {
        route,
        order_id,
        invoice_audit_id: control_id,
        invoice_id,
        invoice_state,
        variance_state,
        expected_total_cents,
        variance_cents,
        overcharge_cents,
        undercharge_cents,
        billing_state: if blockers.is_empty() {
            "ready"
        } else {
            "blocked"
        },
        blockers,
        audit_state: "recorded",
        redacted_fields: ltl_carrier_invoice_audit_redacted_fields(),
    })
}

async fn record_ltl_overcharge_dispute_transaction(
    db: PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    dispute_id: Option<Uuid>,
    operation_type: &'static str,
    route: &'static str,
    request: &LtlOverchargeDisputeRequest,
) -> Result<LtlOverchargeDisputeMutationResponse, Response> {
    let evidence_input = request.evidence.clone().unwrap_or_else(|| json!({}));
    let provider_evidence = request
        .provider_evidence
        .clone()
        .unwrap_or_else(|| json!({}));
    if ltl_provider_payload_contains_secret(&evidence_input)
        || ltl_provider_payload_contains_secret(&provider_evidence)
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_overcharge_dispute_payload_forbidden",
        ));
    }

    let control_id = request
        .dispute_id
        .or(dispute_id)
        .unwrap_or_else(Uuid::new_v4);
    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_overcharge_dispute_failed",
        )
    })?;
    let snapshot =
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    let existing = select_ltl_overcharge_dispute_for_update(
        &mut transaction,
        company_name,
        order_id,
        control_id,
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_overcharge_dispute_lookup_failed",
        )
    })?;
    let carrier_invoice_audit_id = request.carrier_invoice_audit_id.or_else(|| {
        existing
            .as_ref()
            .and_then(|row| row.carrier_invoice_audit_id)
    });
    let invoice_id = request
        .invoice_id
        .or_else(|| existing.as_ref().and_then(|row| row.invoice_id));
    let carrier = clean_optional(&request.carrier)
        .or_else(|| existing.as_ref().and_then(|row| row.carrier.clone()));
    let dispute_amount_cents = non_negative_cents(
        request
            .dispute_amount_cents
            .or_else(|| existing.as_ref().map(|row| row.dispute_amount_cents))
            .unwrap_or(0),
        "ltl_overcharge_dispute_amount_required",
    )?;
    let deadline = clean_optional(&request.deadline)
        .or_else(|| existing.as_ref().and_then(|row| row.deadline.clone()));
    let submitted_at = request
        .submitted_at
        .or_else(|| existing.as_ref().and_then(|row| row.submitted_at))
        .or_else(|| (operation_type == "overcharge_dispute_submitted").then(Utc::now));
    let dispute_state = ltl_overcharge_dispute_state(operation_type, request, existing.as_ref())?;
    let carrier_response_state =
        ltl_overcharge_carrier_response_state(operation_type, request, existing.as_ref())?;
    let carrier_response_cents = request
        .carrier_response_cents
        .or_else(|| existing.as_ref().and_then(|row| row.carrier_response_cents));
    if let Some(cents) = carrier_response_cents {
        non_negative_cents(cents, "ltl_overcharge_dispute_response_amount_invalid")?;
    }
    let escalation_state =
        ltl_overcharge_escalation_state(operation_type, request, existing.as_ref())?;
    let accounting_hold_state = ltl_overcharge_accounting_hold_state(
        operation_type,
        request,
        &dispute_state,
        existing.as_ref(),
    )?;
    let document_ids = ltl_overcharge_document_ids(request, existing.as_ref());
    let duplicate_key = clean_optional(&request.duplicate_key);
    let actor_email = clean_optional(&request.actor).unwrap_or_else(|| user.email.clone());
    let reason = clean_optional(&request.reason).or_else(|| clean_optional(&request.status_note));

    if let Some(duplicate_key) = duplicate_key.as_ref() {
        if !request.allow_duplicate.unwrap_or(false)
            && ltl_overcharge_duplicate_exists(
                &mut transaction,
                company_name,
                order_id,
                control_id,
                duplicate_key,
            )
            .await?
        {
            return Err(api_error(
                StatusCode::CONFLICT,
                "ltl_overcharge_dispute_duplicate",
            ));
        }
    }

    let blockers = ltl_overcharge_dispute_blockers(
        operation_type,
        request,
        carrier_invoice_audit_id,
        invoice_id,
        carrier.as_deref(),
        dispute_amount_cents,
        deadline.as_deref(),
        &dispute_state,
        &document_ids,
        &provider_evidence,
    )?;
    let evidence = ltl_overcharge_dispute_evidence(
        operation_type,
        request,
        &evidence_input,
        &provider_evidence,
        &document_ids,
        &dispute_state,
        &carrier_response_state,
    );

    sqlx::query(
        r#"
        insert into ltl_overcharge_dispute_controls (
            id, company_name, order_id, carrier_invoice_audit_id, invoice_id,
            carrier, dispute_state, dispute_amount_cents, deadline, submitted_at,
            carrier_response_state, carrier_response_cents, escalation_state,
            accounting_hold_state, document_ids, provider_evidence, blockers,
            evidence, redacted_fields, actor_email, reason, duplicate_key
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11,
            $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22)
        on conflict (id) do update set
            carrier_invoice_audit_id = coalesce(excluded.carrier_invoice_audit_id, ltl_overcharge_dispute_controls.carrier_invoice_audit_id),
            invoice_id = coalesce(excluded.invoice_id, ltl_overcharge_dispute_controls.invoice_id),
            carrier = coalesce(excluded.carrier, ltl_overcharge_dispute_controls.carrier),
            dispute_state = excluded.dispute_state,
            dispute_amount_cents = excluded.dispute_amount_cents,
            deadline = coalesce(excluded.deadline, ltl_overcharge_dispute_controls.deadline),
            submitted_at = coalesce(excluded.submitted_at, ltl_overcharge_dispute_controls.submitted_at),
            carrier_response_state = excluded.carrier_response_state,
            carrier_response_cents = coalesce(excluded.carrier_response_cents, ltl_overcharge_dispute_controls.carrier_response_cents),
            escalation_state = excluded.escalation_state,
            accounting_hold_state = excluded.accounting_hold_state,
            document_ids = excluded.document_ids,
            provider_evidence = ltl_overcharge_dispute_controls.provider_evidence || excluded.provider_evidence,
            blockers = excluded.blockers,
            evidence = ltl_overcharge_dispute_controls.evidence || excluded.evidence,
            redacted_fields = excluded.redacted_fields,
            actor_email = excluded.actor_email,
            reason = excluded.reason,
            duplicate_key = coalesce(excluded.duplicate_key, ltl_overcharge_dispute_controls.duplicate_key),
            updated_at = now()
        where ltl_overcharge_dispute_controls.company_name = excluded.company_name
          and ltl_overcharge_dispute_controls.order_id = excluded.order_id
        "#,
    )
    .bind(control_id)
    .bind(company_name)
    .bind(order_id)
    .bind(carrier_invoice_audit_id)
    .bind(invoice_id)
    .bind(&carrier)
    .bind(&dispute_state)
    .bind(dispute_amount_cents)
    .bind(&deadline)
    .bind(submitted_at)
    .bind(&carrier_response_state)
    .bind(carrier_response_cents)
    .bind(&escalation_state)
    .bind(&accounting_hold_state)
    .bind(&document_ids)
    .bind(&provider_evidence)
    .bind(json!(blockers))
    .bind(&evidence)
    .bind(json!(ltl_overcharge_dispute_redacted_fields()))
    .bind(&actor_email)
    .bind(&reason)
    .bind(&duplicate_key)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_overcharge_dispute_failed"))?;

    apply_ltl_overcharge_dispute_side_effect(
        &mut transaction,
        &user,
        company_name,
        order_id,
        carrier_invoice_audit_id,
        invoice_id,
        &dispute_state,
        &accounting_hold_state,
        &document_ids,
        &blockers,
    )
    .await?;

    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        route,
        operation_type,
        json!({"status": snapshot.status, "billing_state": snapshot.billing_state}),
        json!({
            "dispute_id": control_id,
            "invoice_id": invoice_id,
            "carrier_invoice_audit_id": carrier_invoice_audit_id,
            "dispute_state": dispute_state,
            "dispute_amount_cents": dispute_amount_cents,
            "carrier_response_state": carrier_response_state,
            "accounting_hold_state": accounting_hold_state,
            "document_count": document_ids.len(),
            "blockers": blockers,
        }),
        json!([
            "overcharge_dispute",
            "carrier_invoice",
            "accounting_hold",
            "documents"
        ]),
        json!(ltl_overcharge_dispute_redacted_fields()),
        json!({
            "actor": actor_email,
            "duplicate_key": duplicate_key,
            "evidence_hash": ltl_provider_payload_hash(&evidence),
            "carrier_communication": "stored_redacted",
        }),
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_overcharge_dispute_audit_failed",
        )
    })?;

    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_overcharge_dispute_failed",
        )
    })?;

    Ok(LtlOverchargeDisputeMutationResponse {
        route,
        order_id,
        dispute_id: control_id,
        invoice_id,
        dispute_state,
        dispute_amount_cents,
        accounting_hold_state,
        blockers,
        audit_state: "recorded",
        redacted_fields: ltl_overcharge_dispute_redacted_fields(),
    })
}

async fn record_ltl_customer_rebill_transaction(
    db: PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    rebill_id: Option<Uuid>,
    operation_type: &'static str,
    route: &'static str,
    request: &LtlCustomerRebillRequest,
) -> Result<LtlCustomerRebillMutationResponse, Response> {
    let evidence_input = request.evidence.clone().unwrap_or_else(|| json!({}));
    if ltl_provider_payload_contains_secret(&evidence_input) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_customer_rebill_payload_forbidden",
        ));
    }

    let control_id = request.rebill_id.or(rebill_id).unwrap_or_else(Uuid::new_v4);
    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_customer_rebill_failed",
        )
    })?;
    let snapshot =
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    let existing =
        select_ltl_customer_rebill_for_update(&mut transaction, company_name, order_id, control_id)
            .await
            .map_err(|_| {
                api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ltl_customer_rebill_lookup_failed",
                )
            })?;

    let invoice_id = request
        .invoice_id
        .or_else(|| existing.as_ref().and_then(|row| row.invoice_id));
    let source_type = ltl_customer_rebill_source_type(request, existing.as_ref())?;
    let control_type = ltl_customer_rebill_control_type(operation_type);
    let carrier_cost_delta_cents = non_negative_cents(
        request
            .carrier_cost_delta_cents
            .or_else(|| existing.as_ref().map(|row| row.carrier_cost_delta_cents))
            .unwrap_or(0),
        "ltl_customer_rebill_amount_required",
    )?;
    let customer_rebill_cents = non_negative_cents(
        request
            .customer_rebill_cents
            .or_else(|| existing.as_ref().map(|row| row.customer_rebill_cents))
            .unwrap_or(0),
        "ltl_customer_rebill_amount_required",
    )?;
    let credit_cents = non_negative_cents(
        request
            .credit_cents
            .or_else(|| existing.as_ref().map(|row| row.credit_cents))
            .unwrap_or(0),
        "ltl_customer_credit_amount_required",
    )?;
    let adjustment_cents = non_negative_cents(
        request
            .adjustment_cents
            .or_else(|| existing.as_ref().map(|row| row.adjustment_cents))
            .unwrap_or(0),
        "ltl_customer_rebill_adjustment_amount_required",
    )?;
    let approval_state = ltl_customer_rebill_approval_state(request, existing.as_ref())?;
    let customer_dispute_state =
        ltl_customer_rebill_dispute_state(operation_type, request, existing.as_ref())?;
    let customer_visibility_state =
        ltl_customer_rebill_visibility_state(request, existing.as_ref())?;
    let notification_state = ltl_customer_rebill_notification_state(request, existing.as_ref())?;
    let document_ids = ltl_customer_rebill_document_ids(request, existing.as_ref());
    let linked_overcharge_dispute_id = request.linked_overcharge_dispute_id.or_else(|| {
        existing
            .as_ref()
            .and_then(|row| row.linked_overcharge_dispute_id)
    });
    let linked_claim_id = clean_optional(&request.linked_claim_id).or_else(|| {
        existing
            .as_ref()
            .and_then(|row| row.linked_claim_id.clone())
    });
    let duplicate_key = clean_optional(&request.duplicate_key);
    let actor_email = clean_optional(&request.actor).unwrap_or_else(|| user.email.clone());
    let reason = clean_optional(&request.reason).or_else(|| clean_optional(&request.approval_note));

    if let Some(duplicate_key) = duplicate_key.as_ref() {
        if !request.allow_duplicate.unwrap_or(false)
            && ltl_customer_rebill_duplicate_exists(
                &mut transaction,
                company_name,
                order_id,
                control_id,
                duplicate_key,
            )
            .await?
        {
            return Err(api_error(
                StatusCode::CONFLICT,
                "ltl_customer_rebill_duplicate",
            ));
        }
    }

    let blockers = ltl_customer_rebill_blockers(
        operation_type,
        request,
        invoice_id,
        &source_type,
        carrier_cost_delta_cents,
        customer_rebill_cents,
        credit_cents,
        adjustment_cents,
        &approval_state,
        &customer_dispute_state,
        &customer_visibility_state,
        &notification_state,
        &document_ids,
    )?;
    let release_state = ltl_customer_rebill_release_state(
        control_type,
        &approval_state,
        &customer_dispute_state,
        credit_cents,
        &blockers,
    );
    let evidence = ltl_customer_rebill_evidence(
        operation_type,
        request,
        &evidence_input,
        &source_type,
        &approval_state,
        &customer_dispute_state,
        &document_ids,
    );

    sqlx::query(
        r#"
        insert into ltl_customer_rebill_controls (
            id, company_name, order_id, invoice_id, source_type, control_type,
            carrier_cost_delta_cents, customer_rebill_cents, credit_cents,
            adjustment_cents, approval_state, customer_dispute_state,
            customer_visibility_state, notification_state, release_state,
            document_ids, linked_overcharge_dispute_id, linked_claim_id,
            blockers, evidence, redacted_fields, actor_email, reason, duplicate_key
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10,
            $11, $12, $13, $14, $15, $16, $17, $18, $19,
            $20, $21, $22, $23, $24)
        on conflict (id) do update set
            invoice_id = coalesce(excluded.invoice_id, ltl_customer_rebill_controls.invoice_id),
            source_type = excluded.source_type,
            control_type = excluded.control_type,
            carrier_cost_delta_cents = excluded.carrier_cost_delta_cents,
            customer_rebill_cents = excluded.customer_rebill_cents,
            credit_cents = excluded.credit_cents,
            adjustment_cents = excluded.adjustment_cents,
            approval_state = excluded.approval_state,
            customer_dispute_state = excluded.customer_dispute_state,
            customer_visibility_state = excluded.customer_visibility_state,
            notification_state = excluded.notification_state,
            release_state = excluded.release_state,
            document_ids = excluded.document_ids,
            linked_overcharge_dispute_id = coalesce(excluded.linked_overcharge_dispute_id, ltl_customer_rebill_controls.linked_overcharge_dispute_id),
            linked_claim_id = coalesce(excluded.linked_claim_id, ltl_customer_rebill_controls.linked_claim_id),
            blockers = excluded.blockers,
            evidence = ltl_customer_rebill_controls.evidence || excluded.evidence,
            redacted_fields = excluded.redacted_fields,
            actor_email = excluded.actor_email,
            reason = excluded.reason,
            duplicate_key = coalesce(excluded.duplicate_key, ltl_customer_rebill_controls.duplicate_key),
            updated_at = now()
        where ltl_customer_rebill_controls.company_name = excluded.company_name
          and ltl_customer_rebill_controls.order_id = excluded.order_id
        "#,
    )
    .bind(control_id)
    .bind(company_name)
    .bind(order_id)
    .bind(invoice_id)
    .bind(&source_type)
    .bind(control_type)
    .bind(carrier_cost_delta_cents)
    .bind(customer_rebill_cents)
    .bind(credit_cents)
    .bind(adjustment_cents)
    .bind(&approval_state)
    .bind(&customer_dispute_state)
    .bind(&customer_visibility_state)
    .bind(&notification_state)
    .bind(&release_state)
    .bind(&document_ids)
    .bind(linked_overcharge_dispute_id)
    .bind(&linked_claim_id)
    .bind(json!(blockers))
    .bind(&evidence)
    .bind(json!(ltl_customer_rebill_redacted_fields()))
    .bind(&actor_email)
    .bind(&reason)
    .bind(&duplicate_key)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_customer_rebill_failed"))?;

    apply_ltl_customer_rebill_side_effect(
        &mut transaction,
        &user,
        company_name,
        order_id,
        invoice_id,
        &release_state,
        &customer_dispute_state,
        &document_ids,
        &blockers,
    )
    .await?;

    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        route,
        operation_type,
        json!({"status": snapshot.status, "billing_state": snapshot.billing_state}),
        json!({
            "rebill_id": control_id,
            "invoice_id": invoice_id,
            "source_type": source_type,
            "approval_state": approval_state,
            "customer_dispute_state": customer_dispute_state,
            "customer_rebill_cents": customer_rebill_cents,
            "credit_cents": credit_cents,
            "adjustment_cents": adjustment_cents,
            "release_state": release_state,
            "document_count": document_ids.len(),
            "blockers": blockers,
        }),
        json!([
            "customer_rebill",
            "customer_credit",
            "invoice_adjustment",
            "billing_readiness"
        ]),
        json!(ltl_customer_rebill_redacted_fields()),
        json!({
            "actor": actor_email,
            "duplicate_key": duplicate_key,
            "evidence_hash": ltl_provider_payload_hash(&evidence),
            "customer_contract_rules": "redacted",
        }),
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_customer_rebill_audit_failed",
        )
    })?;

    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_customer_rebill_failed",
        )
    })?;

    Ok(LtlCustomerRebillMutationResponse {
        route,
        order_id,
        rebill_id: control_id,
        invoice_id,
        source_type,
        approval_state,
        customer_rebill_cents,
        credit_cents,
        adjustment_cents,
        release_state,
        blockers,
        audit_state: "recorded",
        redacted_fields: ltl_customer_rebill_redacted_fields(),
    })
}

async fn ltl_pod_osd_control_list(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    control_group: &'static str,
    route: &'static str,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_billing).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let rows =
        match fetch_ltl_pod_osd_controls(db, &company_name, order_id, Some(control_group)).await {
            Ok(rows) => rows,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ltl_pod_osd_query_failed",
                )
            }
        };
    let summary = ltl_pod_osd_control_summary_from_rows(&rows);
    Json(LtlPodOsdControlListResponse {
        route,
        order_id,
        rows,
        summary,
        redacted_fields: ltl_pod_osd_redacted_fields(),
    })
    .into_response()
}

async fn fetch_ltl_pod_osd_controls(
    db: &PgPool,
    company_name: &str,
    order_id: Uuid,
    control_group: Option<&str>,
) -> Result<Vec<LtlPodOsdControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlPodOsdControlRow>(
        r#"
        select id, order_id, control_type, receipt_state, review_state, osd_type,
            claim_id, document_ids, photo_ids, provider_key, customer_visible,
            blockers, evidence, redacted_fields, actor_email, reason, duplicate_key,
            created_at, updated_at
        from ltl_pod_osd_controls
        where company_name = $1
          and order_id = $2
          and (
            $3::text is null
            or ($3 = 'delivery_receipt' and control_type in (
                'delivery_receipt',
                'pod_upload',
                'pod_provider_ingestion',
                'delivery_receipt_review'
            ))
            or ($3 = 'osd' and control_type in (
                'osd_detail',
                'osd_claim_link',
                'osd_shortage',
                'osd_overage',
                'osd_damage',
                'osd_refusal',
                'osd_concealed_damage'
            ))
            or control_type = $3
          )
        order by updated_at desc, created_at desc, id
        limit 250
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(control_group)
    .fetch_all(db)
    .await
}

async fn fetch_ltl_pod_osd_controls_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<Vec<LtlPodOsdControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlPodOsdControlRow>(
        r#"
        select id, order_id, control_type, receipt_state, review_state, osd_type,
            claim_id, document_ids, photo_ids, provider_key, customer_visible,
            blockers, evidence, redacted_fields, actor_email, reason, duplicate_key,
            created_at, updated_at
        from ltl_pod_osd_controls
        where company_name = $1 and order_id = $2
        order by updated_at desc, created_at desc, id
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_all(&mut **transaction)
    .await
}

async fn select_ltl_pod_osd_control_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    control_id: Uuid,
) -> Result<Option<LtlPodOsdControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlPodOsdControlRow>(
        r#"
        select id, order_id, control_type, receipt_state, review_state, osd_type,
            claim_id, document_ids, photo_ids, provider_key, customer_visible,
            blockers, evidence, redacted_fields, actor_email, reason, duplicate_key,
            created_at, updated_at
        from ltl_pod_osd_controls
        where company_name = $1 and order_id = $2 and id = $3
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(control_id)
    .fetch_optional(&mut **transaction)
    .await
}

async fn record_ltl_pod_osd_control_transaction(
    db: PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    control_id: Option<Uuid>,
    operation_type: &'static str,
    route: &'static str,
    request: &LtlPodOsdControlRequest,
) -> Result<LtlPodOsdControlMutationResponse, Response> {
    let evidence_input = request.evidence.clone().unwrap_or_else(|| json!({}));
    let provider_evidence = request
        .provider_evidence
        .clone()
        .unwrap_or_else(|| json!({}));
    if ltl_provider_payload_contains_secret(&evidence_input)
        || ltl_provider_payload_contains_secret(&provider_evidence)
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_pod_osd_provider_payload_forbidden",
        ));
    }

    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_pod_osd_control_failed",
        )
    })?;
    let snapshot =
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;

    let control_id = request
        .receipt_id
        .or(request.osd_id)
        .or(control_id)
        .unwrap_or_else(Uuid::new_v4);
    let existing =
        select_ltl_pod_osd_control_for_update(&mut transaction, company_name, order_id, control_id)
            .await
            .map_err(|_| {
                api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ltl_pod_osd_lookup_failed",
                )
            })?;
    let duplicate_key = clean_optional(&request.duplicate_key);
    if let Some(duplicate_key) = duplicate_key.as_ref() {
        if !request.allow_duplicate.unwrap_or(false)
            && ltl_pod_osd_duplicate_exists(
                &mut transaction,
                company_name,
                order_id,
                control_id,
                duplicate_key,
            )
            .await?
        {
            return Err(api_error(StatusCode::CONFLICT, "ltl_pod_osd_duplicate"));
        }
    }

    let control_type = ltl_pod_osd_control_type(operation_type);
    let receipt_state = ltl_pod_receipt_state(operation_type, request, existing.as_ref())?;
    let review_state = ltl_pod_review_state(
        operation_type,
        request,
        receipt_state.as_deref(),
        existing.as_ref(),
    )?;
    let osd_type = ltl_pod_osd_type(operation_type, request, existing.as_ref())?;
    let document_ids = ltl_pod_osd_document_ids(request, existing.as_ref());
    let photo_ids = ltl_pod_osd_photo_ids(request, existing.as_ref());
    let claim_id = clean_optional(&request.claim_id).or_else(|| {
        existing
            .as_ref()
            .and_then(|row| row.claim_id.as_ref().and_then(|value| clean_opt(value)))
    });
    let provider_key = clean_optional(&request.provider_key).or_else(|| {
        existing
            .as_ref()
            .and_then(|row| row.provider_key.as_ref().and_then(|value| clean_opt(value)))
    });
    let customer_visible = request
        .customer_visible
        .or_else(|| existing.as_ref().map(|row| row.customer_visible))
        .unwrap_or(false);
    let actor_email = clean_optional(&request.actor).unwrap_or_else(|| user.email.clone());
    let reason = clean_optional(&request.reason).or_else(|| clean_optional(&request.review_reason));
    let blockers = ltl_pod_osd_control_blockers(
        operation_type,
        request,
        receipt_state.as_deref(),
        review_state.as_deref(),
        osd_type.as_deref(),
        &document_ids,
        &photo_ids,
        claim_id.as_deref(),
        customer_visible,
    )?;
    let evidence = ltl_pod_osd_control_evidence(
        operation_type,
        request,
        &evidence_input,
        &provider_evidence,
        receipt_state.as_deref(),
        review_state.as_deref(),
        osd_type.as_deref(),
        &document_ids,
        &photo_ids,
    );

    sqlx::query(
        r#"
        insert into ltl_pod_osd_controls (
            id, company_name, order_id, control_type, receipt_state, review_state,
            osd_type, claim_id, document_ids, photo_ids, provider_key,
            customer_visible, blockers, evidence, redacted_fields, actor_email,
            reason, duplicate_key
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12,
            $13, $14, $15, $16, $17, $18)
        on conflict (id) do update set
            control_type = excluded.control_type,
            receipt_state = coalesce(excluded.receipt_state, ltl_pod_osd_controls.receipt_state),
            review_state = coalesce(excluded.review_state, ltl_pod_osd_controls.review_state),
            osd_type = coalesce(excluded.osd_type, ltl_pod_osd_controls.osd_type),
            claim_id = coalesce(excluded.claim_id, ltl_pod_osd_controls.claim_id),
            document_ids = excluded.document_ids,
            photo_ids = excluded.photo_ids,
            provider_key = coalesce(excluded.provider_key, ltl_pod_osd_controls.provider_key),
            customer_visible = excluded.customer_visible,
            blockers = excluded.blockers,
            evidence = ltl_pod_osd_controls.evidence || excluded.evidence,
            redacted_fields = excluded.redacted_fields,
            actor_email = excluded.actor_email,
            reason = excluded.reason,
            duplicate_key = coalesce(excluded.duplicate_key, ltl_pod_osd_controls.duplicate_key),
            updated_at = now()
        where ltl_pod_osd_controls.company_name = excluded.company_name
          and ltl_pod_osd_controls.order_id = excluded.order_id
        "#,
    )
    .bind(control_id)
    .bind(company_name)
    .bind(order_id)
    .bind(control_type)
    .bind(&receipt_state)
    .bind(&review_state)
    .bind(&osd_type)
    .bind(&claim_id)
    .bind(&document_ids)
    .bind(&photo_ids)
    .bind(&provider_key)
    .bind(customer_visible)
    .bind(json!(blockers))
    .bind(&evidence)
    .bind(json!(ltl_pod_osd_redacted_fields()))
    .bind(&actor_email)
    .bind(&reason)
    .bind(&duplicate_key)
    .execute(&mut *transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_pod_osd_control_failed",
        )
    })?;

    apply_ltl_pod_osd_side_effect(
        &mut transaction,
        &user,
        company_name,
        order_id,
        control_type,
        receipt_state.as_deref(),
        review_state.as_deref(),
        osd_type.as_deref(),
        claim_id.as_deref(),
        &document_ids,
        &blockers,
    )
    .await?;

    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        route,
        operation_type,
        json!({"status": snapshot.status, "billing_state": snapshot.billing_state}),
        json!({
            "control_id": control_id,
            "control_type": control_type,
            "receipt_state": receipt_state,
            "review_state": review_state,
            "osd_type": osd_type,
            "claim_id": claim_id,
            "document_count": document_ids.len(),
            "photo_count": photo_ids.len(),
            "customer_visible": customer_visible,
            "blockers": blockers,
        }),
        json!([
            "pod",
            "delivery_receipt",
            "osd",
            "billing_readiness",
            "claims"
        ]),
        json!(ltl_pod_osd_redacted_fields()),
        json!({
            "actor": actor_email,
            "duplicate_key": duplicate_key,
            "evidence_hash": ltl_provider_payload_hash(&evidence),
            "provider_evidence": "stored_redacted",
        }),
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_pod_osd_audit_failed",
        )
    })?;

    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_pod_osd_control_failed",
        )
    })?;

    Ok(LtlPodOsdControlMutationResponse {
        route,
        order_id,
        control_id,
        control_type: control_type.to_string(),
        receipt_state,
        osd_type,
        claim_id,
        billing_state: if blockers.is_empty() {
            "unchanged"
        } else {
            "blocked"
        },
        blockers,
        audit_state: "recorded",
        redacted_fields: ltl_pod_osd_redacted_fields(),
    })
}

async fn ltl_pod_osd_duplicate_exists(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    control_id: Uuid,
    duplicate_key: &str,
) -> Result<bool, Response> {
    let existing: Option<(Uuid,)> = sqlx::query_as(
        r#"
        select id from ltl_pod_osd_controls
        where company_name = $1 and order_id = $2 and duplicate_key = $3 and id <> $4
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(duplicate_key)
    .bind(control_id)
    .fetch_optional(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_pod_osd_duplicate_check_failed",
        )
    })?;
    Ok(existing.is_some())
}

async fn apply_ltl_pod_osd_side_effect(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    company_name: &str,
    order_id: Uuid,
    control_type: &str,
    receipt_state: Option<&str>,
    review_state: Option<&str>,
    osd_type: Option<&str>,
    claim_id: Option<&str>,
    document_ids: &[Uuid],
    blockers: &[String],
) -> Result<(), Response> {
    let document_state = if blockers.is_empty() {
        "approved"
    } else {
        "review_required"
    };
    let document_type = if control_type.starts_with("osd") {
        "claim_packet"
    } else {
        "pod"
    };
    for document_id in document_ids {
        sqlx::query(
            r#"
            insert into ltl_order_document_links (
                id, company_name, order_id, document_id, document_type, document_state,
                generated, export_state, updated_at
            )
            values ($1, $2, $3, $4, $5, $6, false, 'not_exported', now())
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(document_id)
        .bind(document_type)
        .bind(document_state)
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_pod_osd_document_link_failed",
            )
        })?;
    }

    if osd_type.is_some() || claim_id.is_some() || receipt_state.is_some() {
        sqlx::query(
            r#"
            insert into ltl_order_claims_state (
                id, company_name, order_id, claim_id, claim_state, osd_state,
                reweigh_reclass_state, delivery_receipt_state, evidence_document_ids,
                updated_at
            )
            values ($1, $2, $3, $4, $5, $6, 'none', $7, $8, now())
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(claim_id)
        .bind(if claim_id.is_some() {
            "in_review"
        } else if osd_type.is_some() {
            "draft"
        } else {
            "none"
        })
        .bind(osd_type.unwrap_or("none"))
        .bind(review_state.or(receipt_state).unwrap_or("not_received"))
        .bind(document_ids)
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_pod_osd_claim_state_failed",
            )
        })?;
    }

    if !blockers.is_empty() {
        sqlx::query(
            r#"
            insert into ltl_order_billing_state (
                id, company_name, order_id, billing_state, readiness_blockers,
                carrier_invoice_state, updated_at
            )
            values ($1, $2, $3, 'blocked', $4::jsonb, 'not_received', now())
            on conflict (company_name, order_id) do update set
                billing_state = 'blocked',
                readiness_blockers = excluded.readiness_blockers,
                updated_at = now()
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(json!(blockers))
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_pod_osd_billing_state_failed",
            )
        })?;
        sqlx::query(
            r#"
            update ltl_orders
            set billing_state = 'blocked',
                exception_state = 'blocked',
                updated_at = now(),
                updated_by_user_id = $3,
                updated_by = $4
            where company_name = $1 and id = $2
            "#,
        )
        .bind(company_name)
        .bind(order_id)
        .bind(user.id)
        .bind(&user.email)
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_pod_osd_order_state_failed",
            )
        })?;
    }
    Ok(())
}

fn ltl_pod_osd_control_type(operation_type: &str) -> &'static str {
    match operation_type {
        "delivery_receipt_created" => "delivery_receipt",
        "pod_uploaded" => "pod_upload",
        "pod_provider_ingested" => "pod_provider_ingestion",
        "delivery_receipt_reviewed" => "delivery_receipt_review",
        "osd_claim_linked" => "osd_claim_link",
        "osd_shortage_recorded" => "osd_shortage",
        "osd_overage_recorded" => "osd_overage",
        "osd_damage_recorded" => "osd_damage",
        "osd_refusal_recorded" => "osd_refusal",
        "osd_concealed_damage_recorded" => "osd_concealed_damage",
        _ => "osd_detail",
    }
}

fn ltl_pod_receipt_state(
    operation_type: &str,
    request: &LtlPodOsdControlRequest,
    existing: Option<&LtlPodOsdControlRow>,
) -> Result<Option<String>, Response> {
    if !operation_type.contains("pod") && !operation_type.contains("delivery_receipt") {
        return Ok(existing.and_then(|row| row.receipt_state.clone()));
    }
    let state = clean_optional(&request.receipt_state)
        .or_else(|| existing.and_then(|row| row.receipt_state.clone()))
        .unwrap_or_else(|| "clear".to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(
        state.as_str(),
        "signed" | "short" | "damaged" | "clear" | "refused" | "exception"
    ) {
        Ok(Some(state))
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_delivery_receipt_state_invalid",
        ))
    }
}

fn ltl_pod_review_state(
    operation_type: &str,
    request: &LtlPodOsdControlRequest,
    receipt_state: Option<&str>,
    existing: Option<&LtlPodOsdControlRow>,
) -> Result<Option<String>, Response> {
    if !operation_type.contains("pod") && !operation_type.contains("delivery_receipt") {
        return Ok(existing.and_then(|row| row.review_state.clone()));
    }
    let requested = clean_optional(&request.review_state)
        .or_else(|| existing.and_then(|row| row.review_state.clone()));
    let state = if request.quarantined.unwrap_or(false) {
        "quarantined".to_string()
    } else if request.contradictory.unwrap_or(false) {
        "contradictory".to_string()
    } else if let Some(requested) = requested {
        requested.to_ascii_lowercase().replace([' ', '-'], "_")
    } else if matches!(receipt_state, Some("clear" | "signed")) {
        "not_required".to_string()
    } else {
        "pending_review".to_string()
    };
    if matches!(
        state.as_str(),
        "not_required"
            | "pending_review"
            | "approved"
            | "rejected"
            | "quarantined"
            | "contradictory"
    ) {
        Ok(Some(state))
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_delivery_receipt_review_required",
        ))
    }
}

fn ltl_pod_osd_type(
    operation_type: &str,
    request: &LtlPodOsdControlRequest,
    existing: Option<&LtlPodOsdControlRow>,
) -> Result<Option<String>, Response> {
    if !operation_type.contains("osd") {
        return Ok(existing.and_then(|row| row.osd_type.clone()));
    }
    let osd_type = clean_optional(&request.osd_type)
        .or_else(|| existing.and_then(|row| row.osd_type.clone()))
        .unwrap_or_else(|| match operation_type {
            "osd_shortage_recorded" => "shortage".to_string(),
            "osd_overage_recorded" => "overage".to_string(),
            "osd_damage_recorded" => "damage".to_string(),
            "osd_refusal_recorded" => "refused".to_string(),
            "osd_concealed_damage_recorded" => "concealed_damage".to_string(),
            _ => String::new(),
        })
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if operation_type == "osd_claim_linked" && osd_type.is_empty() {
        return Ok(None);
    }
    if matches!(
        osd_type.as_str(),
        "overage" | "shortage" | "damage" | "concealed_damage" | "refused" | "lost"
    ) {
        Ok(Some(osd_type))
    } else {
        Err(api_error(StatusCode::BAD_REQUEST, "ltl_osd_type_invalid"))
    }
}

fn ltl_pod_osd_document_ids(
    request: &LtlPodOsdControlRequest,
    existing: Option<&LtlPodOsdControlRow>,
) -> Vec<Uuid> {
    let mut ids = existing
        .map(|row| row.document_ids.clone())
        .unwrap_or_default();
    for id in request
        .document_ids
        .clone()
        .unwrap_or_default()
        .into_iter()
        .chain(request.document_id)
        .chain(request.pod_document_id)
    {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

fn ltl_pod_osd_photo_ids(
    request: &LtlPodOsdControlRequest,
    existing: Option<&LtlPodOsdControlRow>,
) -> Vec<Uuid> {
    let mut ids = existing
        .map(|row| row.photo_ids.clone())
        .unwrap_or_default();
    for id in request.photo_ids.clone().unwrap_or_default() {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

fn ltl_pod_osd_control_blockers(
    operation_type: &str,
    request: &LtlPodOsdControlRequest,
    receipt_state: Option<&str>,
    review_state: Option<&str>,
    osd_type: Option<&str>,
    document_ids: &[Uuid],
    photo_ids: &[Uuid],
    claim_id: Option<&str>,
    customer_visible: bool,
) -> Result<Vec<String>, Response> {
    if customer_visible && request.redaction_applied != Some(true) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_pod_osd_redaction_required",
        ));
    }
    let mut blockers = Vec::new();
    if operation_type.contains("pod") || operation_type.contains("delivery_receipt") {
        if document_ids.is_empty() {
            blockers.push("ltl_pod_document_required".to_string());
        }
        if operation_type == "delivery_receipt_created" {
            clean_required(
                request.signer.as_deref().unwrap_or(""),
                "ltl_delivery_receipt_signer_required",
            )?;
            if request.signature_time.is_none() {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "ltl_delivery_receipt_signature_time_required",
                ));
            }
            clean_required(
                request.delivery_condition.as_deref().unwrap_or(""),
                "ltl_delivery_receipt_condition_required",
            )?;
        }
        if matches!(
            review_state,
            Some("pending_review" | "rejected" | "quarantined" | "contradictory")
        ) {
            blockers.push("ltl_pod_review_required".to_string());
        }
        if request.quarantined.unwrap_or(false) {
            blockers.push("ltl_pod_document_quarantined".to_string());
        }
        if request.contradictory.unwrap_or(false) {
            blockers.push("ltl_pod_contradictory".to_string());
        }
        if matches!(
            receipt_state,
            Some("short" | "damaged" | "refused" | "exception")
        ) && clean_optional(&request.notation).is_none()
            && !matches!(review_state, Some("approved"))
        {
            blockers.push("ltl_delivery_receipt_review_required".to_string());
        }
    }
    if operation_type.contains("osd") && operation_type != "osd_claim_linked" {
        osd_type.ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_osd_type_invalid"))?;
        clean_required(
            request.carrier.as_deref().unwrap_or(""),
            "ltl_osd_carrier_required",
        )?;
        if request.pieces_affected.unwrap_or(0) <= 0 {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "ltl_osd_pieces_required",
            ));
        }
        clean_required(
            request.description.as_deref().unwrap_or(""),
            "ltl_osd_description_required",
        )?;
        if document_ids.is_empty() && photo_ids.is_empty() {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "ltl_osd_evidence_required",
            ));
        }
        clean_required(
            request.liability_notes.as_deref().unwrap_or(""),
            "ltl_osd_liability_notes_required",
        )?;
        if claim_id.is_none() {
            blockers.push("ltl_osd_claim_link_required".to_string());
        }
    }
    if operation_type == "osd_claim_linked" && claim_id.is_none() {
        return Err(api_error(StatusCode::BAD_REQUEST, "ltl_osd_claim_required"));
    }
    blockers.sort();
    blockers.dedup();
    Ok(blockers)
}

fn ltl_pod_osd_control_evidence(
    operation_type: &str,
    request: &LtlPodOsdControlRequest,
    evidence_input: &Value,
    provider_evidence: &Value,
    receipt_state: Option<&str>,
    review_state: Option<&str>,
    osd_type: Option<&str>,
    document_ids: &[Uuid],
    photo_ids: &[Uuid],
) -> Value {
    redact_ltl_value(json!({
        "operation_type": operation_type,
        "receipt_state": receipt_state,
        "review_state": review_state,
        "signer_present": request.signer.as_ref().is_some_and(|value| !value.trim().is_empty()),
        "signature_time": request.signature_time,
        "delivery_condition": request.delivery_condition,
        "notation_present": request.notation.as_ref().is_some_and(|value| !value.trim().is_empty()),
        "quarantined": request.quarantined.unwrap_or(false),
        "contradictory": request.contradictory.unwrap_or(false),
        "osd_type": osd_type,
        "carrier": request.carrier,
        "pieces_affected": request.pieces_affected,
        "description_present": request.description.as_ref().is_some_and(|value| !value.trim().is_empty()),
        "liability_notes_present": request.liability_notes.as_ref().is_some_and(|value| !value.trim().is_empty()),
        "claim_id": request.claim_id,
        "document_ids": document_ids,
        "photo_ids": photo_ids,
        "operator_evidence": evidence_input,
        "provider_evidence": provider_evidence,
        "raw_provider_payload": "redacted",
        "document_contents": "redacted",
        "private_notes": "redacted",
    }))
}

fn ltl_pod_osd_redacted_fields() -> Vec<&'static str> {
    vec![
        "document_contents",
        "photo_contents",
        "signature_image",
        "raw_provider_payload",
        "private_notes",
        "claim_strategy",
        "restricted_customer_details",
        "carrier_liability_notes",
    ]
}

fn ltl_pod_osd_control_summary_from_rows(rows: &[LtlPodOsdControlRow]) -> Value {
    let blockers = ltl_pod_osd_handoff_blockers_from_rows(rows);
    json!({
        "summary_state": if blockers.is_empty() { "ready" } else { "blocked" },
        "delivery_receipts": rows.iter().filter(|row| row.control_type.contains("delivery_receipt") || row.control_type.contains("pod")).count(),
        "osd_records": rows.iter().filter(|row| row.control_type.starts_with("osd")).count(),
        "customer_visible": rows.iter().filter(|row| row.customer_visible).count(),
        "blockers": blockers,
    })
}

fn ltl_pod_osd_handoff_blockers_from_rows(rows: &[LtlPodOsdControlRow]) -> Vec<String> {
    let mut blockers = Vec::new();
    for row in rows {
        blockers.extend(ltl_blockers_from_json(&row.blockers));
        if row.control_type.starts_with("osd")
            && row
                .claim_id
                .as_ref()
                .map_or(true, |value| value.trim().is_empty())
        {
            blockers.push("ltl_osd_claim_link_required".to_string());
        }
        if matches!(
            row.review_state.as_deref(),
            Some("pending_review" | "rejected" | "quarantined" | "contradictory")
        ) {
            blockers.push("ltl_pod_review_required".to_string());
        }
    }
    blockers.sort();
    blockers.dedup();
    blockers
}

fn ltl_blockers_from_json(value: &Value) -> Vec<String> {
    match value {
        Value::Array(values) => values
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect(),
        _ => Vec::new(),
    }
}

async fn ltl_reweigh_reclass_control_list(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    control_id: Option<Uuid>,
    route: &'static str,
) -> Response {
    let user = match require_ltl_user(&state, &headers, can_view_ltl_billing).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = normalized_company_name(&user) else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = ensure_ltl_order_exists(db, &company_name, order_id).await {
        return response;
    }
    let mut rows = match fetch_ltl_reweigh_reclass_controls(db, &company_name, order_id).await {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_reweigh_reclass_query_failed",
            )
        }
    };
    if let Some(control_id) = control_id {
        rows.retain(|row| row.id == control_id);
    }
    let summary = ltl_reweigh_reclass_control_summary_from_rows(&rows);
    Json(LtlReweighReclassControlListResponse {
        route,
        order_id,
        rows,
        summary,
        redacted_fields: ltl_reweigh_reclass_redacted_fields(),
    })
    .into_response()
}

async fn ltl_reweigh_reclass_control_export(
    state: AppState,
    headers: HeaderMap,
    order_id: Uuid,
    control_id: Uuid,
    route: &'static str,
) -> Response {
    ltl_reweigh_reclass_control_list(state, headers, order_id, Some(control_id), route).await
}

async fn fetch_ltl_reweigh_reclass_controls(
    db: &PgPool,
    company_name: &str,
    order_id: Uuid,
) -> Result<Vec<LtlReweighReclassControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlReweighReclassControlRow>(
        r#"
        select id, order_id, control_type, change_type, carrier,
            original_weight_lbs, revised_weight_lbs, original_class, revised_class,
            carrier_invoice_delta_cents, quote_delta_cents, customer_rebill_cents,
            claim_impact_cents, margin_impact_cents, approval_state, dispute_state,
            customer_approval_state, accounting_sync_state, document_ids,
            customer_visible, blockers, evidence, redacted_fields, actor_email,
            reason, duplicate_key, created_at, updated_at
        from ltl_reweigh_reclass_controls
        where company_name = $1 and order_id = $2
        order by updated_at desc, created_at desc, id
        limit 250
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_all(db)
    .await
}

async fn fetch_ltl_reweigh_reclass_controls_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<Vec<LtlReweighReclassControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlReweighReclassControlRow>(
        r#"
        select id, order_id, control_type, change_type, carrier,
            original_weight_lbs, revised_weight_lbs, original_class, revised_class,
            carrier_invoice_delta_cents, quote_delta_cents, customer_rebill_cents,
            claim_impact_cents, margin_impact_cents, approval_state, dispute_state,
            customer_approval_state, accounting_sync_state, document_ids,
            customer_visible, blockers, evidence, redacted_fields, actor_email,
            reason, duplicate_key, created_at, updated_at
        from ltl_reweigh_reclass_controls
        where company_name = $1 and order_id = $2
        order by updated_at desc, created_at desc, id
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_all(&mut **transaction)
    .await
}

async fn select_ltl_reweigh_reclass_control_for_update(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    control_id: Uuid,
) -> Result<Option<LtlReweighReclassControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlReweighReclassControlRow>(
        r#"
        select id, order_id, control_type, change_type, carrier,
            original_weight_lbs, revised_weight_lbs, original_class, revised_class,
            carrier_invoice_delta_cents, quote_delta_cents, customer_rebill_cents,
            claim_impact_cents, margin_impact_cents, approval_state, dispute_state,
            customer_approval_state, accounting_sync_state, document_ids,
            customer_visible, blockers, evidence, redacted_fields, actor_email,
            reason, duplicate_key, created_at, updated_at
        from ltl_reweigh_reclass_controls
        where company_name = $1 and order_id = $2 and id = $3
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(control_id)
    .fetch_optional(&mut **transaction)
    .await
}

async fn record_ltl_reweigh_reclass_control_transaction(
    db: PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    control_id: Option<Uuid>,
    operation_type: &'static str,
    route: &'static str,
    request: &LtlReweighReclassControlRequest,
) -> Result<LtlReweighReclassControlMutationResponse, Response> {
    let evidence_input = request.evidence.clone().unwrap_or_else(|| json!({}));
    let carrier_evidence = request
        .carrier_evidence
        .clone()
        .unwrap_or_else(|| json!({}));
    if ltl_provider_payload_contains_secret(&evidence_input)
        || ltl_provider_payload_contains_secret(&carrier_evidence)
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_reweigh_reclass_payload_forbidden",
        ));
    }

    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_reweigh_reclass_failed",
        )
    })?;
    let snapshot =
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;

    let change_id = request
        .change_id
        .or(request.packet_id)
        .or(control_id)
        .unwrap_or_else(Uuid::new_v4);
    let existing = select_ltl_reweigh_reclass_control_for_update(
        &mut transaction,
        company_name,
        order_id,
        change_id,
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_reweigh_reclass_lookup_failed",
        )
    })?;
    let duplicate_key = clean_optional(&request.duplicate_key);
    if let Some(duplicate_key) = duplicate_key.as_ref() {
        if !request.allow_duplicate.unwrap_or(false)
            && ltl_reweigh_reclass_duplicate_exists(
                &mut transaction,
                company_name,
                order_id,
                change_id,
                duplicate_key,
            )
            .await?
        {
            return Err(api_error(
                StatusCode::CONFLICT,
                "ltl_reweigh_reclass_duplicate",
            ));
        }
    }

    let control_type = ltl_reweigh_reclass_control_type(operation_type);
    let change_type = ltl_reweigh_reclass_type(request, existing.as_ref())?;
    let carrier = clean_optional(&request.carrier)
        .or_else(|| existing.as_ref().and_then(|row| row.carrier.clone()));
    let original_weight_lbs = request
        .original_weight_lbs
        .or_else(|| existing.as_ref().and_then(|row| row.original_weight_lbs));
    let revised_weight_lbs = request
        .revised_weight_lbs
        .or_else(|| existing.as_ref().and_then(|row| row.revised_weight_lbs));
    let original_class = clean_optional(&request.original_class)
        .or_else(|| existing.as_ref().and_then(|row| row.original_class.clone()));
    let revised_class = clean_optional(&request.revised_class)
        .or_else(|| existing.as_ref().and_then(|row| row.revised_class.clone()));
    let carrier_invoice_delta_cents = request.carrier_invoice_delta_cents.or_else(|| {
        existing
            .as_ref()
            .and_then(|row| row.carrier_invoice_delta_cents)
    });
    let quote_delta_cents = request
        .quote_delta_cents
        .or_else(|| existing.as_ref().and_then(|row| row.quote_delta_cents));
    let customer_rebill_cents = request
        .customer_rebill_cents
        .or_else(|| existing.as_ref().and_then(|row| row.customer_rebill_cents))
        .or_else(|| {
            if operation_type == "reweigh_reclass_billing_impact_recorded" {
                Some(carrier_invoice_delta_cents.unwrap_or(0) + quote_delta_cents.unwrap_or(0))
            } else {
                None
            }
        });
    let claim_impact_cents = request
        .claim_impact_cents
        .or_else(|| existing.as_ref().and_then(|row| row.claim_impact_cents));
    let margin_impact_cents = request
        .margin_impact_cents
        .or_else(|| existing.as_ref().and_then(|row| row.margin_impact_cents))
        .or_else(|| {
            customer_rebill_cents.map(|rebill| rebill - carrier_invoice_delta_cents.unwrap_or(0))
        });
    let approval_state = ltl_reweigh_reclass_approval_state(request, existing.as_ref())?;
    let dispute_state =
        ltl_reweigh_reclass_dispute_state(operation_type, request, existing.as_ref())?;
    let customer_approval_state =
        ltl_reweigh_reclass_customer_approval_state(request, existing.as_ref())?;
    let accounting_sync_state =
        ltl_reweigh_reclass_accounting_sync_state(request, existing.as_ref())?;
    let document_ids = ltl_reweigh_reclass_document_ids(request, existing.as_ref());
    let customer_visible = request
        .customer_visible
        .or_else(|| existing.as_ref().map(|row| row.customer_visible))
        .unwrap_or(false);
    let actor_email = clean_optional(&request.actor).unwrap_or_else(|| user.email.clone());
    let reason = clean_optional(&request.reason);
    let blockers = ltl_reweigh_reclass_control_blockers(
        operation_type,
        request,
        carrier.as_deref(),
        original_weight_lbs,
        revised_weight_lbs,
        original_class.as_deref(),
        revised_class.as_deref(),
        &approval_state,
        &dispute_state,
        &customer_approval_state,
        &accounting_sync_state,
        &document_ids,
        customer_visible,
    )?;
    let evidence = ltl_reweigh_reclass_control_evidence(
        operation_type,
        request,
        &evidence_input,
        &carrier_evidence,
        &change_type,
        carrier.as_deref(),
        original_weight_lbs,
        revised_weight_lbs,
        original_class.as_deref(),
        revised_class.as_deref(),
        carrier_invoice_delta_cents,
        quote_delta_cents,
        customer_rebill_cents,
        claim_impact_cents,
        margin_impact_cents,
        &document_ids,
    );

    sqlx::query(
        r#"
        insert into ltl_reweigh_reclass_controls (
            id, company_name, order_id, control_type, change_type, carrier,
            original_weight_lbs, revised_weight_lbs, original_class, revised_class,
            carrier_invoice_delta_cents, quote_delta_cents, customer_rebill_cents,
            claim_impact_cents, margin_impact_cents, approval_state, dispute_state,
            customer_approval_state, accounting_sync_state, document_ids,
            customer_visible, blockers, evidence, redacted_fields, actor_email,
            reason, duplicate_key
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13,
            $14, $15, $16, $17, $18, $19, $20, $21, $22, $23, $24, $25, $26, $27)
        on conflict (id) do update set
            control_type = excluded.control_type,
            change_type = excluded.change_type,
            carrier = coalesce(excluded.carrier, ltl_reweigh_reclass_controls.carrier),
            original_weight_lbs = coalesce(excluded.original_weight_lbs, ltl_reweigh_reclass_controls.original_weight_lbs),
            revised_weight_lbs = coalesce(excluded.revised_weight_lbs, ltl_reweigh_reclass_controls.revised_weight_lbs),
            original_class = coalesce(excluded.original_class, ltl_reweigh_reclass_controls.original_class),
            revised_class = coalesce(excluded.revised_class, ltl_reweigh_reclass_controls.revised_class),
            carrier_invoice_delta_cents = coalesce(excluded.carrier_invoice_delta_cents, ltl_reweigh_reclass_controls.carrier_invoice_delta_cents),
            quote_delta_cents = coalesce(excluded.quote_delta_cents, ltl_reweigh_reclass_controls.quote_delta_cents),
            customer_rebill_cents = coalesce(excluded.customer_rebill_cents, ltl_reweigh_reclass_controls.customer_rebill_cents),
            claim_impact_cents = coalesce(excluded.claim_impact_cents, ltl_reweigh_reclass_controls.claim_impact_cents),
            margin_impact_cents = coalesce(excluded.margin_impact_cents, ltl_reweigh_reclass_controls.margin_impact_cents),
            approval_state = excluded.approval_state,
            dispute_state = excluded.dispute_state,
            customer_approval_state = excluded.customer_approval_state,
            accounting_sync_state = excluded.accounting_sync_state,
            document_ids = excluded.document_ids,
            customer_visible = excluded.customer_visible,
            blockers = excluded.blockers,
            evidence = ltl_reweigh_reclass_controls.evidence || excluded.evidence,
            redacted_fields = excluded.redacted_fields,
            actor_email = excluded.actor_email,
            reason = excluded.reason,
            duplicate_key = coalesce(excluded.duplicate_key, ltl_reweigh_reclass_controls.duplicate_key),
            updated_at = now()
        where ltl_reweigh_reclass_controls.company_name = excluded.company_name
          and ltl_reweigh_reclass_controls.order_id = excluded.order_id
        "#,
    )
    .bind(change_id)
    .bind(company_name)
    .bind(order_id)
    .bind(control_type)
    .bind(&change_type)
    .bind(&carrier)
    .bind(original_weight_lbs)
    .bind(revised_weight_lbs)
    .bind(&original_class)
    .bind(&revised_class)
    .bind(carrier_invoice_delta_cents)
    .bind(quote_delta_cents)
    .bind(customer_rebill_cents)
    .bind(claim_impact_cents)
    .bind(margin_impact_cents)
    .bind(&approval_state)
    .bind(&dispute_state)
    .bind(&customer_approval_state)
    .bind(&accounting_sync_state)
    .bind(&document_ids)
    .bind(customer_visible)
    .bind(json!(blockers))
    .bind(&evidence)
    .bind(json!(ltl_reweigh_reclass_redacted_fields()))
    .bind(&actor_email)
    .bind(&reason)
    .bind(&duplicate_key)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_reweigh_reclass_failed"))?;

    apply_ltl_reweigh_reclass_side_effect(
        &mut transaction,
        &user,
        company_name,
        order_id,
        &change_type,
        carrier_invoice_delta_cents,
        customer_rebill_cents,
        claim_impact_cents,
        &approval_state,
        &dispute_state,
        &document_ids,
        &blockers,
    )
    .await?;

    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        route,
        operation_type,
        json!({"status": snapshot.status, "billing_state": snapshot.billing_state}),
        json!({
            "change_id": change_id,
            "control_type": control_type,
            "change_type": change_type,
            "carrier": carrier,
            "approval_state": approval_state,
            "dispute_state": dispute_state,
            "customer_approval_state": customer_approval_state,
            "accounting_sync_state": accounting_sync_state,
            "carrier_invoice_delta_cents": carrier_invoice_delta_cents,
            "customer_rebill_cents": customer_rebill_cents,
            "claim_impact_cents": claim_impact_cents,
            "margin_impact_cents": margin_impact_cents,
            "document_count": document_ids.len(),
            "blockers": blockers,
        }),
        json!([
            "reweigh_reclass",
            "billing_impact",
            "customer_rebill",
            "claim",
            "margin"
        ]),
        json!(ltl_reweigh_reclass_redacted_fields()),
        json!({
            "actor": actor_email,
            "duplicate_key": duplicate_key,
            "evidence_hash": ltl_provider_payload_hash(&evidence),
            "carrier_evidence": "stored_redacted",
        }),
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_reweigh_reclass_audit_failed",
        )
    })?;

    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_reweigh_reclass_failed",
        )
    })?;

    Ok(LtlReweighReclassControlMutationResponse {
        route,
        order_id,
        change_id,
        control_type: control_type.to_string(),
        change_type,
        approval_state,
        dispute_state,
        customer_approval_state,
        billing_state: if blockers.is_empty() {
            "unchanged"
        } else {
            "blocked"
        },
        carrier_invoice_delta_cents,
        customer_rebill_cents,
        claim_impact_cents,
        margin_impact_cents,
        blockers,
        audit_state: "recorded",
        redacted_fields: ltl_reweigh_reclass_redacted_fields(),
    })
}

async fn ltl_reweigh_reclass_duplicate_exists(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    control_id: Uuid,
    duplicate_key: &str,
) -> Result<bool, Response> {
    let existing: Option<(Uuid,)> = sqlx::query_as(
        r#"
        select id from ltl_reweigh_reclass_controls
        where company_name = $1 and order_id = $2 and duplicate_key = $3 and id <> $4
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(duplicate_key)
    .bind(control_id)
    .fetch_optional(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_reweigh_reclass_duplicate_check_failed",
        )
    })?;
    Ok(existing.is_some())
}

async fn apply_ltl_reweigh_reclass_side_effect(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    company_name: &str,
    order_id: Uuid,
    change_type: &str,
    carrier_invoice_delta_cents: Option<i64>,
    customer_rebill_cents: Option<i64>,
    claim_impact_cents: Option<i64>,
    approval_state: &str,
    dispute_state: &str,
    document_ids: &[Uuid],
    blockers: &[String],
) -> Result<(), Response> {
    let accessorial_state = if !blockers.is_empty() {
        "blocked"
    } else if approval_state == "approved" {
        "approved"
    } else if dispute_state != "not_disputed" && dispute_state != "resolved" {
        "disputed"
    } else {
        "requested"
    };
    sqlx::query(
        r#"
        insert into ltl_accessorial_controls (
            id, company_name, order_id, accessorial_code, accessorial_label,
            accessorial_state, accessorial_cents, billing_handoff_state,
            customer_visible, blockers, evidence, redacted_fields, actor_email, reason
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, false, $9, $10, $11, $12, $13)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(change_type)
    .bind(if change_type == "reclass" {
        "Reclass"
    } else {
        "Reweigh"
    })
    .bind(accessorial_state)
    .bind(carrier_invoice_delta_cents.map(i64::abs))
    .bind(if blockers.is_empty() {
        "ready"
    } else {
        "blocked"
    })
    .bind(json!(blockers))
    .bind(json!({
        "carrier_invoice_delta_cents": carrier_invoice_delta_cents,
        "customer_rebill_cents": customer_rebill_cents,
        "claim_impact_cents": claim_impact_cents,
        "document_ids": document_ids,
    }))
    .bind(json!(ltl_reweigh_reclass_redacted_fields()))
    .bind(&user.email)
    .bind("reweigh_reclass_financial_workflow")
    .execute(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_reweigh_reclass_accessorial_failed",
        )
    })?;

    if claim_impact_cents.unwrap_or(0) != 0
        || (dispute_state != "not_disputed" && dispute_state != "resolved")
    {
        sqlx::query(
            r#"
            insert into ltl_order_claims_state (
                id, company_name, order_id, claim_id, claim_state, osd_state,
                reweigh_reclass_state, delivery_receipt_state, evidence_document_ids,
                updated_at
            )
            values ($1, $2, $3, $4, 'in_review', 'none', $5, 'not_received', $6, now())
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(format!("rr-claim-{}", Uuid::new_v4().simple()))
        .bind(dispute_state)
        .bind(document_ids)
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_reweigh_reclass_claim_state_failed",
            )
        })?;
    }

    if !blockers.is_empty() {
        sqlx::query(
            r#"
            insert into ltl_order_billing_state (
                id, company_name, order_id, billing_state, readiness_blockers,
                carrier_invoice_state, rebill_state, updated_at
            )
            values ($1, $2, $3, 'blocked', $4::jsonb, 'variance', $5, now())
            on conflict (company_name, order_id) do update set
                billing_state = 'blocked',
                readiness_blockers = excluded.readiness_blockers,
                carrier_invoice_state = 'variance',
                rebill_state = excluded.rebill_state,
                updated_at = now()
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(json!(blockers))
        .bind(if customer_rebill_cents.unwrap_or(0) != 0 {
            "pending"
        } else {
            "none"
        })
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_reweigh_reclass_billing_state_failed",
            )
        })?;
        sqlx::query(
            r#"
            update ltl_orders
            set billing_state = 'blocked',
                exception_state = 'blocked',
                updated_at = now(),
                updated_by_user_id = $3,
                updated_by = $4
            where company_name = $1 and id = $2
            "#,
        )
        .bind(company_name)
        .bind(order_id)
        .bind(user.id)
        .bind(&user.email)
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_reweigh_reclass_order_state_failed",
            )
        })?;
    }
    Ok(())
}

fn ltl_reweigh_reclass_control_type(operation_type: &str) -> &'static str {
    match operation_type {
        "reweigh_reclass_packet_created" => "packet",
        "reweigh_reclass_decided" => "decision",
        "reweigh_reclass_disputed" => "dispute",
        "reweigh_reclass_carrier_evidence_recorded" => "carrier_evidence",
        "reweigh_reclass_customer_approval_recorded" => "customer_approval",
        "reweigh_reclass_billing_impact_recorded" => "billing_impact",
        "reweigh_reclass_document_packet_recorded" => "document_packet",
        _ => "change",
    }
}

fn ltl_reweigh_reclass_type(
    request: &LtlReweighReclassControlRequest,
    existing: Option<&LtlReweighReclassControlRow>,
) -> Result<String, Response> {
    let change_type = clean_optional(&request.change_type)
        .or_else(|| existing.map(|row| row.change_type.clone()))
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_reweigh_reclass_type_invalid"))?
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(change_type.as_str(), "reweigh" | "reclass") {
        Ok(change_type)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_reweigh_reclass_type_invalid",
        ))
    }
}

fn ltl_reweigh_reclass_approval_state(
    request: &LtlReweighReclassControlRequest,
    existing: Option<&LtlReweighReclassControlRow>,
) -> Result<String, Response> {
    let state = clean_optional(&request.approval_state)
        .or_else(|| existing.map(|row| row.approval_state.clone()))
        .unwrap_or_else(|| "pending".to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(state.as_str(), "pending" | "approved" | "rejected") {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_reweigh_reclass_approval_state_invalid",
        ))
    }
}

fn ltl_reweigh_reclass_dispute_state(
    operation_type: &str,
    request: &LtlReweighReclassControlRequest,
    existing: Option<&LtlReweighReclassControlRow>,
) -> Result<String, Response> {
    let state = clean_optional(&request.dispute_state)
        .or_else(|| existing.map(|row| row.dispute_state.clone()))
        .unwrap_or_else(|| {
            if operation_type == "reweigh_reclass_disputed" {
                "customer_disputed".to_string()
            } else {
                "not_disputed".to_string()
            }
        })
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(
        state.as_str(),
        "not_disputed" | "customer_disputed" | "carrier_disputed" | "resolved"
    ) {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_reweigh_reclass_dispute_state_invalid",
        ))
    }
}

fn ltl_reweigh_reclass_customer_approval_state(
    request: &LtlReweighReclassControlRequest,
    existing: Option<&LtlReweighReclassControlRow>,
) -> Result<String, Response> {
    let state = clean_optional(&request.customer_approval_state)
        .or_else(|| existing.map(|row| row.customer_approval_state.clone()))
        .unwrap_or_else(|| "pending".to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(
        state.as_str(),
        "not_required" | "pending" | "approved" | "rejected"
    ) {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_reweigh_reclass_customer_approval_invalid",
        ))
    }
}

fn ltl_reweigh_reclass_accounting_sync_state(
    request: &LtlReweighReclassControlRequest,
    existing: Option<&LtlReweighReclassControlRow>,
) -> Result<String, Response> {
    let state = clean_optional(&request.accounting_sync_state)
        .or_else(|| existing.map(|row| row.accounting_sync_state.clone()))
        .unwrap_or_else(|| "not_synced".to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(
        state.as_str(),
        "not_synced" | "pending" | "synced" | "failed" | "blocked"
    ) {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_reweigh_reclass_accounting_sync_invalid",
        ))
    }
}

fn ltl_reweigh_reclass_document_ids(
    request: &LtlReweighReclassControlRequest,
    existing: Option<&LtlReweighReclassControlRow>,
) -> Vec<Uuid> {
    let mut ids = existing
        .map(|row| row.document_ids.clone())
        .unwrap_or_default();
    for id in request.document_ids.clone().unwrap_or_default() {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

fn ltl_reweigh_reclass_control_blockers(
    operation_type: &str,
    request: &LtlReweighReclassControlRequest,
    carrier: Option<&str>,
    original_weight_lbs: Option<i64>,
    revised_weight_lbs: Option<i64>,
    original_class: Option<&str>,
    revised_class: Option<&str>,
    approval_state: &str,
    dispute_state: &str,
    customer_approval_state: &str,
    accounting_sync_state: &str,
    document_ids: &[Uuid],
    customer_visible: bool,
) -> Result<Vec<String>, Response> {
    if customer_visible && request.redaction_applied != Some(true) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_reweigh_reclass_redaction_required",
        ));
    }
    if carrier.map_or(true, |value| value.trim().is_empty()) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_reweigh_reclass_carrier_required",
        ));
    }
    if document_ids.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_reweigh_reclass_evidence_required",
        ));
    }
    if original_weight_lbs.unwrap_or(0) <= 0 || revised_weight_lbs.unwrap_or(0) <= 0 {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_reweigh_reclass_weight_required",
        ));
    }
    if original_class.map_or(true, |value| value.trim().is_empty())
        || revised_class.map_or(true, |value| value.trim().is_empty())
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_reweigh_reclass_class_required",
        ));
    }
    if operation_type == "reweigh_reclass_decided"
        && matches!(approval_state, "approved" | "rejected")
        && clean_optional(&request.approved_by)
            .or_else(|| clean_optional(&request.actor))
            .is_none()
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_reweigh_reclass_decision_actor_required",
        ));
    }
    let mut blockers = Vec::new();
    if approval_state != "approved" {
        blockers.push("ltl_reweigh_reclass_approval_required".to_string());
    }
    if dispute_state != "not_disputed" && dispute_state != "resolved" {
        blockers.push("ltl_reweigh_reclass_dispute_open".to_string());
    }
    if customer_approval_state == "pending" {
        blockers.push("ltl_reweigh_reclass_customer_approval_required".to_string());
    }
    if matches!(accounting_sync_state, "pending" | "failed" | "blocked") {
        blockers.push("ltl_reweigh_reclass_accounting_sync_pending".to_string());
    }
    blockers.sort();
    blockers.dedup();
    Ok(blockers)
}

fn ltl_reweigh_reclass_control_evidence(
    operation_type: &str,
    request: &LtlReweighReclassControlRequest,
    evidence_input: &Value,
    carrier_evidence: &Value,
    change_type: &str,
    carrier: Option<&str>,
    original_weight_lbs: Option<i64>,
    revised_weight_lbs: Option<i64>,
    original_class: Option<&str>,
    revised_class: Option<&str>,
    carrier_invoice_delta_cents: Option<i64>,
    quote_delta_cents: Option<i64>,
    customer_rebill_cents: Option<i64>,
    claim_impact_cents: Option<i64>,
    margin_impact_cents: Option<i64>,
    document_ids: &[Uuid],
) -> Value {
    redact_ltl_value(json!({
        "operation_type": operation_type,
        "change_type": change_type,
        "carrier": carrier,
        "original_weight_lbs": original_weight_lbs,
        "revised_weight_lbs": revised_weight_lbs,
        "original_class": original_class,
        "revised_class": revised_class,
        "carrier_invoice_delta_cents": carrier_invoice_delta_cents,
        "quote_delta_cents": quote_delta_cents,
        "customer_rebill_cents": customer_rebill_cents,
        "claim_impact_cents": claim_impact_cents,
        "margin_impact_cents": margin_impact_cents,
        "approval_state": request.approval_state,
        "approved_by": request.approved_by,
        "dispute_state": request.dispute_state,
        "customer_approval_state": request.customer_approval_state,
        "accounting_sync_state": request.accounting_sync_state,
        "document_ids": document_ids,
        "operator_evidence": evidence_input,
        "carrier_evidence": carrier_evidence,
        "raw_provider_payload": "redacted",
        "restricted_rates": "redacted",
        "private_notes": "redacted",
    }))
}

fn ltl_reweigh_reclass_redacted_fields() -> Vec<&'static str> {
    vec![
        "restricted_rates",
        "carrier_cost",
        "customer_sell",
        "margin",
        "private_tariffs",
        "raw_provider_payload",
        "document_contents",
        "private_notes",
        "claim_strategy",
    ]
}

fn ltl_reweigh_reclass_control_summary_from_rows(rows: &[LtlReweighReclassControlRow]) -> Value {
    let blockers = ltl_reweigh_reclass_handoff_blockers_from_rows(rows);
    let carrier_delta: i64 = rows
        .iter()
        .filter_map(|row| row.carrier_invoice_delta_cents)
        .sum();
    let customer_rebill: i64 = rows
        .iter()
        .filter_map(|row| row.customer_rebill_cents)
        .sum();
    let margin_impact: i64 = rows.iter().filter_map(|row| row.margin_impact_cents).sum();
    json!({
        "summary_state": if blockers.is_empty() { "ready" } else { "blocked" },
        "changes": rows.len(),
        "carrier_invoice_delta_cents": carrier_delta,
        "customer_rebill_cents": customer_rebill,
        "margin_impact_cents": margin_impact,
        "blockers": blockers,
    })
}

fn ltl_reweigh_reclass_handoff_blockers_from_rows(
    rows: &[LtlReweighReclassControlRow],
) -> Vec<String> {
    let mut blockers = Vec::new();
    for row in rows {
        blockers.extend(ltl_blockers_from_json(&row.blockers));
        if row.approval_state != "approved" {
            blockers.push("ltl_reweigh_reclass_approval_required".to_string());
        }
        if row.dispute_state != "not_disputed" && row.dispute_state != "resolved" {
            blockers.push("ltl_reweigh_reclass_dispute_open".to_string());
        }
        if row.document_ids.is_empty() {
            blockers.push("ltl_reweigh_reclass_evidence_required".to_string());
        }
    }
    blockers.sort();
    blockers.dedup();
    blockers
}

async fn fetch_ltl_enterprise_controls(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Option<Uuid>,
    control_domain: &str,
) -> Result<Vec<LtlEnterpriseControlRow>, sqlx::Error> {
    sqlx::query_as::<_, LtlEnterpriseControlRow>(
        r#"
        select id, order_id, control_domain, control_type, control_state, route,
            actor_email, reason, blockers, evidence, redacted_fields, duplicate_key,
            created_at, updated_at
        from ltl_enterprise_controls
        where company_name = $1
          and control_domain = $2
          and (($3::uuid is null and order_id is null) or order_id = $3)
        order by created_at desc, updated_at desc
        limit 250
        "#,
    )
    .bind(company_name)
    .bind(control_domain)
    .bind(order_id)
    .fetch_all(db)
    .await
}

async fn ltl_enterprise_control_summary(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Option<Uuid>,
    control_domain: &str,
) -> Result<Value, sqlx::Error> {
    if let Some(order_id) = order_id {
        let snapshot = select_ltl_execution_snapshot(db, company_name, order_id).await?;
        let Some(snapshot) = snapshot else {
            return Ok(json!({"summary_state": "missing_order"}));
        };
        let blockers = ltl_enterprise_snapshot_blockers(control_domain, &snapshot);
        return Ok(json!({
            "summary_state": if blockers.is_empty() { "ready" } else { "blocked" },
            "order_number": snapshot.order_number,
            "order_status": snapshot.status,
            "billing_state": snapshot.billing_state,
            "rate_state": snapshot.rate_state,
            "tender_state": snapshot.tender_state,
            "pod_document_count": snapshot.pod_document_count,
            "carrier_invoice_count": snapshot.carrier_invoice_count,
            "required_document_missing_count": snapshot.required_document_missing_count,
            "unresolved_exception_count": snapshot.unresolved_exception_count,
            "open_claim_blocker_count": snapshot.open_claim_blocker_count,
            "unapproved_accessorial_count": snapshot.unapproved_accessorial_count,
            "blockers": blockers,
        }));
    }

    let totals: (i64, i64, i64, i64) = sqlx::query_as(
        r#"
        select
            count(*) as total_orders,
            count(*) filter (where status not in ('closed', 'canceled')) as open_orders,
            count(*) filter (where billing_state in ('blocked', 'hold', 'billing_hold')) as billing_blockers,
            count(*) filter (where exception_state in ('blocked', 'exception')) as exception_blockers
        from ltl_orders
        where company_name = $1
        "#,
    )
    .bind(company_name)
    .fetch_one(db)
    .await?;

    Ok(json!({
        "summary_state": if totals.1 == 0 && totals.2 == 0 && totals.3 == 0 { "ready" } else { "blocked" },
        "control_domain": control_domain,
        "total_orders": totals.0,
        "open_orders": totals.1,
        "billing_blockers": totals.2,
        "exception_blockers": totals.3,
    }))
}

async fn record_ltl_enterprise_control_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    company_name: &str,
    order_id: Option<Uuid>,
    control_domain: &'static str,
    control_type: &'static str,
    route: &'static str,
    request: &LtlEnterpriseControlRequest,
) -> Result<LtlEnterpriseControlMutationResponse, Response> {
    let evidence_input = request.evidence.clone().unwrap_or_else(|| json!({}));
    if ltl_provider_payload_contains_secret(&evidence_input) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_enterprise_payload_secret_forbidden",
        ));
    }
    let duplicate_key = ltl_enterprise_duplicate_key(control_domain, control_type, request);
    let actor_email = clean_optional(&request.actor).unwrap_or_else(|| user.email.clone());

    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_enterprise_control_failed",
        )
    })?;

    let snapshot = if let Some(order_id) = order_id {
        Some(
            select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
                .await
                .map_err(|_| {
                    api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed")
                })?
                .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?,
        )
    } else {
        None
    };

    if let Some(duplicate_key) = duplicate_key.as_ref() {
        if !request.allow_duplicate.unwrap_or(false)
            && ltl_enterprise_duplicate_exists(
                &mut transaction,
                company_name,
                order_id,
                control_domain,
                duplicate_key,
            )
            .await?
        {
            let code = if control_domain == "notification" {
                "ltl_notification_duplicate"
            } else {
                "ltl_enterprise_duplicate_control"
            };
            return Err(api_error(StatusCode::CONFLICT, code));
        }
    }

    let blockers =
        ltl_enterprise_control_blockers(control_domain, control_type, request, snapshot.as_ref())?;
    if control_type == "closeout_recorded"
        && !blockers.is_empty()
        && !request.manager_override.unwrap_or(false)
    {
        return Err(api_error(StatusCode::CONFLICT, "ltl_closeout_not_ready"));
    }
    if control_domain == "freeze" && !blockers.is_empty() {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_freeze_readiness_blocked",
        ));
    }
    if control_type == "liability_approved"
        && blockers
            .iter()
            .any(|blocker| blocker == "ltl_liability_approval_required")
    {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_liability_approval_required",
        ));
    }
    if control_type == "margin_approved"
        && blockers
            .iter()
            .any(|blocker| blocker == "ltl_margin_redaction_required")
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_margin_redaction_required",
        ));
    }

    let control_state =
        ltl_enterprise_control_state(control_domain, control_type, request, &blockers)?;
    let evidence = ltl_enterprise_evidence(control_domain, control_type, request, &evidence_input);
    let control_id = Uuid::new_v4();
    sqlx::query(
        r#"
        insert into ltl_enterprise_controls (
            id, company_name, order_id, control_domain, control_type, control_state,
            route, actor_email, reason, blockers, evidence, redacted_fields, duplicate_key
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
        "#,
    )
    .bind(control_id)
    .bind(company_name)
    .bind(order_id)
    .bind(control_domain)
    .bind(control_type)
    .bind(&control_state)
    .bind(route)
    .bind(&actor_email)
    .bind(clean_optional(&request.reason))
    .bind(json!(blockers))
    .bind(&evidence)
    .bind(json!(ltl_enterprise_redacted_fields()))
    .bind(&duplicate_key)
    .execute(&mut *transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_enterprise_control_failed",
        )
    })?;

    if let Some(order_id) = order_id {
        apply_ltl_enterprise_control_side_effects(
            &mut transaction,
            company_name,
            order_id,
            control_type,
            request,
            &blockers,
        )
        .await?;
        insert_ltl_audit_event(
            &mut transaction,
            &user,
            &headers,
            company_name,
            order_id,
            route,
            control_type,
            snapshot
                .as_ref()
                .map(|snapshot| {
                    json!({
                        "status": snapshot.status,
                        "billing_state": snapshot.billing_state,
                        "pod_document_count": snapshot.pod_document_count,
                        "open_claim_blocker_count": snapshot.open_claim_blocker_count,
                    })
                })
                .unwrap_or(Value::Null),
            json!({
                "control_id": control_id,
                "control_domain": control_domain,
                "control_type": control_type,
                "control_state": control_state,
                "blockers": blockers,
            }),
            json!(["enterprise_control", control_domain, control_type]),
            json!(ltl_enterprise_redacted_fields()),
            json!({
                "actor": actor_email,
                "reason": request.reason,
                "duplicate_key": duplicate_key,
                "evidence_hash": ltl_provider_payload_hash(&evidence),
                "restricted_payload": "redacted",
            }),
        )
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_enterprise_audit_failed",
            )
        })?;
    }

    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_enterprise_control_failed",
        )
    })?;

    Ok(LtlEnterpriseControlMutationResponse {
        route,
        order_id,
        control_id,
        control_domain: control_domain.to_string(),
        control_type: control_type.to_string(),
        control_state,
        blockers,
        audit_state: "recorded",
        redacted_fields: ltl_enterprise_redacted_fields(),
    })
}

async fn ltl_enterprise_duplicate_exists(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Option<Uuid>,
    control_domain: &str,
    duplicate_key: &str,
) -> Result<bool, Response> {
    let existing: Option<(Uuid,)> = sqlx::query_as(
        r#"
        select id from ltl_enterprise_controls
        where company_name = $1
          and control_domain = $2
          and duplicate_key = $3
          and (($4::uuid is null and order_id is null) or order_id = $4)
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(control_domain)
    .bind(duplicate_key)
    .bind(order_id)
    .fetch_optional(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_enterprise_duplicate_check_failed",
        )
    })?;
    Ok(existing.is_some())
}

async fn apply_ltl_enterprise_control_side_effects(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    control_type: &str,
    request: &LtlEnterpriseControlRequest,
    blockers: &[String],
) -> Result<(), Response> {
    if control_type == "closeout_recorded"
        && (blockers.is_empty() || request.manager_override.unwrap_or(false))
    {
        sqlx::query(
            r#"
            update ltl_orders
            set status = 'closed',
                billing_state = 'closed',
                updated_at = now()
            where company_name = $1 and id = $2
            "#,
        )
        .bind(company_name)
        .bind(order_id)
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_closeout_update_failed",
            )
        })?;
    } else if control_type == "closeout_reopened" {
        sqlx::query(
            r#"
            update ltl_orders
            set status = 'billing_ready',
                billing_state = 'ready',
                updated_at = now()
            where company_name = $1 and id = $2
            "#,
        )
        .bind(company_name)
        .bind(order_id)
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_closeout_reopen_failed",
            )
        })?;
    }
    Ok(())
}

async fn ltl_provider_attempt_number(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    request: &LtlProviderOperationRequest,
) -> Result<i32, Response> {
    if let Some(parent_id) = request.retry_parent_operation_id {
        let attempt: Option<(i32,)> = sqlx::query_as(
            r#"
            select attempt_number from ltl_provider_operations
            where id = $1 and company_name = $2 and order_id = $3
            for update
            "#,
        )
        .bind(parent_id)
        .bind(company_name)
        .bind(order_id)
        .fetch_optional(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_provider_retry_lookup_failed",
            )
        })?;
        let Some(attempt) = attempt else {
            return Err(api_error(
                StatusCode::NOT_FOUND,
                "ltl_provider_retry_parent_not_found",
            ));
        };
        Ok(attempt.0 + 1)
    } else {
        Ok(1)
    }
}

async fn ltl_provider_event_is_stale(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    event_at: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let latest: Option<(Option<DateTime<Utc>>,)> = sqlx::query_as(
        "select max(event_at) from ltl_order_tracking_events where company_name = $1 and order_id = $2",
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_optional(&mut **transaction)
    .await?;
    Ok(latest
        .and_then(|row| row.0)
        .is_some_and(|latest| event_at < latest))
}

async fn insert_ltl_provider_inbound_event(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    provider_key: &str,
    operation_type: &str,
    event_type: &str,
    event_at: DateTime<Utc>,
    signature_state: &'static str,
    payload_hash: Option<&str>,
    sanitized_payload: &Value,
    request: &LtlProviderOperationRequest,
) -> Result<(), Response> {
    let provider_event_id = clean_optional(&request.provider_event_id)
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_provider_event_id_required"))?;
    let normalized_state = match operation_type {
        "provider_event_ingested" | "provider_webhook_ingested" => "normalized",
        _ => "received",
    };
    sqlx::query(
        r#"
        insert into ltl_provider_inbound_events (
            id, company_name, order_id, provider_key, provider_event_id, event_type,
            event_at, signature_state, normalized_state, payload_hash, sanitized_payload
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(provider_key)
    .bind(provider_event_id)
    .bind(event_type)
    .bind(event_at)
    .bind(signature_state)
    .bind(normalized_state)
    .bind(payload_hash)
    .bind(sanitized_payload)
    .execute(&mut **transaction)
    .await
    .map_err(|_| api_error(StatusCode::CONFLICT, "ltl_provider_duplicate_event"))?;
    Ok(())
}

async fn record_ltl_provider_tender_side_effect(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    company_name: &str,
    order_id: Uuid,
    provider_key: &str,
    operation_id: Uuid,
    operation_type: &str,
    request: &LtlProviderOperationRequest,
) -> Result<(), Response> {
    let tender_state = ltl_provider_tender_state(operation_type, request);
    let updated = sqlx::query(
        r#"
        update ltl_order_tender_state
        set tender_id = $3, tender_state = $4, provider = $5,
            provider_request_id = coalesce($6, provider_request_id),
            provider_response_state = coalesce($7, provider_response_state),
            sent_at = case when $4 in ('queued', 'sent', 'accepted') then coalesce(sent_at, now()) else sent_at end,
            accepted_at = case when $4 = 'accepted' then now() else accepted_at end,
            rejected_at = case when $4 = 'rejected' then now() else rejected_at end,
            retry_parent_tender_id = coalesce($8, retry_parent_tender_id),
            blockers = case when $4 in ('rejected', 'failed') then $9::jsonb else '[]'::jsonb end,
            updated_at = now()
        where company_name = $1 and order_id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(operation_id.to_string())
    .bind(&tender_state)
    .bind(provider_key)
    .bind(clean_optional(&request.provider_request_id))
    .bind(clean_optional(&request.provider_response_state))
    .bind(request.retry_parent_operation_id.map(|id| id.to_string()))
    .bind(json!(ltl_provider_operation_blockers(
        &tender_state,
        request.failure_class.as_deref()
    )))
    .execute(&mut **transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_provider_tender_state_failed"))?;

    if updated.rows_affected() == 0 {
        sqlx::query(
            r#"
            insert into ltl_order_tender_state (
                id, company_name, order_id, tender_id, tender_state, provider,
                provider_request_id, provider_response_state, sent_at, accepted_at,
                rejected_at, retry_parent_tender_id, blockers
            )
            values (
                $1, $2, $3, $4, $5, $6, $7, $8,
                case when $5 in ('queued', 'sent', 'accepted') then now() else null end,
                case when $5 = 'accepted' then now() else null end,
                case when $5 = 'rejected' then now() else null end,
                $9, $10
            )
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(operation_id.to_string())
        .bind(&tender_state)
        .bind(provider_key)
        .bind(clean_optional(&request.provider_request_id))
        .bind(clean_optional(&request.provider_response_state))
        .bind(request.retry_parent_operation_id.map(|id| id.to_string()))
        .bind(json!(ltl_provider_operation_blockers(
            &tender_state,
            request.failure_class.as_deref()
        )))
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_provider_tender_state_failed",
            )
        })?;
    }

    let order_status = match tender_state.as_str() {
        "accepted" => Some("booked"),
        "queued" | "sent" | "retried" => Some("tendered"),
        "rejected" | "failed" => Some("exception"),
        "canceled" => Some("canceled"),
        _ => None,
    };
    if let Some(order_status) = order_status {
        sqlx::query(
            r#"
            update ltl_orders
            set status = case when status in ('closed', 'delivered') then status else $3 end,
                exception_state = case when $3 = 'exception' then 'blocked' when exception_state = 'blocked' and $3 <> 'exception' then 'resolved' else exception_state end,
                updated_at = now(), updated_by_user_id = $4, updated_by = $5
            where company_name = $1 and id = $2
            "#,
        )
        .bind(company_name)
        .bind(order_id)
        .bind(order_status)
        .bind(user.id)
        .bind(&user.email)
        .execute(&mut **transaction)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_provider_tender_order_failed"))?;
    }
    Ok(())
}

async fn record_ltl_provider_tracking_side_effect(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    headers: &HeaderMap,
    company_name: &str,
    order_id: Uuid,
    provider_key: &str,
    operation_type: &str,
    event_type: Option<&str>,
    event_at: DateTime<Utc>,
    request: &LtlProviderOperationRequest,
) -> Result<(), Response> {
    let event_type = event_type.unwrap_or("in_transit");
    let tracking_status = ltl_tracking_status_for_event(event_type);
    let location = request
        .sanitized_payload
        .as_ref()
        .and_then(|payload| payload.get("location_name"))
        .and_then(Value::as_str)
        .and_then(clean_opt);
    sqlx::query(
        r#"
        insert into ltl_order_tracking_events (
            id, company_name, order_id, event_type, source, event_at, notes,
            location_name, city, state, correlation_id, actor_user_id, actor_email
        )
        values ($1, $2, $3, $4, 'provider', $5, $6, $7, null, null, $8, $9, $10)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(event_type)
    .bind(event_at)
    .bind(
        clean_optional(&request.reason)
            .or_else(|| Some(format!("{provider_key}:{operation_type}"))),
    )
    .bind(location.clone())
    .bind(ltl_correlation_id(headers))
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_provider_tracking_failed",
        )
    })?;

    sqlx::query(
        r#"
        update ltl_order_tracking_state
        set tracking_status = $3, last_event_status = $4, last_event_at = $5,
            last_location = coalesce($6, last_location), event_count = event_count + 1,
            provider_state = 'connected', stale = false, updated_at = now()
        where company_name = $1 and order_id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(tracking_status)
    .bind(event_type)
    .bind(event_at)
    .bind(location)
    .execute(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_provider_tracking_failed",
        )
    })?;

    let order_status = match event_type {
        "pickup_scheduled" => Some("pickup_scheduled"),
        "picked_up" => Some("picked_up"),
        "terminal_arrival" | "terminal_departure" | "in_transit" => Some("in_transit"),
        "out_for_delivery" => Some("out_for_delivery"),
        "delivered" | "pod_received" => Some("delivered"),
        "exception" | "delivery_attempted" => Some("exception"),
        _ => None,
    };
    if let Some(order_status) = order_status {
        sqlx::query(
        r#"
        update ltl_orders
        set status = case when status in ('closed', 'canceled') then status else $3 end,
                exception_state = case when $3 = 'exception' then 'blocked' when exception_state = 'blocked' and $3 <> 'exception' then 'resolved' else exception_state end,
                billing_state = case
                    when $6 in ('delivered', 'pod_received') and billing_state not in ('handed_off', 'invoiced', 'closed') then 'ready'
                    when $3 = 'exception' then 'blocked'
                    else billing_state
                end,
                updated_at = now(), updated_by_user_id = $4, updated_by = $5
            where company_name = $1 and id = $2
            "#,
        )
        .bind(company_name)
        .bind(order_id)
        .bind(order_status)
        .bind(user.id)
        .bind(&user.email)
        .bind(event_type)
        .execute(&mut **transaction)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_provider_tracking_order_failed"))?;
    }
    if event_type == "pickup_scheduled" {
        sqlx::query(
            r#"
            insert into ltl_order_appointments (
                id, company_name, order_id, appointment_type, appointment_at,
                appointment_window_start, appointment_window_end, contact_name,
                contact_phone, confirmation_number, status, created_by
            )
            values ($1, $2, $3, 'pickup', $4, null, null, null, null, null, 'scheduled', $5)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(event_at)
        .bind(&user.email)
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_provider_appointment_failed",
            )
        })?;
    }
    Ok(())
}

async fn record_ltl_provider_document_side_effect(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    company_name: &str,
    order_id: Uuid,
    provider_key: &str,
    operation_type: &str,
    request: &LtlProviderOperationRequest,
) -> Result<(), Response> {
    let document_type = ltl_provider_document_type(operation_type, request)?;
    let document_id = request.document_id.unwrap_or_else(Uuid::new_v4);
    let file_name = clean_optional(&request.file_name)
        .unwrap_or_else(|| format!("{provider_key}-{document_type}.json"));
    sqlx::query(
        r#"
        insert into ltl_order_document_links (
            id, company_name, order_id, document_id, document_type, document_state,
            file_name, generated, generated_by, generated_at, export_state
        )
        values ($1, $2, $3, $4, $5, 'uploaded', $6, false, $7, now(), 'not_exported')
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(document_id)
    .bind(document_type)
    .bind(file_name)
    .bind(&user.email)
    .execute(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_provider_document_failed",
        )
    })?;
    Ok(())
}

async fn record_ltl_pickup_execution_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    event_type: &'static str,
    route: &'static str,
    linked_appointment_id: Option<Uuid>,
    request: &LtlPickupExecutionRequest,
) -> Result<LtlPickupExecutionMutationResponse, Response> {
    let timezone = ltl_pickup_timezone(request)?;
    if let Some(code) = ltl_pickup_request_blocker(event_type, request) {
        return Err(api_error(StatusCode::BAD_REQUEST, code));
    }
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_pickup_failed"))?;
    let snapshot =
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    if matches!(snapshot.status.as_str(), "closed" | "canceled") {
        return Err(api_error(StatusCode::CONFLICT, "ltl_pickup_terminal_order"));
    }
    let event_id = Uuid::new_v4();
    let event_state = ltl_pickup_event_state(event_type);
    let appointment_id = upsert_ltl_pickup_appointment(
        &mut transaction,
        &user,
        company_name,
        order_id,
        event_type,
        linked_appointment_id,
        request,
    )
    .await?;
    let document_id = record_ltl_pickup_document_link(
        &mut transaction,
        &user,
        company_name,
        order_id,
        event_type,
        request,
    )
    .await?;
    let tracking_status = record_ltl_pickup_tracking(
        &mut transaction,
        &user,
        company_name,
        order_id,
        event_type,
        request,
        &headers,
    )
    .await?;
    let billing_state =
        update_ltl_pickup_order_state(&mut transaction, &user, company_name, order_id, event_type)
            .await?;
    let metadata = json!({
        "facility_rules": "enforced",
        "carrier_rules": "enforced",
        "shipper_availability": "checked",
        "appointment_window_start": request.appointment_window_start,
        "appointment_window_end": request.appointment_window_end,
        "confirmation_number": request.confirmation_number,
        "carrier_name": request.carrier_name,
        "dock_event_type": request.dock_event_type,
        "signoff_state": request.signoff_state,
        "notes": request.notes,
        "correlation_id": ltl_correlation_id(&headers)
    });
    sqlx::query(
        r#"
        insert into ltl_order_pickup_execution_events (
            id, company_name, order_id, event_type, event_state, appointment_id,
            manifest_id, document_id, reason, timezone, occurred_at, actor_email, metadata
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, now(), $11, $12)
        "#,
    )
    .bind(event_id)
    .bind(company_name)
    .bind(order_id)
    .bind(event_type)
    .bind(event_state)
    .bind(appointment_id)
    .bind(request.manifest_id)
    .bind(document_id)
    .bind(clean_optional(&request.reason))
    .bind(&timezone)
    .bind(&user.email)
    .bind(&metadata)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_pickup_failed"))?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        route,
        ltl_pickup_workflow_audit_event(event_type),
        json!({"status": snapshot.status, "billing_state": snapshot.billing_state}),
        json!({"event_id": event_id, "event_type": event_type, "event_state": event_state, "appointment_id": appointment_id, "tracking_status": tracking_status, "billing_state": billing_state}),
        json!(["pickup_execution", "appointment", "tracking", "documents", "billing_blockers"]),
        json!(["private_notes", "provider_payloads", "customer_billing_data"]),
        metadata,
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_pickup_audit_failed"))?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_pickup_failed"))?;
    Ok(LtlPickupExecutionMutationResponse {
        route,
        order_id,
        event_id,
        event_type: event_type.to_string(),
        event_state: event_state.to_string(),
        appointment_id,
        tracking_status,
        billing_state,
        blockers: Vec::new(),
        audit_state: "recorded",
    })
}

async fn upsert_ltl_pickup_appointment(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    company_name: &str,
    order_id: Uuid,
    event_type: &str,
    linked_appointment_id: Option<Uuid>,
    request: &LtlPickupExecutionRequest,
) -> Result<Option<Uuid>, Response> {
    if !matches!(
        event_type,
        "request" | "confirm" | "reschedule" | "missed" | "appointment_link"
    ) {
        return Ok(linked_appointment_id);
    }
    let status = match event_type {
        "confirm" => "confirmed",
        "missed" => "missed",
        _ => "scheduled",
    };
    if let Some(appointment_id) = linked_appointment_id {
        let affected = sqlx::query(
            r#"
            update ltl_order_appointments
            set status = $4, confirmation_number = coalesce($5, confirmation_number),
                appointment_at = coalesce($6, appointment_at),
                appointment_window_start = coalesce($7, appointment_window_start),
                appointment_window_end = coalesce($8, appointment_window_end),
                contact_name = coalesce($9, contact_name),
                contact_phone = coalesce($10, contact_phone),
                updated_at = now()
            where company_name = $1 and order_id = $2 and id = $3
            "#,
        )
        .bind(company_name)
        .bind(order_id)
        .bind(appointment_id)
        .bind(status)
        .bind(clean_optional(&request.confirmation_number))
        .bind(request.appointment_at)
        .bind(request.appointment_window_start)
        .bind(request.appointment_window_end)
        .bind(clean_optional(&request.contact_name))
        .bind(clean_optional(&request.contact_phone))
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_pickup_appointment_failed",
            )
        })?;
        if affected.rows_affected() == 0 {
            return Err(api_error(
                StatusCode::NOT_FOUND,
                "ltl_appointment_not_found",
            ));
        }
        return Ok(Some(appointment_id));
    }
    let appointment_id = Uuid::new_v4();
    sqlx::query(
        r#"
        insert into ltl_order_appointments (
            id, company_name, order_id, appointment_type, appointment_at,
            appointment_window_start, appointment_window_end, contact_name,
            contact_phone, confirmation_number, status, created_by
        )
        values ($1, $2, $3, 'pickup', $4, $5, $6, $7, $8, $9, $10, $11)
        "#,
    )
    .bind(appointment_id)
    .bind(company_name)
    .bind(order_id)
    .bind(request.appointment_at)
    .bind(request.appointment_window_start)
    .bind(request.appointment_window_end)
    .bind(clean_optional(&request.contact_name))
    .bind(clean_optional(&request.contact_phone))
    .bind(clean_optional(&request.confirmation_number))
    .bind(status)
    .bind(&user.email)
    .execute(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_pickup_appointment_failed",
        )
    })?;
    Ok(Some(appointment_id))
}

async fn record_ltl_pickup_document_link(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    company_name: &str,
    order_id: Uuid,
    event_type: &str,
    request: &LtlPickupExecutionRequest,
) -> Result<Option<Uuid>, Response> {
    if !matches!(event_type, "documents" | "manifest" | "signoff") {
        return Ok(request.document_id);
    }
    let document_type = clean_optional(&request.document_type).unwrap_or_else(|| {
        if event_type == "manifest" {
            "pickup_manifest".to_string()
        } else if event_type == "signoff" {
            "pickup_signoff".to_string()
        } else {
            "pickup_document".to_string()
        }
    });
    let document_id = request.document_id.unwrap_or_else(Uuid::new_v4);
    sqlx::query(
        r#"
        insert into ltl_order_document_links (
            id, company_name, order_id, document_id, document_type, document_state,
            file_name, generated, generated_by, generated_at, export_state
        )
        values ($1, $2, $3, $4, $5, 'linked', $6, false, $7, null, 'not_exported')
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(document_id)
    .bind(&document_type)
    .bind(
        request
            .notes
            .as_ref()
            .map(|_| format!("{document_type}.json")),
    )
    .bind(&user.email)
    .execute(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_pickup_document_failed",
        )
    })?;
    Ok(Some(document_id))
}

async fn record_ltl_pickup_tracking(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    company_name: &str,
    order_id: Uuid,
    event_type: &str,
    request: &LtlPickupExecutionRequest,
    headers: &HeaderMap,
) -> Result<Option<String>, Response> {
    let tracking_event = match event_type {
        "confirm" | "dock_ready" | "reschedule" | "request" | "appointment_link" => {
            Some("pickup_scheduled")
        }
        "signoff" => Some("picked_up"),
        "missed" | "exceptions" | "dock_event" => Some("exception"),
        _ => None,
    };
    let Some(tracking_event) = tracking_event else {
        return Ok(None);
    };
    let tracking_event_id = Uuid::new_v4();
    sqlx::query(
        r#"
        insert into ltl_order_tracking_events (
            id, company_name, order_id, event_type, source, event_at, notes,
            location_name, city, state, correlation_id, actor_user_id, actor_email
        )
        values ($1, $2, $3, $4, 'pickup_execution', now(), $5, null, null, null, $6, $7, $8)
        "#,
    )
    .bind(tracking_event_id)
    .bind(company_name)
    .bind(order_id)
    .bind(tracking_event)
    .bind(clean_optional(&request.notes).or_else(|| clean_optional(&request.reason)))
    .bind(ltl_correlation_id(headers))
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_pickup_tracking_failed",
        )
    })?;
    let tracking_status = ltl_tracking_status_for_event(tracking_event);
    sqlx::query(
        r#"
        update ltl_order_tracking_state
        set tracking_status = $3, last_event_status = $4, last_event_at = now(),
            event_count = event_count + 1, updated_at = now()
        where company_name = $1 and order_id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(tracking_status)
    .bind(tracking_event)
    .execute(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_pickup_tracking_failed",
        )
    })?;
    Ok(Some(tracking_status.to_string()))
}

async fn update_ltl_pickup_order_state(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    company_name: &str,
    order_id: Uuid,
    event_type: &str,
) -> Result<Option<String>, Response> {
    let (status, exception_state, billing_state) = match event_type {
        "missed" | "exceptions" | "dock_event" => ("exception", "blocked", Some("blocked")),
        "signoff" => ("picked_up", "clear", None),
        _ => ("pickup_scheduled", "clear", None),
    };
    sqlx::query(
        r#"
        update ltl_orders
        set status = case
                when status in ('closed', 'canceled', 'delivered') then status
                else $3
            end,
            exception_state = case
                when $4 = 'clear' and exception_state = 'clear' then exception_state
                else $4
            end,
            billing_state = coalesce($5, billing_state),
            updated_at = now(),
            updated_by_user_id = $6,
            updated_by = $7
        where company_name = $1 and id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(status)
    .bind(exception_state)
    .bind(billing_state)
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_pickup_order_update_failed",
        )
    })?;
    Ok(billing_state.map(str::to_string))
}

async fn create_ltl_tracking_event_transaction(
    db: sqlx::PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &LtlTrackingEventRequest,
) -> Result<LtlTrackingEventMutationResponse, Response> {
    let event_type = clean_required(&request.event_type, "ltl_tracking_event_type_required")?;
    if !ltl_tracking_event_type_allowed(&event_type) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_tracking_event_type_invalid",
        ));
    }
    let event_at = request.event_at.unwrap_or_else(Utc::now);
    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_tracking_event_failed",
        )
    })?;
    select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    let event_id = Uuid::new_v4();
    let source = clean_optional(&request.source).unwrap_or_else(|| "operator".to_string());
    let correlation_id =
        clean_optional(&request.correlation_id).unwrap_or_else(|| ltl_correlation_id(&headers));
    sqlx::query(
        r#"
        insert into ltl_order_tracking_events (
            id, company_name, order_id, event_type, source, event_at, notes,
            location_name, city, state, correlation_id, actor_user_id, actor_email
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
        "#,
    )
    .bind(event_id)
    .bind(company_name)
    .bind(order_id)
    .bind(&event_type)
    .bind(&source)
    .bind(event_at)
    .bind(clean_optional(&request.notes))
    .bind(clean_optional(&request.location_name))
    .bind(clean_optional(&request.city))
    .bind(clean_optional(&request.state))
    .bind(&correlation_id)
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut *transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_tracking_event_failed",
        )
    })?;
    let tracking_status = ltl_tracking_status_for_event(&event_type);
    sqlx::query(
        r#"
        update ltl_order_tracking_state
        set tracking_status = $3, last_event_status = $4, last_event_at = $5,
            last_location = $6, event_count = event_count + 1, updated_at = now()
        where company_name = $1 and order_id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(tracking_status)
    .bind(&event_type)
    .bind(event_at)
    .bind(clean_optional(&request.location_name))
    .execute(&mut *transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_tracking_event_failed",
        )
    })?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        "POST /api/ltl/orders/:order_id/tracking-events",
        "tracking_event_created",
        Value::Null,
        json!({"tracking_event_id": event_id, "event_type": event_type, "tracking_status": tracking_status}),
        json!(["tracking_event", "tracking_state"]),
        json!(["precise_coordinates", "raw_provider_payload", "private_notes"]),
        json!({"source": source, "correlation_id": correlation_id}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_tracking_event_audit_failed"))?;
    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_tracking_event_failed",
        )
    })?;
    Ok(LtlTrackingEventMutationResponse {
        tracking_event_id: event_id,
        order_id,
        event_type,
        tracking_status: tracking_status.to_string(),
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/tracking-events",
    })
}

async fn insert_ltl_audit_event(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    headers: &HeaderMap,
    company_name: &str,
    order_id: Uuid,
    route: &'static str,
    operation: &'static str,
    before_snapshot: Value,
    after_snapshot: Value,
    changed_fields: Value,
    redacted_fields: Value,
    metadata: Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into ltl_order_audit_events (
            id, company_name, order_id, route, operation, actor_user_id, actor_email,
            correlation_id, idempotency_key, before_snapshot, after_snapshot,
            changed_fields, redacted_fields, metadata
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(route)
    .bind(operation)
    .bind(user.id)
    .bind(&user.email)
    .bind(ltl_correlation_id(headers))
    .bind(ltl_idempotency_key(headers).ok())
    .bind(before_snapshot)
    .bind(after_snapshot)
    .bind(changed_fields)
    .bind(redacted_fields)
    .bind(metadata)
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

async fn ltl_write_global_audit_event(
    db: &PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    company_name: &str,
    route: &'static str,
    operation: &'static str,
    metadata: Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into ltl_order_audit_events (
            id, company_name, order_id, route, operation, actor_user_id, actor_email,
            correlation_id, idempotency_key, before_snapshot, after_snapshot,
            changed_fields, redacted_fields, metadata
        )
        values ($1, $2, null, $3, $4, $5, $6, $7, $8, null, $9, $10, $11, $12)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(route)
    .bind(operation)
    .bind(user.id)
    .bind(&user.email)
    .bind(ltl_correlation_id(headers))
    .bind(ltl_idempotency_key(headers).ok())
    .bind(json!({"route": route, "operation": operation}))
    .bind(json!(["route", "company_scope"]))
    .bind(json!([
        "provider_payloads",
        "restricted_rates",
        "private_notes",
        "credentials"
    ]))
    .bind(metadata)
    .execute(db)
    .await?;
    Ok(())
}

async fn create_ltl_rate_response(
    db: &PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    company_name: &str,
    request: LtlRateRequest,
) -> Result<LtlRateResponse, Response> {
    let request_id = Uuid::new_v4();
    let expires_at = Utc::now() + Duration::hours(72);
    let (weight_lbs, pallet_count, customer, origin, destination) = if let Some(order_id) =
        request.order_id
    {
        let row = sqlx::query_as::<_, (String, i32, String, String, String)>(
                r#"
                select total_weight_lbs::text, total_pallets, customer_name, origin_name, destination_name
                from ltl_orders
                where company_name = $1 and id = $2
                "#,
            )
            .bind(company_name)
            .bind(order_id)
            .fetch_optional(db)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
        (
            row.0.parse::<f64>().unwrap_or_default(),
            row.1,
            row.2,
            row.3,
            row.4,
        )
    } else if let Some(shipment) = request.shipment.clone() {
        let normalized = normalize_ltl_create_order_request(shipment, company_name)
            .map_err(|code| api_error(StatusCode::BAD_REQUEST, code))?;
        (
            normalized.total_weight_lbs,
            normalized.total_pallets,
            normalized.customer.name,
            normalized.origin.name,
            normalized.destination.name,
        )
    } else {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_rating_input_required",
        ));
    };

    let weight_units = (weight_lbs.ceil() as i64).max(1);
    let pallet_units = i64::from(pallet_count.max(1));
    let base_linehaul = (weight_units * 42).max(12_500);
    let fuel = (base_linehaul / 5).max(2_500);
    let accessorial = (pallet_units * 1_500).max(1_500);
    let option = |carrier: &str, service: &str, transit_days: i32, multiplier: i64| {
        let linehaul = base_linehaul + multiplier;
        let rate_id = format!(
            "rate-{}-{}",
            request_id.simple(),
            carrier.to_ascii_lowercase().replace(' ', "-")
        );
        LtlRateOption {
            carrier: carrier.to_string(),
            service_level: service.to_string(),
            quote_id: format!("quote-{}-{transit_days}", request_id.simple()),
            rate_id,
            customer_total_cents: linehaul + fuel + accessorial + 18_000,
            carrier_cost_cents: linehaul,
            fuel_surcharge_cents: fuel,
            accessorial_total_cents: accessorial,
            transit_days,
            expires_at: expires_at.clone(),
            accessorial_evidence: json!({
                "customer": customer.clone(),
                "origin": origin.clone(),
                "destination": destination.clone(),
                "pallets": pallet_count,
                "weight_lbs": weight_lbs,
                "source": "saber_ltl_tariff"
            }),
        }
    };
    let rates = vec![
        option("Saber LTL Tariff", "Standard LTL", 3, 0),
        option("Saber LTL Priority", "Priority LTL", 2, 9_500),
    ];
    let selected_rate_id = request
        .selected_rate_id
        .clone()
        .filter(|rate| rates.iter().any(|option| option.rate_id == *rate))
        .or_else(|| rates.first().map(|rate| rate.rate_id.clone()));
    let source_responses = json!([
        {
            "source": request.provider.as_deref().unwrap_or("saber_ltl_tariff"),
            "state": "rated",
            "request_id": request_id,
            "redacted": true
        }
    ]);

    if let Some(order_id) = request.order_id {
        let selected = rates
            .iter()
            .find(|rate| Some(&rate.rate_id) == selected_rate_id.as_ref())
            .unwrap_or(&rates[0]);
        let mut transaction = db
            .begin()
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_rating_failed"))?;
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
        sqlx::query(
            r#"
            insert into ltl_order_rating_state (
                id, company_name, order_id, quote_id, rate_id, rate_state, selected_carrier,
                selected_service_level, customer_total_cents, carrier_cost_cents,
                fuel_surcharge_cents, accessorial_total_cents, expires_at, source_responses,
                blockers, updated_at
            )
            values ($1, $2, $3, $4, $5, 'rated', $6, $7, $8, $9, $10, $11, $12, $13::jsonb, '[]'::jsonb, now())
            on conflict (company_name, order_id)
            do update set
                quote_id = excluded.quote_id,
                rate_id = excluded.rate_id,
                rate_state = excluded.rate_state,
                selected_carrier = excluded.selected_carrier,
                selected_service_level = excluded.selected_service_level,
                customer_total_cents = excluded.customer_total_cents,
                carrier_cost_cents = excluded.carrier_cost_cents,
                fuel_surcharge_cents = excluded.fuel_surcharge_cents,
                accessorial_total_cents = excluded.accessorial_total_cents,
                expires_at = excluded.expires_at,
                source_responses = excluded.source_responses,
                blockers = excluded.blockers,
                updated_at = now()
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(&selected.quote_id)
        .bind(&selected.rate_id)
        .bind(&selected.carrier)
        .bind(&selected.service_level)
        .bind(selected.customer_total_cents)
        .bind(selected.carrier_cost_cents)
        .bind(selected.fuel_surcharge_cents)
        .bind(selected.accessorial_total_cents)
        .bind(selected.expires_at)
        .bind(&source_responses)
        .execute(&mut *transaction)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_rating_failed"))?;
        sqlx::query(
            "update ltl_orders set status = case when status = 'draft' then 'rated' else status end, updated_at = now(), updated_by_user_id = $3, updated_by = $4 where company_name = $1 and id = $2",
        )
        .bind(company_name)
        .bind(order_id)
        .bind(user.id)
        .bind(&user.email)
        .execute(&mut *transaction)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_rating_failed"))?;
        sqlx::query(
            r#"
            insert into ltl_order_manual_quotes (
                id, company_name, order_id, carrier_name, service_level, linehaul_cents,
                fuel_cents, accessorial_cents, total_cost_cents, customer_revenue_cents,
                margin_cents, expires_at, transit_days, notes, quote_state, created_by_user_id,
                created_by
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $10 - $9, $11, $12, $13, 'created', $14, $15)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(&selected.carrier)
        .bind(&selected.service_level)
        .bind(selected.carrier_cost_cents)
        .bind(selected.fuel_surcharge_cents)
        .bind(selected.accessorial_total_cents)
        .bind(selected.carrier_cost_cents + selected.fuel_surcharge_cents + selected.accessorial_total_cents)
        .bind(selected.customer_total_cents)
        .bind(selected.expires_at)
        .bind(selected.transit_days)
        .bind(Some("Created from mounted LTL rating API"))
        .bind(user.id)
        .bind(&user.email)
        .execute(&mut *transaction)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_rating_failed"))?;
        insert_ltl_audit_event(
            &mut transaction,
            user,
            headers,
            company_name,
            order_id,
            "POST /api/ltl/orders/rates",
            "ltl_order_rated",
            Value::Null,
            json!({"request_id": request_id, "selected_rate_id": selected.rate_id, "rate_count": rates.len()}),
            json!(["rating_state", "manual_quote"]),
            json!(["provider_payloads", "margin", "private_tariff"]),
            json!({"source": "saber_ltl_tariff", "actor": request.actor.clone()}),
        )
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_rating_audit_failed"))?;
        transaction
            .commit()
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_rating_failed"))?;
    } else {
        ltl_write_global_audit_event(
            db,
            user,
            headers,
            company_name,
            "POST /api/ltl/orders/rates",
            "ltl_shipment_rated",
            json!({"request_id": request_id, "rate_count": rates.len(), "actor": request.actor.clone()}),
        )
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_rating_audit_failed"))?;
    }

    Ok(LtlRateResponse {
        request_id,
        order_id: request.order_id,
        state: "rated",
        rates,
        selected_rate_id,
        expires_at,
        source_responses,
        audit_state: "recorded",
        route: "POST /api/ltl/orders/rates",
    })
}

fn ltl_orders_csv(rows: &[LtlOrderListRow]) -> String {
    let mut csv = String::from(
        "order_id,order_number,customer,shipper,consignee,carrier,status,billing_state,pieces,weight_lbs,updated_at\n",
    );
    for row in rows {
        let values = [
            row.id.to_string(),
            row.order_number.clone(),
            row.customer_name.clone(),
            row.shipper_name.clone(),
            row.consignee_name.clone(),
            row.carrier_name.clone().unwrap_or_default(),
            row.status.clone(),
            row.billing_state.clone(),
            row.total_pieces.to_string(),
            row.total_weight_lbs.clone(),
            row.updated_at.to_rfc3339(),
        ];
        csv.push_str(
            &values
                .into_iter()
                .map(|value| ltl_csv_cell(&value))
                .collect::<Vec<_>>()
                .join(","),
        );
        csv.push('\n');
    }
    csv
}

fn ltl_csv_cell(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn default_ltl_saved_view_scope() -> String {
    "user".to_string()
}

fn default_ltl_saved_view_items() -> Vec<LtlSavedViewResponseItem> {
    [
        (
            "open",
            "Open",
            json!({"status": "rated"}),
            "pickup_asc",
            "open",
        ),
        (
            "needs_pickup",
            "Needs Pickup",
            json!({"status": "tendered"}),
            "pickup_asc",
            "pickup",
        ),
        (
            "in_transit",
            "In Transit",
            json!({"status": "in_transit"}),
            "delivery_eta_asc",
            "tracking",
        ),
        (
            "exceptions",
            "Exceptions",
            json!({"exception": "exception"}),
            "updated_desc",
            "exceptions",
        ),
        (
            "billing_hold",
            "Billing Hold",
            json!({"billing_state": "blocked"}),
            "updated_desc",
            "billing",
        ),
        (
            "claims",
            "Claims",
            json!({"q": "claim"}),
            "updated_desc",
            "claims",
        ),
    ]
    .into_iter()
    .map(
        |(view_id, label, filters, sort, tab)| LtlSavedViewResponseItem {
            view_id: view_id.to_string(),
            label: label.to_string(),
            scope: "system".to_string(),
            filters,
            sort: sort.to_string(),
            columns: vec![
                "order_number".to_string(),
                "customer".to_string(),
                "carrier".to_string(),
                "status".to_string(),
                "billing_state".to_string(),
            ],
            tab: tab.to_string(),
            system: true,
        },
    )
    .collect()
}

async fn fetch_ltl_saved_views(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    query: &LtlSavedViewsQuery,
) -> Result<Vec<LtlSavedViewRecord>, sqlx::Error> {
    let role = clean_optional(&query.role);
    let include_shared = query.include_shared.unwrap_or(true);
    sqlx::query_as::<_, LtlSavedViewRecord>(
        r#"
        select view_id, label, scope, filters, sort, columns, tab
        from ltl_order_saved_views
        where company_name = $1
          and ($2::text is null or role = $2)
          and (user_id = $3 or ($4::boolean and user_id is null))
        order by scope asc, label asc, updated_at desc, view_id asc
        "#,
    )
    .bind(company_name)
    .bind(role.as_deref())
    .bind(user.id)
    .bind(include_shared)
    .fetch_all(db)
    .await
}

async fn fetch_ltl_saved_view_by_id(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    view_id: &str,
) -> Result<Option<LtlSavedViewResponseItem>, sqlx::Error> {
    if let Some(system) = default_ltl_saved_view_items()
        .into_iter()
        .find(|view| view.view_id == view_id.trim())
    {
        return Ok(Some(system));
    }
    let row = sqlx::query_as::<_, LtlSavedViewRecord>(
        r#"
        select view_id, label, scope, filters, sort, columns, tab
        from ltl_order_saved_views
        where company_name = $1 and view_id = $2 and (user_id = $3 or user_id is null)
        order by user_id nulls last
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(view_id.trim())
    .bind(user.id)
    .fetch_optional(db)
    .await?;
    Ok(row.map(LtlSavedViewResponseItem::from))
}

async fn upsert_ltl_saved_view_record(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    payload: LtlSavedViewMutationRequest,
) -> Result<LtlSavedViewResponseItem, &'static str> {
    let view_id = clean_ltl_filter(Some(payload.view_id)).ok_or("ltl_saved_view_required")?;
    let label = clean_ltl_filter(Some(payload.label)).ok_or("ltl_saved_view_required")?;
    let scope = payload.scope.trim().to_ascii_lowercase();
    if !matches!(scope.as_str(), "user" | "company") {
        return Err("ltl_saved_view_scope_invalid");
    }
    if !ltl_saved_view_filters_valid(&payload.filters) {
        return Err("ltl_saved_view_filter_invalid");
    }
    let sort = payload
        .sort
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("updated_desc")
        .to_string();
    let columns = serde_json::to_value(
        payload
            .columns
            .iter()
            .map(|column| column.trim())
            .filter(|column| !column.is_empty())
            .take(24)
            .map(ToOwned::to_owned)
            .collect::<Vec<_>>(),
    )
    .unwrap_or_else(|_| json!([]));
    let tab = payload
        .tab
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("orders")
        .to_string();
    let user_id = (scope == "user").then_some(user.id);
    let owner_key = user_id
        .map(|id| id.to_string())
        .unwrap_or_else(|| "company".to_string());
    let row = sqlx::query_as::<_, LtlSavedViewRecord>(
        r#"
        insert into ltl_order_saved_views (
            id, company_name, user_id, owner_key, view_id, role, label, scope, filters, sort,
            columns, tab, created_by, updated_by, created_at, updated_at
        )
        values ($1, $2, $3, $4, $5, 'operator', $6, $7, $8::jsonb, $9, $10::jsonb, $11, $12, $12, now(), now())
        on conflict (company_name, owner_key, view_id)
        do update set label = excluded.label, scope = excluded.scope, filters = excluded.filters,
            sort = excluded.sort, columns = excluded.columns, tab = excluded.tab,
            updated_by = excluded.updated_by, updated_at = now()
        returning view_id, label, scope, filters, sort, columns, tab
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(user_id)
    .bind(owner_key)
    .bind(&view_id)
    .bind(label)
    .bind(scope)
    .bind(payload.filters)
    .bind(sort)
    .bind(columns)
    .bind(tab)
    .bind(user.id)
    .fetch_one(db)
    .await
    .map_err(|_| "ltl_saved_view_write_failed")?;
    let view = LtlSavedViewResponseItem::from(row);
    ltl_write_global_audit_event(
        db,
        user,
        headers,
        company_name,
        "PUT /api/ltl/orders/saved-views",
        "ltl_saved_view_upserted",
        json!({"view_id": view.view_id, "scope": view.scope, "tab": view.tab}),
    )
    .await
    .map_err(|_| "ltl_saved_view_audit_failed")?;
    Ok(view)
}

async fn delete_ltl_saved_view_record(
    db: &PgPool,
    company_name: &str,
    user: &AuthUser,
    headers: &HeaderMap,
    view_id: &str,
) -> Result<Option<LtlSavedViewDeleteResponse>, sqlx::Error> {
    let before = fetch_ltl_saved_view_by_id(db, company_name, user, view_id).await?;
    let Some(before) = before else {
        return Ok(None);
    };
    if before.system || (before.scope == "company" && !can_admin_ltl_orders(user)) {
        return Ok(None);
    }
    let user_id = (before.scope == "user").then_some(user.id);
    let deleted = sqlx::query(
        r#"
        delete from ltl_order_saved_views
        where company_name = $1 and view_id = $2
          and (($3::uuid is not null and user_id = $3) or ($3::uuid is null and user_id is null))
        "#,
    )
    .bind(company_name)
    .bind(view_id.trim())
    .bind(user_id)
    .execute(db)
    .await?
    .rows_affected()
        > 0;
    ltl_write_global_audit_event(
        db,
        user,
        headers,
        company_name,
        "DELETE /api/ltl/orders/saved-views/:view_id",
        "ltl_saved_view_deleted",
        json!({"view_id": view_id.trim(), "deleted": deleted}),
    )
    .await?;
    Ok(Some(LtlSavedViewDeleteResponse {
        route: "DELETE /api/ltl/orders/saved-views/:view_id",
        view_id: view_id.trim().to_string(),
        deleted,
    }))
}

fn ltl_saved_view_filters_valid(filters: &Value) -> bool {
    filters.as_object().is_some_and(|object| {
        object.keys().all(|key| {
            matches!(
                key.as_str(),
                "q" | "order"
                    | "load"
                    | "customer"
                    | "shipper"
                    | "consignee"
                    | "carrier"
                    | "pro"
                    | "bol"
                    | "po"
                    | "date"
                    | "status"
                    | "exception"
                    | "billing_state"
                    | "sort"
            )
        })
    })
}

impl From<LtlSavedViewRecord> for LtlSavedViewResponseItem {
    fn from(record: LtlSavedViewRecord) -> Self {
        let columns = record
            .columns
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        Self {
            view_id: record.view_id,
            label: record.label,
            scope: record.scope,
            filters: record.filters,
            sort: record.sort,
            columns,
            tab: record.tab,
            system: false,
        }
    }
}

async fn cancel_ltl_order_transaction(
    db: PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &LtlCancellationApiRequest,
) -> Result<LtlCancellationApiResponse, Response> {
    let reason_code = clean_ltl_filter(Some(request.reason_code.clone()))
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_cancellation_reason_required"))?;
    let reason_note = clean_optional(&request.reason_note)
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_cancellation_reason_required"))?;
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_cancellation_failed"))?;
    let before = select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    if matches!(before.status.as_str(), "closed" | "canceled") {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_cancellation_terminal_state",
        ));
    }
    let stage = ltl_cancellation_stage_for_status(&before.status)
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_cancellation_status_invalid"))?;
    let carrier = clean_optional(&request.carrier);
    let tender_id = clean_optional(&request.tender_id);
    let pickup_confirmation = clean_optional(&request.pickup_confirmation);
    let disposition = clean_optional(&request.disposition_evidence);
    if ltl_cancellation_stage_requires_carrier(stage) && carrier.is_none() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_cancellation_carrier_required",
        ));
    }
    if ltl_cancellation_stage_requires_tender(stage) && tender_id.is_none() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_cancellation_tender_required",
        ));
    }
    if ltl_cancellation_stage_requires_pickup_confirmation(stage) && pickup_confirmation.is_none() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_cancellation_pickup_confirmation_required",
        ));
    }
    if stage == "after_pickup" && !request.return_required && disposition.is_none() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_cancellation_return_required",
        ));
    }
    sqlx::query(
        r#"
        update ltl_orders
        set status = 'canceled', billing_state = 'blocked', exception_state = 'resolved',
            updated_at = now(), updated_by_user_id = $3, updated_by = $4
        where company_name = $1 and id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_cancellation_failed"))?;
    sqlx::query(
        "update ltl_order_tender_state set tender_state = 'canceled', blockers = $3::jsonb, updated_at = now() where company_name = $1 and order_id = $2",
    )
    .bind(company_name)
    .bind(order_id)
    .bind(json!([{"reason_code": reason_code, "tender_id": tender_id}]))
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_cancellation_failed"))?;
    sqlx::query(
        "update ltl_order_appointments set status = 'canceled', updated_at = now() where company_name = $1 and order_id = $2 and status in ('requested','scheduled','confirmed')",
    )
    .bind(company_name)
    .bind(order_id)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_cancellation_failed"))?;
    sqlx::query(
        r#"
        insert into ltl_order_lifecycle_state (
            id, company_name, order_id, current_status, previous_status, reason_code,
            reason_note, actor_user_id, actor_email, correlation_id, idempotency_key
        )
        values ($1, $2, $3, 'canceled', $4, $5, $6, $7, $8, $9, $10)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(&before.status)
    .bind(&reason_code)
    .bind(&reason_note)
    .bind(user.id)
    .bind(&user.email)
    .bind(ltl_correlation_id(&headers))
    .bind(ltl_idempotency_key(&headers).ok())
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_cancellation_failed"))?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        "POST /api/ltl/orders/:order_id/cancel",
        "ltl_order_canceled",
        json!({"status": before.status, "billing_state": before.billing_state}),
        json!({"status": "canceled", "stage": stage, "reason_code": reason_code, "carrier": carrier, "tender_id": tender_id, "pickup_confirmation": pickup_confirmation, "return_required": request.return_required, "disposition_evidence": disposition}),
        json!(["order_status", "tender_state", "appointment_state", "billing_state"]),
        json!(["provider_payloads", "private_notes", "restricted_disposition"]),
        json!({"actor": request.actor, "carrier_notification_state": ltl_cancellation_notification_state_for_stage(stage)}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_cancellation_audit_failed"))?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_cancellation_failed"))?;
    Ok(LtlCancellationApiResponse {
        order_id,
        previous_status: before.status,
        status: "canceled",
        stage,
        carrier_notification_state: ltl_cancellation_notification_state_for_stage(stage),
        tender_id,
        pickup_confirmation,
        return_required: request.return_required,
        billing_state: "blocked",
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/cancel",
    })
}

async fn create_ltl_billing_handoff_transaction(
    db: PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &LtlBillingHandoffRequest,
) -> Result<LtlBillingHandoffResponse, Response> {
    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_billing_handoff_failed",
        )
    })?;
    let snapshot =
        select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
            .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    if !matches!(
        snapshot.status.as_str(),
        "delivered" | "billing_ready" | "billed" | "closed"
    ) {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_billing_handoff_status_not_billable",
        ));
    }
    let mut blockers = ltl_billing_readiness_blockers(&snapshot);
    let customer_billing_rows =
        fetch_ltl_billing_controls_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| {
                api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ltl_customer_billing_controls_query_failed",
                )
            })?;
    blockers.extend(ltl_customer_billing_handoff_blockers_from_rows(
        &customer_billing_rows,
    ));
    let pod_osd_rows =
        fetch_ltl_pod_osd_controls_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| {
                api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ltl_pod_osd_query_failed",
                )
            })?;
    blockers.extend(ltl_pod_osd_handoff_blockers_from_rows(&pod_osd_rows));
    let reweigh_reclass_rows =
        fetch_ltl_reweigh_reclass_controls_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| {
                api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ltl_reweigh_reclass_query_failed",
                )
            })?;
    blockers.extend(ltl_reweigh_reclass_handoff_blockers_from_rows(
        &reweigh_reclass_rows,
    ));
    let carrier_invoice_rows = fetch_ltl_carrier_invoice_audit_controls_for_update(
        &mut transaction,
        company_name,
        order_id,
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_carrier_invoice_audit_query_failed",
        )
    })?;
    blockers.extend(ltl_carrier_invoice_handoff_blockers_from_rows(
        &carrier_invoice_rows,
    ));
    let overcharge_rows =
        fetch_ltl_overcharge_dispute_controls_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| {
                api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ltl_overcharge_dispute_query_failed",
                )
            })?;
    blockers.extend(ltl_overcharge_handoff_blockers_from_rows(&overcharge_rows));
    let customer_rebill_rows =
        fetch_ltl_customer_rebill_controls_for_update(&mut transaction, company_name, order_id)
            .await
            .map_err(|_| {
                api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ltl_customer_rebill_query_failed",
                )
            })?;
    blockers.extend(ltl_customer_rebill_handoff_blockers_from_rows(
        &customer_rebill_rows,
    ));
    blockers.sort();
    blockers.dedup();
    let override_reason = clean_optional(&request.override_reason);
    let override_applied = !blockers.is_empty() && override_reason.is_some();
    if !blockers.is_empty() && !override_applied {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_billing_handoff_blocked",
        ));
    }
    let handoff_id = format!("ltl-bill-{}", Uuid::new_v4().simple());
    let accounting_correlation_id = clean_optional(&request.accounting_correlation_id)
        .unwrap_or_else(|| format!("acct-{}", Uuid::new_v4().simple()));
    sqlx::query(
        r#"
        insert into ltl_order_billing_state (
            id, company_name, order_id, billing_state, readiness_blockers, handoff_id,
            carrier_invoice_state, updated_at
        )
        values ($1, $2, $3, 'handed_off', $4::jsonb, $5, 'not_received', now())
        on conflict (company_name, order_id)
        do update set billing_state = 'handed_off', readiness_blockers = excluded.readiness_blockers,
            handoff_id = excluded.handoff_id, updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(json!(blockers))
    .bind(&handoff_id)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_billing_handoff_failed"))?;
    sqlx::query(
        "update ltl_orders set billing_state = 'handed_off', updated_at = now(), updated_by_user_id = $3, updated_by = $4 where company_name = $1 and id = $2",
    )
    .bind(company_name)
    .bind(order_id)
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_billing_handoff_failed"))?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        "POST /api/ltl/orders/:order_id/billing-handoff",
        "ltl_billing_handoff_recorded",
        json!({"billing_state": snapshot.billing_state}),
        json!({"billing_state": "handed_off", "handoff_id": handoff_id, "blockers": blockers, "override_reason": override_reason, "accounting_correlation_id": accounting_correlation_id}),
        json!(["billing_state", "handoff_id", "blockers"]),
        json!(["margin", "cost", "private_notes", "provider_payloads"]),
        json!({"actor": request.actor, "override_applied": override_applied}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_billing_handoff_audit_failed"))?;
    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_billing_handoff_failed",
        )
    })?;
    Ok(LtlBillingHandoffResponse {
        order_id,
        handoff_id,
        billing_state: "handed_off",
        blockers,
        override_applied,
        accounting_correlation_id: Some(accounting_correlation_id),
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/billing-handoff",
    })
}

async fn fetch_ltl_claims(
    db: &PgPool,
    company_name: &str,
    order_id: Uuid,
) -> Result<Vec<LtlClaimStateRecord>, sqlx::Error> {
    sqlx::query_as::<_, LtlClaimStateRecord>(
        r#"
        select id, claim_id, claim_state, osd_state, reweigh_reclass_state,
            delivery_receipt_state, evidence_document_ids, deadline_at, updated_at
        from ltl_order_claims_state
        where company_name = $1 and order_id = $2
        order by updated_at desc, id desc
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_all(db)
    .await
}

async fn create_ltl_claim_transaction(
    db: PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &LtlClaimRequest,
) -> Result<LtlClaimMutationResponse, Response> {
    let claim_type = ltl_normalize_claim_type(&request.claim_type)?;
    let status = ltl_normalize_claim_status(request.status.as_deref().unwrap_or("submitted"))?;
    if request.deadline_at.is_none() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_claim_deadline_required",
        ));
    }
    if request.document_ids.is_empty()
        && matches!(
            claim_type.as_str(),
            "damage" | "shortage" | "loss" | "refusal"
        )
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_claim_document_required",
        ));
    }
    let claim_id = format!("claim-{}", Uuid::new_v4().simple());
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_claim_failed"))?;
    select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    sqlx::query(
        r#"
        insert into ltl_order_claims_state (
            id, company_name, order_id, claim_id, claim_state, osd_state, reweigh_reclass_state,
            delivery_receipt_state, evidence_document_ids, deadline_at, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, 'none', $7, $8, $9, now())
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(&claim_id)
    .bind(&status)
    .bind(&claim_type)
    .bind(
        clean_optional(&request.delivery_receipt_id)
            .unwrap_or_else(|| "pending_review".to_string()),
    )
    .bind(&request.document_ids)
    .bind(request.deadline_at)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_claim_failed"))?;
    sqlx::query(
        "update ltl_orders set billing_state = 'blocked', exception_state = case when exception_state = 'clear' then 'watch' else exception_state end, updated_at = now() where company_name = $1 and id = $2",
    )
    .bind(company_name)
    .bind(order_id)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_claim_failed"))?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        "POST /api/ltl/orders/:order_id/claims",
        "ltl_claim_created",
        Value::Null,
        json!({"claim_id": claim_id, "claim_type": claim_type, "status": status, "document_count": request.document_ids.len(), "deadline_at": request.deadline_at, "settlement_cents": request.settlement_cents}),
        json!(["claim", "billing_blocker"]),
        json!(["claim_internals", "photos", "settlement_strategy", "private_notes"]),
        json!({"actor": request.actor, "notes_present": request.notes.as_ref().is_some_and(|value| !value.trim().is_empty())}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_claim_audit_failed"))?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_claim_failed"))?;
    Ok(LtlClaimMutationResponse {
        order_id,
        claim_id,
        status,
        billing_state: "blocked",
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/claims",
    })
}

async fn update_ltl_claim_transaction(
    db: PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    claim_id: &str,
    request: &LtlClaimRequest,
) -> Result<LtlClaimMutationResponse, Response> {
    let status = ltl_normalize_claim_status(request.status.as_deref().unwrap_or("in_review"))?;
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_claim_failed"))?;
    select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    let updated = sqlx::query(
        "update ltl_order_claims_state set claim_state = $4, deadline_at = coalesce($5, deadline_at), updated_at = now() where company_name = $1 and order_id = $2 and claim_id = $3",
    )
    .bind(company_name)
    .bind(order_id)
    .bind(claim_id)
    .bind(&status)
    .bind(request.deadline_at)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_claim_failed"))?;
    if updated.rows_affected() == 0 {
        return Err(api_error(StatusCode::NOT_FOUND, "ltl_claim_not_found"));
    }
    let billing_state = if matches!(status.as_str(), "closed" | "denied" | "approved") {
        "not_ready"
    } else {
        "blocked"
    };
    sqlx::query("update ltl_orders set billing_state = $3, updated_at = now() where company_name = $1 and id = $2")
        .bind(company_name)
        .bind(order_id)
        .bind(billing_state)
        .execute(&mut *transaction)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_claim_failed"))?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        "PATCH /api/ltl/orders/:order_id/claims/:claim_id",
        "ltl_claim_updated",
        Value::Null,
        json!({"claim_id": claim_id, "status": status, "billing_state": billing_state}),
        json!(["claim_state", "billing_state"]),
        json!(["claim_internals", "settlement_strategy", "private_notes"]),
        json!({"actor": request.actor}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_claim_audit_failed"))?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_claim_failed"))?;
    Ok(LtlClaimMutationResponse {
        order_id,
        claim_id: claim_id.to_string(),
        status,
        billing_state,
        audit_state: "recorded",
        route: "PATCH /api/ltl/orders/:order_id/claims/:claim_id",
    })
}

async fn attach_ltl_claim_document_transaction(
    db: PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    claim_id: &str,
    request: &LtlClaimDocumentRequest,
) -> Result<LtlClaimMutationResponse, Response> {
    let mut transaction = db.begin().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_claim_document_failed",
        )
    })?;
    select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    let updated = sqlx::query(
        "update ltl_order_claims_state set evidence_document_ids = array_append(evidence_document_ids, $4), updated_at = now() where company_name = $1 and order_id = $2 and claim_id = $3",
    )
    .bind(company_name)
    .bind(order_id)
    .bind(claim_id)
    .bind(request.document_id)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_claim_document_failed"))?;
    if updated.rows_affected() == 0 {
        return Err(api_error(StatusCode::NOT_FOUND, "ltl_claim_not_found"));
    }
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        "POST /api/ltl/orders/:order_id/claims/:claim_id/documents",
        "ltl_claim_document_attached",
        Value::Null,
        json!({"claim_id": claim_id, "document_id": request.document_id, "document_type": request.document_type, "file_name_present": request.file_name.as_ref().is_some_and(|value| !value.trim().is_empty()), "evidence_type": request.evidence_type}),
        json!(["claim_document"]),
        json!(["unsafe_attachment_payload", "photos", "private_notes"]),
        json!({}),
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_claim_audit_failed"))?;
    transaction.commit().await.map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_claim_document_failed",
        )
    })?;
    Ok(LtlClaimMutationResponse {
        order_id,
        claim_id: claim_id.to_string(),
        status: "evidence_attached".to_string(),
        billing_state: "blocked",
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/claims/:claim_id/documents",
    })
}

async fn fetch_ltl_exceptions(
    db: &PgPool,
    company_name: &str,
    order_id: Uuid,
) -> Result<Vec<LtlExceptionResponseItem>, sqlx::Error> {
    let rows = sqlx::query_as::<_, LtlExceptionEventRecord>(
        r#"
        select id, notes, event_at, actor_email, created_at
        from ltl_order_tracking_events
        where company_name = $1 and order_id = $2 and event_type = 'exception'
        order by event_at desc, created_at desc
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_all(db)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let payload = row
                .notes
                .as_deref()
                .and_then(|notes| serde_json::from_str::<Value>(notes).ok())
                .unwrap_or_else(|| json!({}));
            LtlExceptionResponseItem {
                exception_id: row.id,
                exception_type: payload
                    .get("exception_type")
                    .and_then(Value::as_str)
                    .unwrap_or("general")
                    .to_string(),
                owner: payload
                    .get("owner")
                    .and_then(Value::as_str)
                    .unwrap_or("unassigned")
                    .to_string(),
                reason: payload
                    .get("reason")
                    .and_then(Value::as_str)
                    .unwrap_or("No reason recorded")
                    .to_string(),
                severity: payload
                    .get("severity")
                    .and_then(Value::as_str)
                    .unwrap_or("normal")
                    .to_string(),
                due_at: payload
                    .get("due_at")
                    .and_then(Value::as_str)
                    .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
                    .map(|value| value.with_timezone(&Utc)),
                state: payload
                    .get("state")
                    .and_then(Value::as_str)
                    .unwrap_or("open")
                    .to_string(),
                customer_visible: payload
                    .get("customer_visible")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                event_at: row.event_at,
                actor_email: row.actor_email,
            }
        })
        .collect())
}

async fn create_ltl_exception_transaction(
    db: PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    request: &LtlExceptionRequest,
) -> Result<LtlExceptionMutationResponse, Response> {
    let exception_type = ltl_normalize_exception_type(&request.exception_type)?;
    let owner = clean_ltl_filter(Some(request.owner.clone()))
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_exception_owner_required"))?;
    let reason = clean_ltl_filter(Some(request.reason.clone()))
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_exception_reason_required"))?;
    let severity = request
        .severity
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("normal")
        .to_ascii_lowercase();
    if !matches!(severity.as_str(), "low" | "normal" | "high" | "critical") {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_exception_severity_invalid",
        ));
    }
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_exception_failed"))?;
    select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    let exception_id = Uuid::new_v4();
    let payload = json!({
        "exception_type": exception_type.clone(),
        "owner": owner.clone(),
        "reason": reason.clone(),
        "severity": severity.clone(),
        "due_at": request.due_at,
        "state": "open",
        "customer_visible": request.customer_visible,
        "actor": request.actor,
    });
    sqlx::query(
        r#"
        insert into ltl_order_tracking_events (
            id, company_name, order_id, event_type, source, event_at, notes,
            correlation_id, actor_user_id, actor_email
        )
        values ($1, $2, $3, 'exception', 'operator', now(), $4, $5, $6, $7)
        "#,
    )
    .bind(exception_id)
    .bind(company_name)
    .bind(order_id)
    .bind(payload.to_string())
    .bind(ltl_correlation_id(&headers))
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_exception_failed"))?;
    let billing_state = if exception_type == "billing" {
        "blocked"
    } else {
        "not_ready"
    };
    sqlx::query(
        "update ltl_orders set exception_state = 'exception', billing_state = case when $3 = 'blocked' then 'blocked' else billing_state end, updated_at = now() where company_name = $1 and id = $2",
    )
    .bind(company_name)
    .bind(order_id)
    .bind(billing_state)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_exception_failed"))?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        "POST /api/ltl/orders/:order_id/exceptions",
        "ltl_exception_created",
        Value::Null,
        json!({"exception_id": exception_id, "exception": payload}),
        json!(["exception", "tracking_event", "billing_state"]),
        json!([
            "provider_payloads",
            "private_notes",
            "customer_restricted_reason"
        ]),
        json!({}),
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_exception_audit_failed",
        )
    })?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_exception_failed"))?;
    Ok(LtlExceptionMutationResponse {
        order_id,
        exception_id,
        state: "open".to_string(),
        billing_state,
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/exceptions",
    })
}

async fn update_ltl_exception_state_transaction(
    db: PgPool,
    user: AuthUser,
    headers: HeaderMap,
    order_id: Uuid,
    company_name: &str,
    exception_id: Uuid,
    state: &'static str,
    patch: Value,
) -> Result<LtlExceptionMutationResponse, Response> {
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_exception_failed"))?;
    select_ltl_execution_snapshot_for_update(&mut transaction, company_name, order_id)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;
    let before = sqlx::query_as::<_, (Option<String>,)>(
        "select notes from ltl_order_tracking_events where company_name = $1 and order_id = $2 and id = $3 and event_type = 'exception'",
    )
    .bind(company_name)
    .bind(order_id)
    .bind(exception_id)
    .fetch_optional(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_exception_failed"))?
    .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "ltl_exception_not_found"))?;
    let mut payload = before
        .0
        .as_deref()
        .and_then(|notes| serde_json::from_str::<Value>(notes).ok())
        .unwrap_or_else(|| json!({}));
    payload["state"] = json!(state);
    if let Some(object) = patch.as_object() {
        for (key, value) in object {
            if !value.is_null() {
                payload[key] = value.clone();
            }
        }
    }
    sqlx::query(
        "update ltl_order_tracking_events set notes = $4 where company_name = $1 and order_id = $2 and id = $3",
    )
    .bind(company_name)
    .bind(order_id)
    .bind(exception_id)
    .bind(payload.to_string())
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_exception_failed"))?;
    let exception_state = if state == "resolved" {
        "resolved"
    } else {
        "blocked"
    };
    let billing_state = if state == "resolved" {
        "not_ready"
    } else {
        "blocked"
    };
    sqlx::query(
        "update ltl_orders set exception_state = $3, billing_state = case when $4 = 'blocked' then 'blocked' else billing_state end, updated_at = now() where company_name = $1 and id = $2",
    )
    .bind(company_name)
    .bind(order_id)
    .bind(exception_state)
    .bind(billing_state)
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_exception_failed"))?;
    insert_ltl_audit_event(
        &mut transaction,
        &user,
        &headers,
        company_name,
        order_id,
        if state == "resolved" {
            "POST /api/ltl/orders/:order_id/exceptions/:exception_id/resolution"
        } else {
            "POST /api/ltl/orders/:order_id/exceptions/:exception_id/escalations"
        },
        if state == "resolved" {
            "ltl_exception_resolved"
        } else {
            "ltl_exception_escalated"
        },
        Value::Null,
        json!({"exception_id": exception_id, "state": state, "payload": payload}),
        json!(["exception_state", "billing_state"]),
        json!([
            "provider_payloads",
            "private_notes",
            "customer_restricted_reason"
        ]),
        json!({}),
    )
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_exception_audit_failed",
        )
    })?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_exception_failed"))?;
    Ok(LtlExceptionMutationResponse {
        order_id,
        exception_id,
        state: state.to_string(),
        billing_state,
        audit_state: "recorded",
        route: if state == "resolved" {
            "POST /api/ltl/orders/:order_id/exceptions/:exception_id/resolution"
        } else {
            "POST /api/ltl/orders/:order_id/exceptions/:exception_id/escalations"
        },
    })
}

async fn apply_ltl_bulk_action_transaction(
    db: &PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    company_name: &str,
    route: &'static str,
    request: LtlBulkActionApiRequest,
    output_only: bool,
) -> Result<LtlBulkActionApiResponse, Response> {
    let action = ltl_normalize_bulk_action(&request.action)?;
    if request.order_ids.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_bulk_order_required",
        ));
    }
    if action == "assign_owner" && clean_optional(&request.owner).is_none() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_bulk_owner_required",
        ));
    }
    if action == "update_status" {
        let status = clean_optional(&request.status)
            .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_bulk_status_required"))?;
        if !matches!(
            status.as_str(),
            "rated"
                | "carrier_selected"
                | "tendered"
                | "pickup_scheduled"
                | "picked_up"
                | "in_transit"
                | "delivered"
                | "billing_ready"
                | "closed"
                | "canceled"
        ) {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "ltl_bulk_status_invalid",
            ));
        }
    }
    let preview = request.preview || (!request.confirmed && !output_only);
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_bulk_failed"))?;
    let mut results = Vec::new();
    for order_id in &request.order_ids {
        let exists = sqlx::query_as::<_, (String,)>(
            "select status from ltl_orders where company_name = $1 and id = $2 for update",
        )
        .bind(company_name)
        .bind(order_id)
        .fetch_optional(&mut *transaction)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_bulk_failed"))?;
        if exists.is_none() {
            results.push(LtlBulkActionApiResult {
                order_id: *order_id,
                state: "failed",
                reason: Some("not_found".to_string()),
            });
            continue;
        }
        if !preview && !output_only {
            if action == "update_status" {
                sqlx::query("update ltl_orders set status = $3, updated_at = now(), updated_by_user_id = $4, updated_by = $5 where company_name = $1 and id = $2")
                    .bind(company_name)
                    .bind(order_id)
                    .bind(request.status.as_deref().unwrap_or("in_transit"))
                    .bind(user.id)
                    .bind(&user.email)
                    .execute(&mut *transaction)
                    .await
                    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_bulk_failed"))?;
            } else if action == "archive" {
                sqlx::query("update ltl_orders set status = 'closed', updated_at = now(), updated_by_user_id = $3, updated_by = $4 where company_name = $1 and id = $2 and status not in ('closed','canceled')")
                    .bind(company_name)
                    .bind(order_id)
                    .bind(user.id)
                    .bind(&user.email)
                    .execute(&mut *transaction)
                    .await
                    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_bulk_failed"))?;
            }
        }
        results.push(LtlBulkActionApiResult {
            order_id: *order_id,
            state: if preview { "affected" } else { "succeeded" },
            reason: None,
        });
    }
    let succeeded = results
        .iter()
        .filter(|result| matches!(result.state, "affected" | "succeeded"))
        .count();
    let failed = results.len().saturating_sub(succeeded);
    insert_ltl_bulk_audit_event(
        &mut transaction,
        user,
        headers,
        company_name,
        route,
        &action,
        preview,
        request.confirmed,
        succeeded,
        failed,
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_bulk_audit_failed"))?;
    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_bulk_failed"))?;
    Ok(LtlBulkActionApiResponse {
        route,
        action,
        preview,
        confirmed: request.confirmed,
        total: results.len(),
        succeeded,
        failed,
        state: if failed == 0 {
            if preview {
                "preview_ready"
            } else {
                "success"
            }
        } else if succeeded == 0 {
            "failed"
        } else {
            "partial_failure"
        },
        results,
        audit_state: "recorded",
    })
}

async fn insert_ltl_bulk_audit_event(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    headers: &HeaderMap,
    company_name: &str,
    route: &'static str,
    action: &str,
    preview: bool,
    confirmed: bool,
    succeeded: usize,
    failed: usize,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into ltl_order_audit_events (
            id, company_name, order_id, route, operation, actor_user_id, actor_email,
            correlation_id, idempotency_key, before_snapshot, after_snapshot, changed_fields,
            redacted_fields, metadata
        )
        values ($1, $2, null, $3, 'ltl_bulk_action_recorded', $4, $5, $6, $7, null, $8, $9, $10, $11)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(route)
    .bind(user.id)
    .bind(&user.email)
    .bind(ltl_correlation_id(headers))
    .bind(ltl_idempotency_key(headers).ok())
    .bind(json!({"action": action, "preview": preview, "confirmed": confirmed, "succeeded": succeeded, "failed": failed}))
    .bind(json!(["bulk_action", "selected_orders"]))
    .bind(json!(["provider_payloads", "private_notes", "restricted_rates"]))
    .bind(json!({"partial_failure": failed > 0}))
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

async fn ltl_production_acceptance_response(
    db: &PgPool,
    company_name: &str,
) -> Result<LtlProductionAcceptanceResponse, sqlx::Error> {
    let counts = sqlx::query_as::<_, (i64, i64, i64, i64, i64)>(
        r#"
        select
            (select count(*) from ltl_orders where company_name = $1) as orders,
            (select count(*) from ltl_order_rating_state where company_name = $1 and rate_state in ('rated', 'manual_override')) as ratings,
            (select count(*) from ltl_order_claims_state where company_name = $1 and claim_state <> 'none') as claims,
            (select count(*) from ltl_order_tracking_events where company_name = $1 and event_type = 'exception') as exceptions,
            (select count(*) from ltl_order_audit_events where company_name = $1 and route like '%/api/ltl%') as audit_events
        "#,
    )
    .bind(company_name)
    .fetch_one(db)
    .await?;
    let demo_rows = sqlx::query_as::<_, (i64,)>(
        "select count(*) from ltl_orders where company_name = $1 and (lower(order_number) like '%demo%' or lower(customer_name) like '%demo%')",
    )
    .bind(company_name)
    .fetch_one(db)
    .await?
    .0;
    let mut blockers = Vec::new();
    if counts.0 == 0 {
        blockers.push("missing_ltl_orders_evidence".to_string());
    }
    if counts.1 == 0 {
        blockers.push("missing_rating_evidence".to_string());
    }
    if counts.2 == 0 {
        blockers.push("missing_claims_evidence".to_string());
    }
    if counts.3 == 0 {
        blockers.push("missing_exception_evidence".to_string());
    }
    if counts.4 == 0 {
        blockers.push("missing_audit_evidence".to_string());
    }
    if demo_rows > 0 {
        blockers.push("demo_data_leakage".to_string());
    }
    Ok(LtlProductionAcceptanceResponse {
        route: "GET /api/ltl/orders/production-acceptance",
        state: if blockers.is_empty() {
            "passed"
        } else {
            "blocked"
        },
        blockers,
        evidence: json!({
            "orders": counts.0,
            "ratings": counts.1,
            "claims": counts.2,
            "exceptions": counts.3,
            "audit_events": counts.4,
            "demo_rows": demo_rows,
            "routes_mounted": [
                "POST /api/ltl/orders/rates",
                "POST /api/ltl/orders/:order_id/cancel",
                "POST /api/ltl/orders/:order_id/billing-handoff",
                "GET/POST/PATCH /api/ltl/orders/:order_id/claims",
                "GET/POST /api/ltl/orders/:order_id/exceptions",
                "GET /api/ltl/orders/export",
                "GET/PUT/DELETE /api/ltl/orders/saved-views",
                "POST /api/ltl/orders/bulk",
                "POST /api/ltl/orders/bulk/export",
                "POST /api/ltl/orders/bulk/print"
            ]
        }),
    })
}

async fn create_ltl_replay_run_transaction(
    db: &sqlx::PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    order_id: Uuid,
    request: &NormalizedLtlReplayRequest,
) -> Result<LtlReplayResponse, Response> {
    let mut transaction = db
        .begin()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_replay_failed"))?;

    let order = select_ltl_replay_order(&mut transaction, &request.company_name, order_id)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_replay_order_lookup_failed",
            )
        })?
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "not_found"))?;

    let duplicate_key = ltl_replay_duplicate_key(order.id, request);
    let replay_run_id = Uuid::new_v4();
    let replay_correlation_id = ltl_replay_correlation_id(headers, replay_run_id);
    let result_state = ltl_replay_result_state(request);
    let partial_failure_recovery = !request.dry_run
        && matches!(
            request.operation.as_str(),
            "provider_callback" | "tracking_update" | "audit_write"
        );

    let inserted = sqlx::query(
        r#"
        insert into ltl_order_replay_log (
            id, company_name, order_id, operation, provider_reference,
            failed_correlation_id, replay_correlation_id, duplicate_key,
            result_state, dry_run, partial_failure_recovery, reason,
            requester, approval_id, processed_count, applied_count,
            skipped_count, failed_count, metadata
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14,
                $15, $16, $17, $18, $19)
        on conflict (company_name, order_id, duplicate_key)
        do nothing
        "#,
    )
    .bind(replay_run_id)
    .bind(&request.company_name)
    .bind(order.id)
    .bind(&request.operation)
    .bind(&request.provider_reference)
    .bind(&request.failed_correlation_id)
    .bind(&replay_correlation_id)
    .bind(&duplicate_key)
    .bind(result_state)
    .bind(request.dry_run)
    .bind(partial_failure_recovery)
    .bind(&request.reason)
    .bind(&request.requester)
    .bind(&request.approval_id)
    .bind(1_i32)
    .bind(if request.dry_run { 0_i32 } else { 1_i32 })
    .bind(0_i32)
    .bind(0_i32)
    .bind(json!({
        "order_number": order.order_number,
        "replay_targets": request.replay_targets,
        "duplicate_prevented": true,
        "partial_failure_recovery": partial_failure_recovery,
        "manual_recovery_step": "Review replay log, provider reference, failed correlation id, and audit evidence before external retries.",
        "automated_replay_constraint": "Never replay without idempotency, provider reference checks, company scope, and duplicate key protection.",
    }))
    .execute(&mut *transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_replay_failed"))?;

    if inserted.rows_affected() == 0 {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_replay_duplicate_prevented",
        ));
    }

    insert_ltl_replay_audit(
        &mut transaction,
        user,
        headers,
        order.id,
        replay_run_id,
        &duplicate_key,
        &replay_correlation_id,
        result_state,
        partial_failure_recovery,
        request,
    )
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_replay_audit_failed"))?;

    transaction
        .commit()
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_replay_failed"))?;

    Ok(LtlReplayResponse {
        replay_run_id,
        order_id: order.id,
        operation: request.operation.clone(),
        result_state,
        duplicate_key,
        replay_correlation_id,
        dry_run: request.dry_run,
        duplicate_prevented: true,
        partial_failure_recovery,
        processed_count: 1,
        applied_count: if request.dry_run { 0 } else { 1 },
        skipped_count: 0,
        failed_count: 0,
        audit_state: "recorded",
        route: "POST /api/ltl/orders/:order_id/replay-runs",
    })
}

async fn select_ltl_replay_order(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<Option<LtlReplayOrderSnapshot>, sqlx::Error> {
    sqlx::query_as::<_, LtlReplayOrderSnapshot>(
        r#"
        select id, order_number
        from ltl_orders
        where company_name = $1 and id = $2
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_optional(&mut **transaction)
    .await
}

async fn select_ltl_order_edit_snapshot(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<Option<LtlOrderEditSnapshot>, Response> {
    sqlx::query_as::<_, LtlOrderEditSnapshot>(
        r#"
        select id, company_name, order_number, load_number,
            customer_id, customer_name, shipper_id, shipper_name,
            consignee_id, consignee_name,
            origin_name, origin_city, origin_state, origin_postal_code,
            destination_name, destination_city, destination_state, destination_postal_code,
            pickup_at, delivery_eta_at, status, billing_state,
            total_pieces, total_weight_lbs::text as total_weight_lbs, total_pallets,
            freight_summary, special_instructions, updated_at,
            (
                select tender_state from ltl_order_tender_state
                where company_name = $1 and order_id = $2
                order by updated_at desc limit 1
            ) as tender_state,
            (
                select rate_state from ltl_order_rating_state
                where company_name = $1 and order_id = $2
                order by updated_at desc limit 1
            ) as rate_state,
            (
                select claim_state from ltl_order_claims_state
                where company_name = $1 and order_id = $2
                order by updated_at desc limit 1
            ) as claim_state,
            (
                select count(*) from ltl_order_document_links
                where company_name = $1 and order_id = $2
                  and document_state in ('generated', 'linked', 'uploaded', 'review_required', 'approved')
            ) as locked_document_count
        from ltl_orders
        where company_name = $1 and id = $2
        for update
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_optional(&mut **transaction)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_order_lookup_failed"))
}

async fn update_ltl_order_core(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    order_id: Uuid,
    before: &LtlOrderEditSnapshot,
    request: &NormalizedLtlOrderUpdateRequest,
    updated_at: DateTime<Utc>,
) -> Result<LtlOrderEditSnapshot, sqlx::Error> {
    let load_number = if request.clear_load_number {
        None
    } else {
        request
            .load_number
            .clone()
            .or_else(|| before.load_number.clone())
    };
    let customer = request
        .customer
        .clone()
        .unwrap_or_else(|| LtlPartyNormalized {
            id: before.customer_id,
            name: before.customer_name.clone(),
        });
    let shipper = request
        .shipper
        .clone()
        .unwrap_or_else(|| LtlPartyNormalized {
            id: before.shipper_id,
            name: before.shipper_name.clone(),
        });
    let consignee = request
        .consignee
        .clone()
        .unwrap_or_else(|| LtlPartyNormalized {
            id: before.consignee_id,
            name: before.consignee_name.clone(),
        });
    let origin = request
        .origin
        .clone()
        .unwrap_or_else(|| LtlLocationNormalized {
            name: before.origin_name.clone(),
            city: before.origin_city.clone(),
            state: before.origin_state.clone(),
            postal_code: before.origin_postal_code.clone(),
        });
    let destination = request
        .destination
        .clone()
        .unwrap_or_else(|| LtlLocationNormalized {
            name: before.destination_name.clone(),
            city: before.destination_city.clone(),
            state: before.destination_state.clone(),
            postal_code: before.destination_postal_code.clone(),
        });
    let pickup_at = request.pickup_at.or(before.pickup_at);
    let delivery_eta_at = request.delivery_eta_at.or(before.delivery_eta_at);
    let total_pieces = request.total_pieces.unwrap_or(before.total_pieces);
    let total_weight_lbs = request
        .total_weight_lbs
        .unwrap_or_else(|| before.total_weight_lbs.parse::<f64>().unwrap_or_default());
    let total_pallets = request.total_pallets.unwrap_or(before.total_pallets);
    let freight_summary = request
        .freight_lines
        .as_ref()
        .map(|_| {
            format!("{total_pieces} pieces, {total_weight_lbs:.2} lbs, {total_pallets} pallets")
        })
        .or_else(|| before.freight_summary.clone());
    let special_instructions = if request.clear_special_instructions {
        None
    } else {
        request
            .special_instructions
            .clone()
            .or_else(|| before.special_instructions.clone())
    };

    sqlx::query_as::<_, LtlOrderEditSnapshot>(
        r#"
        update ltl_orders
        set load_number = $1,
            customer_id = $2,
            customer_name = $3,
            shipper_id = $4,
            shipper_name = $5,
            consignee_id = $6,
            consignee_name = $7,
            origin_name = $8,
            origin_city = $9,
            origin_state = $10,
            origin_postal_code = $11,
            destination_name = $12,
            destination_city = $13,
            destination_state = $14,
            destination_postal_code = $15,
            pickup_at = $16,
            delivery_eta_at = $17,
            total_pieces = $18,
            total_weight_lbs = $19,
            total_pallets = $20,
            freight_summary = $21,
            special_instructions = $22,
            updated_by_user_id = $23,
            updated_at = $24,
            updated_by = $25
        where company_name = $26 and id = $27
        returning id, company_name, order_number, load_number,
            customer_id, customer_name, shipper_id, shipper_name,
            consignee_id, consignee_name,
            origin_name, origin_city, origin_state, origin_postal_code,
            destination_name, destination_city, destination_state, destination_postal_code,
            pickup_at, delivery_eta_at, status, billing_state,
            total_pieces, total_weight_lbs::text as total_weight_lbs, total_pallets,
            freight_summary, special_instructions, updated_at,
            null::text as tender_state,
            null::text as rate_state,
            null::text as claim_state,
            0::bigint as locked_document_count
        "#,
    )
    .bind(load_number)
    .bind(customer.id)
    .bind(customer.name)
    .bind(shipper.id)
    .bind(shipper.name)
    .bind(consignee.id)
    .bind(consignee.name)
    .bind(origin.name)
    .bind(origin.city)
    .bind(origin.state)
    .bind(origin.postal_code)
    .bind(destination.name)
    .bind(destination.city)
    .bind(destination.state)
    .bind(destination.postal_code)
    .bind(pickup_at)
    .bind(delivery_eta_at)
    .bind(total_pieces)
    .bind(total_weight_lbs)
    .bind(total_pallets)
    .bind(freight_summary)
    .bind(special_instructions)
    .bind(user.id)
    .bind(updated_at)
    .bind(user.email.clone())
    .bind(&before.company_name)
    .bind(order_id)
    .fetch_one(&mut **transaction)
    .await
}

async fn delete_ltl_freight_lines(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("delete from ltl_order_freight_lines where company_name = $1 and order_id = $2")
        .bind(company_name)
        .bind(order_id)
        .execute(&mut **transaction)
        .await?;
    Ok(())
}

async fn delete_ltl_references(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("delete from ltl_order_references where company_name = $1 and order_id = $2")
        .bind(company_name)
        .bind(order_id)
        .execute(&mut **transaction)
        .await?;
    Ok(())
}

async fn delete_ltl_accessorials(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("delete from ltl_order_accessorials where company_name = $1 and order_id = $2")
        .bind(company_name)
        .bind(order_id)
        .execute(&mut **transaction)
        .await?;
    Ok(())
}

async fn insert_ltl_update_freight_lines(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    freight_lines: &[LtlFreightLineNormalized],
) -> Result<(), sqlx::Error> {
    for (index, line) in freight_lines.iter().enumerate() {
        sqlx::query(
            r#"
            insert into ltl_order_freight_lines (
                id, company_name, order_id, line_number, pieces, package_type, weight_lbs,
                length_in, width_in, height_in, nmfc, freight_class, commodity,
                stackable, hazardous, temperature_controlled
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind((index + 1) as i32)
        .bind(line.pieces)
        .bind(&line.package_type)
        .bind(line.weight_lbs)
        .bind(line.length_in)
        .bind(line.width_in)
        .bind(line.height_in)
        .bind(&line.nmfc)
        .bind(&line.freight_class)
        .bind(&line.commodity)
        .bind(line.stackable)
        .bind(line.hazardous)
        .bind(line.temperature_controlled)
        .execute(&mut **transaction)
        .await?;
    }
    Ok(())
}

async fn insert_ltl_update_references(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    references: &[LtlReferenceNormalized],
) -> Result<(), sqlx::Error> {
    for reference in references {
        sqlx::query(
            r#"
            insert into ltl_order_references (id, company_name, order_id, reference_type, value)
            values ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(&reference.reference_type)
        .bind(&reference.value)
        .execute(&mut **transaction)
        .await?;
    }
    Ok(())
}

async fn insert_ltl_update_accessorials(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    accessorials: &[LtlAccessorialNormalized],
) -> Result<(), sqlx::Error> {
    for accessorial in accessorials {
        sqlx::query(
            r#"
            insert into ltl_order_accessorials (id, company_name, order_id, code, label)
            values ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(&accessorial.code)
        .bind(&accessorial.label)
        .execute(&mut **transaction)
        .await?;
    }
    Ok(())
}

async fn insert_ltl_update_audit(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    headers: &HeaderMap,
    before: &LtlOrderEditSnapshot,
    after: &LtlOrderEditSnapshot,
    changed_fields: &[String],
    request: &NormalizedLtlOrderUpdateRequest,
) -> Result<(), sqlx::Error> {
    let idempotency_key = ltl_idempotency_key(headers).ok();
    let correlation_id = headers
        .get("x-correlation-id")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    let old_value = json!({
        "load_number": before.load_number,
        "customer_name": before.customer_name,
        "shipper_name": before.shipper_name,
        "consignee_name": before.consignee_name,
        "pickup_at": before.pickup_at,
        "delivery_eta_at": before.delivery_eta_at,
        "origin_name": before.origin_name,
        "destination_name": before.destination_name,
        "total_pieces": before.total_pieces,
        "total_weight_lbs": before.total_weight_lbs,
        "total_pallets": before.total_pallets,
    });
    let new_value = json!({
        "load_number": after.load_number,
        "customer_name": after.customer_name,
        "shipper_name": after.shipper_name,
        "consignee_name": after.consignee_name,
        "pickup_at": after.pickup_at,
        "delivery_eta_at": after.delivery_eta_at,
        "origin_name": after.origin_name,
        "destination_name": after.destination_name,
        "total_pieces": after.total_pieces,
        "total_weight_lbs": after.total_weight_lbs,
        "total_pallets": after.total_pallets,
    });

    sqlx::query(
        r#"
        insert into ltl_order_audit_events (
            id, company_name, order_id, route, operation, actor_user_id, actor_email,
            correlation_id, idempotency_key, before_snapshot, after_snapshot,
            changed_fields, redacted_fields, metadata
        )
        values ($1, $2, $3, 'PATCH /api/ltl/orders/:order_id', 'updated', $4, $5,
            $6, $7, $8, $9, $10, $11, $12)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&before.company_name)
    .bind(before.id)
    .bind(user.id)
    .bind(user.email.clone())
    .bind(correlation_id)
    .bind(idempotency_key)
    .bind(json!({"old_value": old_value}))
    .bind(json!({"new_value": new_value}))
    .bind(json!(changed_fields))
    .bind(json!(request.redacted_fields))
    .bind(json!({
        "reason": request.reason,
        "redacted_fields": request.redacted_fields,
        "old_value": "stored_in_before_snapshot",
        "new_value": "stored_in_after_snapshot"
    }))
    .execute(&mut **transaction)
    .await?;

    Ok(())
}

async fn insert_ltl_replay_audit(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    headers: &HeaderMap,
    order_id: Uuid,
    replay_run_id: Uuid,
    duplicate_key: &str,
    replay_correlation_id: &str,
    result_state: &str,
    partial_failure_recovery: bool,
    request: &NormalizedLtlReplayRequest,
) -> Result<(), sqlx::Error> {
    let idempotency_key = ltl_idempotency_key(headers).ok();
    let request_correlation_id = headers
        .get("x-correlation-id")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| replay_correlation_id.to_string());

    sqlx::query(
        r#"
        insert into ltl_order_audit_events (
            id, company_name, order_id, route, operation, actor_user_id, actor_email,
            correlation_id, idempotency_key, before_snapshot, after_snapshot,
            changed_fields, redacted_fields, metadata
        )
        values ($1, $2, $3, 'POST /api/ltl/orders/:order_id/replay-runs', 'replay_run_created',
            $4, $5, $6, $7, $8, $9, $10, $11, $12)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&request.company_name)
    .bind(order_id)
    .bind(user.id)
    .bind(user.email.clone())
    .bind(request_correlation_id)
    .bind(idempotency_key)
    .bind(json!({
        "failed_correlation_id": request.failed_correlation_id,
        "provider_reference": request.provider_reference,
    }))
    .bind(json!({
        "replay_run_id": replay_run_id,
        "replay_correlation_id": replay_correlation_id,
        "result_state": result_state,
        "duplicate_key": duplicate_key,
    }))
    .bind(json!(["ltl_replay_run"]))
    .bind(json!([
        "provider_payload",
        "document_contents",
        "customer_notification_body",
        "billing_payload"
    ]))
    .bind(json!({
        "reason": request.reason,
        "operation": request.operation,
        "dry_run": request.dry_run,
        "requester": request.requester,
        "approval_id_present": request.approval_id.is_some(),
        "duplicate_prevented": true,
        "partial_failure_recovery": partial_failure_recovery,
        "replay_targets": request.replay_targets,
        "manual_recovery_steps": [
            "Confirm tenant scope and order id before replay.",
            "Compare provider reference, failed correlation id, and replay correlation id.",
            "Review replay log and audit event before any external retry.",
            "Stop if duplicate key already exists or idempotency key conflicts."
        ],
        "automated_replay_constraints": [
            "Require idempotency key.",
            "Require provider reference or failed correlation id.",
            "Keep replay company-scoped.",
            "Never replay provider payloads, documents, billing handoffs, or notifications twice."
        ]
    }))
    .execute(&mut **transaction)
    .await?;

    Ok(())
}

async fn insert_ltl_order_transaction(
    db: &sqlx::PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    request: &NormalizedLtlOrderCreateRequest,
) -> Result<LtlOrderCreateResponse, sqlx::Error> {
    let mut transaction = db.begin().await?;
    let order_id = Uuid::new_v4();
    let order_number = request
        .order_number
        .clone()
        .unwrap_or_else(|| format!("LTL-{}", order_id.simple()));
    let freight_summary = ltl_freight_summary(request);
    let idempotency_key = ltl_idempotency_key(headers).ok();
    let correlation_id = headers
        .get("x-correlation-id")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("ltl-create")
        .to_string();

    sqlx::query(
        r#"
        insert into ltl_orders (
            id, company_name, order_number, load_number,
            customer_id, customer_name, shipper_id, shipper_name, consignee_id, consignee_name,
            origin_name, origin_city, origin_state, origin_postal_code,
            destination_name, destination_city, destination_state, destination_postal_code,
            pickup_at, delivery_eta_at, status, exception_state, billing_state,
            total_pieces, total_weight_lbs, total_pallets, freight_summary, special_instructions,
            created_by_user_id, created_by, updated_by_user_id, updated_by
        )
        values (
            $1, $2, $3, $4,
            $5, $6, $7, $8, $9, $10,
            $11, $12, $13, $14,
            $15, $16, $17, $18,
            $19, $20, 'draft', 'clear', 'not_ready',
            $21, $22, $23, $24, $25,
            $26, $27, $26, $27
        )
        "#,
    )
    .bind(order_id)
    .bind(&request.company_name)
    .bind(&order_number)
    .bind(&request.load_number)
    .bind(request.customer.id)
    .bind(&request.customer.name)
    .bind(request.shipper.id)
    .bind(&request.shipper.name)
    .bind(request.consignee.id)
    .bind(&request.consignee.name)
    .bind(&request.origin.name)
    .bind(&request.origin.city)
    .bind(&request.origin.state)
    .bind(&request.origin.postal_code)
    .bind(&request.destination.name)
    .bind(&request.destination.city)
    .bind(&request.destination.state)
    .bind(&request.destination.postal_code)
    .bind(request.pickup_at)
    .bind(request.delivery_eta_at)
    .bind(request.total_pieces)
    .bind(request.total_weight_lbs)
    .bind(request.total_pallets)
    .bind(&freight_summary)
    .bind(&request.special_instructions)
    .bind(user.id)
    .bind(&user.email)
    .execute(&mut *transaction)
    .await?;

    insert_ltl_freight_lines(&mut transaction, order_id, request).await?;
    insert_ltl_references(&mut transaction, order_id, request).await?;
    insert_ltl_accessorials(&mut transaction, order_id, request).await?;
    insert_ltl_seed_states(
        &mut transaction,
        order_id,
        request,
        &order_number,
        user,
        idempotency_key.as_deref(),
        &correlation_id,
    )
    .await?;

    transaction.commit().await?;

    Ok(LtlOrderCreateResponse {
        id: order_id,
        order_number,
        status: "draft".to_string(),
        customer_name: request.customer.name.clone(),
        shipper_name: request.shipper.name.clone(),
        consignee_name: request.consignee.name.clone(),
        pickup_at: request.pickup_at,
        delivery_eta_at: request.delivery_eta_at,
        freight_line_count: request.freight_lines.len(),
        reference_count: request.references.len(),
        accessorial_count: request.accessorials.len(),
        document_count: ltl_default_document_types().len(),
        audit_state: "created",
    })
}

async fn insert_ltl_freight_lines(
    transaction: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
    request: &NormalizedLtlOrderCreateRequest,
) -> Result<(), sqlx::Error> {
    for (index, line) in request.freight_lines.iter().enumerate() {
        sqlx::query(
            r#"
            insert into ltl_order_freight_lines (
                id, company_name, order_id, line_number, pieces, package_type, weight_lbs,
                length_in, width_in, height_in, nmfc, freight_class, commodity,
                stackable, hazardous, temperature_controlled
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(&request.company_name)
        .bind(order_id)
        .bind((index + 1) as i32)
        .bind(line.pieces)
        .bind(&line.package_type)
        .bind(line.weight_lbs)
        .bind(line.length_in)
        .bind(line.width_in)
        .bind(line.height_in)
        .bind(&line.nmfc)
        .bind(&line.freight_class)
        .bind(&line.commodity)
        .bind(line.stackable)
        .bind(line.hazardous)
        .bind(line.temperature_controlled)
        .execute(&mut **transaction)
        .await?;
    }
    Ok(())
}

async fn insert_ltl_references(
    transaction: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
    request: &NormalizedLtlOrderCreateRequest,
) -> Result<(), sqlx::Error> {
    for reference in &request.references {
        sqlx::query(
            r#"
            insert into ltl_order_references (
                id, company_name, order_id, reference_type, reference_value, source
            )
            values ($1, $2, $3, $4, $5, 'operator')
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(&request.company_name)
        .bind(order_id)
        .bind(&reference.reference_type)
        .bind(&reference.value)
        .execute(&mut **transaction)
        .await?;
    }
    Ok(())
}

async fn insert_ltl_accessorials(
    transaction: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
    request: &NormalizedLtlOrderCreateRequest,
) -> Result<(), sqlx::Error> {
    for accessorial in &request.accessorials {
        sqlx::query(
            r#"
            insert into ltl_order_accessorials (
                id, company_name, order_id, accessorial_code, accessorial_label
            )
            values ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(&request.company_name)
        .bind(order_id)
        .bind(&accessorial.code)
        .bind(&accessorial.label)
        .execute(&mut **transaction)
        .await?;
    }
    Ok(())
}

async fn insert_ltl_seed_states(
    transaction: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
    request: &NormalizedLtlOrderCreateRequest,
    order_number: &str,
    user: &AuthUser,
    idempotency_key: Option<&str>,
    correlation_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into ltl_order_lifecycle_state (
            id, company_name, order_id, current_status, previous_status, reason_code,
            actor_user_id, actor_email, correlation_id, idempotency_key
        )
        values ($1, $2, $3, 'draft', null, 'created', $4, $5, $6, $7)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&request.company_name)
    .bind(order_id)
    .bind(user.id)
    .bind(&user.email)
    .bind(correlation_id)
    .bind(idempotency_key)
    .execute(&mut **transaction)
    .await?;

    sqlx::query(
        r#"
        insert into ltl_order_rating_state (id, company_name, order_id, rate_state, blockers)
        values ($1, $2, $3, 'not_requested', '[]'::jsonb)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&request.company_name)
    .bind(order_id)
    .execute(&mut **transaction)
    .await?;

    sqlx::query(
        r#"
        insert into ltl_order_tender_state (id, company_name, order_id, tender_state, blockers)
        values ($1, $2, $3, 'not_tendered', '[]'::jsonb)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&request.company_name)
    .bind(order_id)
    .execute(&mut **transaction)
    .await?;

    sqlx::query(
        r#"
        insert into ltl_order_tracking_state (id, company_name, order_id, tracking_status)
        values ($1, $2, $3, 'not_started')
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&request.company_name)
    .bind(order_id)
    .execute(&mut **transaction)
    .await?;

    sqlx::query(
        r#"
        insert into ltl_order_billing_state (id, company_name, order_id, billing_state, readiness_blockers)
        values ($1, $2, $3, 'not_ready', '[]'::jsonb)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&request.company_name)
    .bind(order_id)
    .execute(&mut **transaction)
    .await?;

    for document_type in ltl_default_document_types() {
        sqlx::query(
            r#"
            insert into ltl_order_document_links (
                id, company_name, order_id, document_type, document_state, generated, export_state
            )
            values ($1, $2, $3, $4, 'required', false, 'not_exported')
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(&request.company_name)
        .bind(order_id)
        .bind(document_type)
        .execute(&mut **transaction)
        .await?;
    }

    let audit_metadata = json!({
        "order_number": order_number,
        "freight_line_count": request.freight_lines.len(),
        "reference_count": request.references.len(),
        "accessorial_count": request.accessorials.len(),
        "document_count": ltl_default_document_types().len(),
        "billing_terms": request.billing_terms,
        "redacted_fields": ["special_instructions"]
    });

    sqlx::query(
        r#"
        insert into ltl_order_audit_events (
            id, company_name, order_id, route, operation, actor_user_id, actor_email,
            correlation_id, idempotency_key, after_snapshot, changed_fields, redacted_fields, metadata
        )
        values (
            $1, $2, $3, 'POST /api/ltl/orders', 'created', $4, $5,
            $6, $7, $8, $9, $10, $11
        )
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&request.company_name)
    .bind(order_id)
    .bind(user.id)
    .bind(&user.email)
    .bind(correlation_id)
    .bind(idempotency_key)
    .bind(json!({
        "id": order_id,
        "order_number": order_number,
        "status": "draft",
        "customer": request.customer.name,
        "shipper": request.shipper.name,
        "consignee": request.consignee.name
    }))
    .bind(json!(["order", "freight_lines", "references", "accessorials", "documents"]))
    .bind(json!(["special_instructions"]))
    .bind(audit_metadata)
    .execute(&mut **transaction)
    .await?;

    Ok(())
}

async fn fetch_ltl_order_rows(
    db: &sqlx::PgPool,
    company_name: &str,
    query: &NormalizedLtlOrderListQuery,
) -> Result<Vec<LtlOrderListRow>, sqlx::Error> {
    let sql = format!(
        r#"
        select
            id,
            order_number,
            load_number,
            customer_name,
            shipper_name,
            consignee_name,
            carrier_name,
            pro_number,
            bol_number,
            po_number,
            origin_name,
            origin_city,
            origin_state,
            destination_name,
            destination_city,
            destination_state,
            pickup_at,
            delivery_eta_at,
            status,
            exception_state,
            billing_state,
            total_pieces,
            total_weight_lbs::text as total_weight_lbs,
            total_pallets,
            freight_summary,
            updated_at
        from ltl_orders
        where company_name = $1
          and ($2::text is null or (
              order_number ilike '%' || $2 || '%'
              or coalesce(load_number, '') ilike '%' || $2 || '%'
              or customer_name ilike '%' || $2 || '%'
              or shipper_name ilike '%' || $2 || '%'
              or consignee_name ilike '%' || $2 || '%'
              or coalesce(carrier_name, '') ilike '%' || $2 || '%'
              or coalesce(pro_number, '') ilike '%' || $2 || '%'
              or coalesce(bol_number, '') ilike '%' || $2 || '%'
              or coalesce(po_number, '') ilike '%' || $2 || '%'
          ))
          and ($3::text is null or order_number ilike '%' || $3 || '%')
          and ($4::text is null or coalesce(load_number, '') ilike '%' || $4 || '%')
          and ($5::text is null or customer_name ilike '%' || $5 || '%')
          and ($6::text is null or shipper_name ilike '%' || $6 || '%')
          and ($7::text is null or consignee_name ilike '%' || $7 || '%')
          and ($8::text is null or coalesce(carrier_name, '') ilike '%' || $8 || '%')
          and ($9::text is null or coalesce(pro_number, '') ilike '%' || $9 || '%')
          and ($10::text is null or coalesce(bol_number, '') ilike '%' || $10 || '%')
          and ($11::text is null or coalesce(po_number, '') ilike '%' || $11 || '%')
          and ($12::date is null or pickup_at::date = $12 or delivery_eta_at::date = $12)
          and ($13::text is null or status = $13)
          and ($14::text is null or exception_state = $14)
          and ($15::text is null or billing_state = $15)
        order by {order_by}, id asc
        limit $16
        offset $17
        "#,
        order_by = query.order_by
    );

    sqlx::query_as::<_, LtlOrderListRow>(&sql)
        .bind(company_name)
        .bind(query.q.as_deref())
        .bind(query.order.as_deref())
        .bind(query.load.as_deref())
        .bind(query.customer.as_deref())
        .bind(query.shipper.as_deref())
        .bind(query.consignee.as_deref())
        .bind(query.carrier.as_deref())
        .bind(query.pro.as_deref())
        .bind(query.bol.as_deref())
        .bind(query.po.as_deref())
        .bind(query.date)
        .bind(query.status.as_deref())
        .bind(query.exception.as_deref())
        .bind(query.billing_state.as_deref())
        .bind(query.fetch_limit)
        .bind(query.cursor)
        .fetch_all(db)
        .await
}

async fn fetch_ltl_order_detail_order(
    db: &sqlx::PgPool,
    company_name: &str,
    order_id: Uuid,
) -> Result<Option<LtlOrderDetailOrder>, sqlx::Error> {
    sqlx::query_as::<_, LtlOrderDetailOrder>(
        r#"
        select id, order_number, load_number,
            customer_name, shipper_name, consignee_name,
            carrier_name, pro_number, bol_number, po_number,
            origin_name, origin_city, origin_state,
            destination_name, destination_city, destination_state,
            pickup_at, delivery_eta_at, status, billing_state,
            total_pieces, total_weight_lbs::text as total_weight_lbs, total_pallets,
            freight_summary, updated_at
        from ltl_orders
        where company_name = $1 and id = $2
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .fetch_optional(db)
    .await
}

fn ltl_order_detail_sections(order: &LtlOrderDetailOrder) -> LtlOrderDetailSections {
    let order_id = order.id;
    LtlOrderDetailSections {
        shipper: LtlDetailSectionState::ready(format!("Shipper: {}", order.shipper_name), None),
        consignee: LtlDetailSectionState::ready(
            format!("Consignee: {}", order.consignee_name),
            None,
        ),
        carrier: match order.carrier_name.as_deref() {
            Some(carrier) if !carrier.trim().is_empty() => {
                LtlDetailSectionState::ready(format!("Carrier: {carrier}"), None)
            }
            _ => LtlDetailSectionState::gap(
                "Carrier has not been selected yet.",
                Some("/api/ltl/orders/:order_id/carrier-selection"),
                order_id,
            ),
        },
        references: LtlDetailSectionState::ready(
            format!(
                "PRO {}, BOL {}, PO {}",
                order.pro_number.as_deref().unwrap_or("not assigned"),
                order.bol_number.as_deref().unwrap_or("not assigned"),
                order.po_number.as_deref().unwrap_or("not assigned")
            ),
            None,
        ),
        pallets: LtlDetailSectionState::ready(
            format!(
                "{} pallets, {} pieces",
                order.total_pallets, order.total_pieces
            ),
            None,
        ),
        freight_class: LtlDetailSectionState::ready(
            order
                .freight_summary
                .clone()
                .unwrap_or_else(|| "Freight class summary unavailable.".to_string()),
            None,
        ),
        tracking: LtlDetailSectionState::ready(
            "Tracking history hydrates from the tracking events route.",
            Some(format!("/api/ltl/orders/{order_id}/tracking-events")),
        ),
        documents: LtlDetailSectionState::ready(
            "Documents hydrate from the order documents route.",
            Some(format!("/api/ltl/orders/{order_id}/documents")),
        ),
        billing: LtlDetailSectionState::ready(
            format!("Billing state: {}", order.billing_state),
            Some(format!("/api/ltl/orders/{order_id}/billing-readiness")),
        ),
        claims: LtlDetailSectionState::ready(
            "Claims hydrate from the claims route when enabled.",
            Some(format!("/api/ltl/orders/{order_id}/claims")),
        ),
        exceptions: LtlDetailSectionState::ready(
            "Exceptions hydrate from the exceptions route.",
            Some(format!("/api/ltl/orders/{order_id}/exceptions")),
        ),
        audit: LtlDetailSectionState::ready(
            "Audit history hydrates from the audit route.",
            Some(format!("/api/ltl/orders/{order_id}/audit")),
        ),
    }
}

impl LtlDetailSectionState {
    fn ready(message: impl Into<String>, route: Option<String>) -> Self {
        Self {
            state: "ready",
            message: message.into(),
            route,
        }
    }

    fn gap(message: impl Into<String>, route_template: Option<&str>, order_id: Uuid) -> Self {
        Self {
            state: "provider_gap",
            message: message.into(),
            route: route_template.map(|route| route.replace(":order_id", &order_id.to_string())),
        }
    }
}

fn ltl_order_detail_states(order: &LtlOrderDetailOrder) -> LtlOrderDetailStates {
    let archived = matches!(
        order.status.trim().to_ascii_lowercase().as_str(),
        "closed" | "canceled" | "cancelled" | "archived"
    );
    let provider_gaps = [
        order
            .carrier_name
            .as_ref()
            .filter(|value| !value.trim().is_empty())
            .is_none()
            .then_some("carrier_missing"),
        order
            .pro_number
            .as_ref()
            .filter(|value| !value.trim().is_empty())
            .is_none()
            .then_some("pro_missing"),
        order
            .bol_number
            .as_ref()
            .filter(|value| !value.trim().is_empty())
            .is_none()
            .then_some("bol_missing"),
    ]
    .into_iter()
    .flatten()
    .map(str::to_string)
    .collect();

    LtlOrderDetailStates {
        restricted: false,
        archived,
        deleted_source_record: false,
        provider_gaps,
        permission_state: "allowed",
    }
}

fn normalize_ltl_order_list_query(query: LtlOrderListQuery) -> NormalizedLtlOrderListQuery {
    let (sort, order_by) = ltl_order_sort_sql(query.sort.as_deref());
    let limit = query.limit.unwrap_or(50).clamp(1, 100);
    let cursor = query.cursor.unwrap_or(0).clamp(0, 10_000);

    NormalizedLtlOrderListQuery {
        q: clean_ltl_filter(query.q),
        order: clean_ltl_filter(query.order),
        load: clean_ltl_filter(query.load),
        customer: clean_ltl_filter(query.customer),
        shipper: clean_ltl_filter(query.shipper),
        consignee: clean_ltl_filter(query.consignee),
        carrier: clean_ltl_filter(query.carrier),
        pro: clean_ltl_filter(query.pro),
        bol: clean_ltl_filter(query.bol),
        po: clean_ltl_filter(query.po),
        date: query.date,
        status: clean_ltl_filter(query.status).map(|value| value.to_ascii_lowercase()),
        exception: clean_ltl_filter(query.exception).map(|value| value.to_ascii_lowercase()),
        billing_state: clean_ltl_filter(query.billing_state)
            .map(|value| value.to_ascii_lowercase()),
        sort,
        order_by,
        limit,
        fetch_limit: limit + 1,
        cursor,
    }
}

fn clean_ltl_filter(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(120).collect())
}

fn normalize_ltl_create_order_request(
    request: LtlOrderCreateRequest,
    session_company: &str,
) -> Result<NormalizedLtlOrderCreateRequest, &'static str> {
    let company_name = session_company.trim();
    if company_name.is_empty() {
        return Err("missing_company_scope");
    }
    if let Some(request_company) = request
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if !request_company.eq_ignore_ascii_case(company_name) {
            return Err("ltl_cross_company_forbidden");
        }
    }

    let customer = normalize_ltl_party(request.customer, "ltl_customer_required")?;
    let shipper = normalize_ltl_party(request.shipper, "ltl_shipper_required")?;
    let consignee = normalize_ltl_party(request.consignee, "ltl_consignee_required")?;
    let pickup_date = request.pickup_date.ok_or("ltl_pickup_date_required")?;
    let delivery_date = request.delivery_date.ok_or("ltl_delivery_date_required")?;
    if delivery_date < pickup_date {
        return Err("ltl_delivery_date_invalid");
    }

    let origin = normalize_ltl_location(request.origin, "ltl_origin_required")?;
    let destination = normalize_ltl_location(request.destination, "ltl_destination_required")?;
    let freight_lines = normalize_ltl_freight_lines(request.freight_lines)?;
    let references = normalize_ltl_references(request.references)?;
    let accessorials = normalize_ltl_accessorials(request.accessorials)?;
    let billing_terms = normalize_billing_terms(request.billing_terms)?;
    let total_pieces = freight_lines.iter().map(|line| line.pieces).sum();
    let total_weight_lbs = freight_lines.iter().map(|line| line.weight_lbs).sum();
    let total_pallets = freight_lines
        .iter()
        .filter(|line| line.package_type == "pallet")
        .map(|line| line.pieces)
        .sum();

    Ok(NormalizedLtlOrderCreateRequest {
        company_name: company_name.to_string(),
        order_number: clean_ltl_filter(request.order_number),
        load_number: clean_ltl_filter(request.load_number),
        customer,
        shipper,
        consignee,
        pickup_at: date_to_utc_start(pickup_date),
        delivery_eta_at: date_to_utc_start(delivery_date),
        origin,
        destination,
        freight_lines,
        accessorials,
        references,
        billing_terms,
        special_instructions: clean_ltl_filter(request.special_instructions),
        total_pieces,
        total_weight_lbs,
        total_pallets,
    })
}

fn normalize_ltl_update_order_request(
    request: LtlOrderUpdateRequest,
) -> Result<NormalizedLtlOrderUpdateRequest, &'static str> {
    let Some(reason) = clean_ltl_filter(Some(request.reason)) else {
        return Err("ltl_update_reason_required");
    };
    if reason.len() > 500 {
        return Err("ltl_update_reason_too_long");
    }

    let (load_number, clear_load_number) = match request.load_number {
        Some(Some(value)) => (clean_ltl_filter(Some(value)), false),
        Some(None) => (None, true),
        None => (None, false),
    };
    let customer = request
        .customer
        .map(|party| normalize_ltl_party(party, "ltl_customer_required"))
        .transpose()?;
    let shipper = request
        .shipper
        .map(|party| normalize_ltl_party(party, "ltl_shipper_required"))
        .transpose()?;
    let consignee = request
        .consignee
        .map(|party| normalize_ltl_party(party, "ltl_consignee_required"))
        .transpose()?;
    let pickup_at = request.pickup_date.map(date_to_utc_start);
    let delivery_eta_at = request.delivery_date.map(date_to_utc_start);
    if let (Some(pickup), Some(delivery)) = (pickup_at, delivery_eta_at) {
        if delivery < pickup {
            return Err("ltl_delivery_date_invalid");
        }
    }
    let origin = request
        .origin
        .map(|location| normalize_ltl_location(location, "ltl_origin_required"))
        .transpose()?;
    let destination = request
        .destination
        .map(|location| normalize_ltl_location(location, "ltl_destination_required"))
        .transpose()?;
    let freight_lines = request
        .freight_lines
        .map(normalize_ltl_freight_lines)
        .transpose()?;
    let total_pieces = freight_lines
        .as_ref()
        .map(|lines| lines.iter().map(|line| line.pieces).sum::<i32>());
    let total_weight_lbs = freight_lines
        .as_ref()
        .map(|lines| lines.iter().map(|line| line.weight_lbs).sum::<f64>());
    let total_pallets = freight_lines.as_ref().map(|lines| {
        lines
            .iter()
            .filter(|line| line.package_type == "pallet")
            .map(|line| line.pieces)
            .sum::<i32>()
    });
    let references = request
        .references
        .map(normalize_ltl_references)
        .transpose()?;
    let accessorials = request
        .accessorials
        .map(normalize_ltl_accessorials)
        .transpose()?;
    let billing_terms = match request.billing_terms {
        Some(value) => Some(normalize_billing_terms(Some(value))?),
        None => None,
    };
    let (special_instructions, clear_special_instructions) = match request.special_instructions {
        Some(Some(value)) => (clean_ltl_filter(Some(value)), false),
        Some(None) => (None, true),
        None => (None, false),
    };

    let mut redacted_fields = Vec::new();
    if special_instructions.is_some() || clear_special_instructions {
        redacted_fields.push("special_instructions".to_string());
    }

    let normalized = NormalizedLtlOrderUpdateRequest {
        expected_updated_at: request.expected_updated_at,
        reason,
        load_number,
        clear_load_number,
        customer,
        shipper,
        consignee,
        pickup_at,
        delivery_eta_at,
        origin,
        destination,
        freight_lines,
        accessorials,
        references,
        billing_terms,
        special_instructions,
        clear_special_instructions,
        total_pieces,
        total_weight_lbs,
        total_pallets,
        redacted_fields,
    };

    if !normalized.has_changes() {
        return Err("ltl_update_no_changes");
    }

    Ok(normalized)
}

fn normalize_ltl_replay_request(
    request: LtlReplayRequest,
    session_company: &str,
) -> Result<NormalizedLtlReplayRequest, &'static str> {
    let company_name = session_company.trim();
    if company_name.is_empty() {
        return Err("missing_company_scope");
    }
    if let Some(request_company) = request
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if !request_company.eq_ignore_ascii_case(company_name) {
            return Err("ltl_replay_cross_company_forbidden");
        }
    }

    let Some(operation) = clean_ltl_filter(Some(request.operation)).map(|value| {
        value
            .to_ascii_lowercase()
            .replace([' ', '-'], "_")
            .chars()
            .take(64)
            .collect::<String>()
    }) else {
        return Err("ltl_replay_operation_required");
    };
    if !ltl_replay_operation_allowed(&operation) {
        return Err("ltl_replay_operation_invalid");
    }

    let provider_reference = clean_ltl_filter(request.provider_reference);
    let failed_correlation_id = clean_ltl_filter(request.failed_correlation_id);
    if provider_reference.is_none() && failed_correlation_id.is_none() {
        return Err("ltl_replay_reference_required");
    }

    let Some(reason) = clean_ltl_filter(Some(request.reason)) else {
        return Err("ltl_replay_reason_required");
    };
    if reason.len() > 500 {
        return Err("ltl_replay_reason_too_long");
    }

    let mut replay_targets = Vec::new();
    if provider_reference.is_some() {
        replay_targets.push("provider_reference".to_string());
    }
    if failed_correlation_id.is_some() {
        replay_targets.push("failed_correlation_id".to_string());
    }

    Ok(NormalizedLtlReplayRequest {
        company_name: company_name.to_string(),
        operation,
        provider_reference,
        failed_correlation_id,
        reason,
        requester: clean_ltl_filter(request.requester),
        approval_id: clean_ltl_filter(request.approval_id),
        dry_run: request.dry_run,
        replay_targets,
    })
}

fn ltl_replay_operation_allowed(operation: &str) -> bool {
    matches!(
        operation,
        "tender"
            | "provider_callback"
            | "tracking_update"
            | "document_generation"
            | "billing_handoff"
            | "edi_acknowledgement"
            | "export"
            | "notification"
            | "audit_write"
    )
}

fn ltl_replay_duplicate_key(order_id: Uuid, request: &NormalizedLtlReplayRequest) -> String {
    if let Some(provider_reference) = request.provider_reference.as_deref() {
        format!("{}:{}", request.operation, provider_reference)
    } else if let Some(failed_correlation_id) = request.failed_correlation_id.as_deref() {
        format!("{}:{}", request.operation, failed_correlation_id)
    } else {
        format!("{}:{}", request.operation, order_id)
    }
}

fn ltl_replay_result_state(request: &NormalizedLtlReplayRequest) -> &'static str {
    if request.dry_run {
        "dry_run"
    } else {
        "queued"
    }
}

fn ltl_replay_correlation_id(headers: &HeaderMap, replay_run_id: Uuid) -> String {
    headers
        .get("x-correlation-id")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("ltl-replay:{value}"))
        .unwrap_or_else(|| format!("ltl-replay:{replay_run_id}"))
}

fn normalize_ltl_party(
    party: LtlPartyInput,
    missing_code: &'static str,
) -> Result<LtlPartyNormalized, &'static str> {
    let Some(name) = clean_ltl_filter(Some(party.name)) else {
        return Err(missing_code);
    };

    Ok(LtlPartyNormalized { id: party.id, name })
}

fn normalize_ltl_location(
    location: LtlLocationInput,
    missing_code: &'static str,
) -> Result<LtlLocationNormalized, &'static str> {
    let Some(name) = clean_ltl_filter(Some(location.name)) else {
        return Err(missing_code);
    };

    Ok(LtlLocationNormalized {
        name,
        city: clean_ltl_filter(location.city),
        state: clean_ltl_filter(location.state).map(|value| value.to_ascii_uppercase()),
        postal_code: clean_ltl_filter(location.postal_code),
    })
}

fn normalize_ltl_freight_lines(
    lines: Vec<LtlFreightLineInput>,
) -> Result<Vec<LtlFreightLineNormalized>, &'static str> {
    if lines.is_empty() {
        return Err("ltl_freight_line_required");
    }

    lines
        .into_iter()
        .map(|line| {
            if line.pieces <= 0 {
                return Err("ltl_freight_line_pieces_required");
            }
            let package_type = normalize_package_type(line.package_type)?;
            if !line.weight_lbs.is_finite() || line.weight_lbs <= 0.0 || line.weight_lbs > 200_000.0
            {
                return Err("ltl_invalid_weight");
            }
            validate_ltl_dimensions(line.length_in, line.width_in, line.height_in)?;
            let Some(nmfc) = clean_ltl_filter(line.nmfc) else {
                return Err("ltl_freight_line_nmfc_required");
            };
            if !nmfc
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
            {
                return Err("ltl_invalid_nmfc");
            }
            let freight_class = normalize_freight_class(line.freight_class)?;
            let Some(commodity) = clean_ltl_filter(Some(line.commodity)) else {
                return Err("ltl_freight_line_commodity_required");
            };
            validate_density_class(
                &freight_class,
                line.weight_lbs,
                line.length_in,
                line.width_in,
                line.height_in,
            )?;

            Ok(LtlFreightLineNormalized {
                pieces: line.pieces,
                package_type,
                weight_lbs: line.weight_lbs,
                length_in: line.length_in,
                width_in: line.width_in,
                height_in: line.height_in,
                nmfc,
                freight_class,
                commodity,
                stackable: line.stackable,
                hazardous: line.hazardous,
                temperature_controlled: line.temperature_controlled,
            })
        })
        .collect()
}

fn normalize_ltl_references(
    references: Vec<LtlReferenceInput>,
) -> Result<Vec<LtlReferenceNormalized>, &'static str> {
    if references.is_empty() {
        return Err("ltl_reference_required");
    }

    references
        .into_iter()
        .map(|reference| {
            let Some(reference_type) = clean_ltl_filter(Some(reference.reference_type)) else {
                return Err("ltl_invalid_reference");
            };
            let Some(value) = clean_ltl_filter(Some(reference.value)) else {
                return Err("ltl_invalid_reference");
            };
            Ok(LtlReferenceNormalized {
                reference_type: reference_type.to_ascii_uppercase(),
                value,
            })
        })
        .collect()
}

fn normalize_ltl_accessorials(
    accessorials: Vec<LtlAccessorialInput>,
) -> Result<Vec<LtlAccessorialNormalized>, &'static str> {
    accessorials
        .into_iter()
        .map(|accessorial| {
            let Some(code) = clean_ltl_filter(Some(accessorial.code)) else {
                return Err("ltl_invalid_accessorial");
            };
            let normalized = code.to_ascii_uppercase();
            if !matches!(
                normalized.as_str(),
                "LFT" | "APPT" | "INSIDE" | "RES" | "HAZ" | "TEMP" | "LTD" | "SORT" | "NOTIFY"
            ) {
                return Err("ltl_invalid_accessorial");
            }
            Ok(LtlAccessorialNormalized {
                code: normalized,
                label: clean_ltl_filter(accessorial.label),
            })
        })
        .collect()
}

fn normalize_billing_terms(value: Option<String>) -> Result<String, &'static str> {
    let Some(value) = clean_ltl_filter(value).map(|value| value.to_ascii_lowercase()) else {
        return Err("ltl_billing_terms_required");
    };
    match value.as_str() {
        "prepaid" | "collect" | "third_party" => Ok(value),
        _ => Err("ltl_billing_terms_required"),
    }
}

fn normalize_package_type(value: String) -> Result<String, &'static str> {
    let Some(value) = clean_ltl_filter(Some(value)).map(|value| value.to_ascii_lowercase()) else {
        return Err("ltl_freight_line_package_type_required");
    };
    match value.as_str() {
        "pallet" | "carton" | "crate" | "drum" | "bundle" | "roll" | "piece" => Ok(value),
        _ => Err("ltl_invalid_package_type"),
    }
}

fn normalize_freight_class(value: String) -> Result<String, &'static str> {
    let Some(value) = clean_ltl_filter(Some(value)) else {
        return Err("ltl_freight_line_class_required");
    };
    let allowed = [
        "50", "55", "60", "65", "70", "77.5", "85", "92.5", "100", "110", "125", "150", "175",
        "200", "250", "300", "400", "500",
    ];
    allowed
        .contains(&value.as_str())
        .then_some(value)
        .ok_or("ltl_invalid_freight_class")
}

fn validate_ltl_dimensions(
    length_in: Option<f64>,
    width_in: Option<f64>,
    height_in: Option<f64>,
) -> Result<(), &'static str> {
    for dimension in [length_in, width_in, height_in].into_iter().flatten() {
        if !dimension.is_finite() || dimension <= 0.0 || dimension > 636.0 {
            return Err("ltl_invalid_dimensions");
        }
    }
    Ok(())
}

fn validate_density_class(
    freight_class: &str,
    weight_lbs: f64,
    length_in: Option<f64>,
    width_in: Option<f64>,
    height_in: Option<f64>,
) -> Result<(), &'static str> {
    let (Some(length), Some(width), Some(height)) = (length_in, width_in, height_in) else {
        return Ok(());
    };
    let cubic_feet = (length * width * height) / 1728.0;
    if cubic_feet <= 0.0 {
        return Err("ltl_invalid_dimensions");
    }
    let density = weight_lbs / cubic_feet;
    let class_value = freight_class.parse::<f64>().unwrap_or(500.0);
    if density < 2.0 && class_value < 250.0 {
        return Err("ltl_class_density_mismatch");
    }
    Ok(())
}

fn date_to_utc_start(date: NaiveDate) -> DateTime<Utc> {
    Utc.from_utc_datetime(&date.and_hms_opt(0, 0, 0).expect("valid date start"))
}

fn ltl_freight_summary(request: &NormalizedLtlOrderCreateRequest) -> String {
    format!(
        "{} pieces, {:.2} lbs, {} pallets",
        request.total_pieces, request.total_weight_lbs, request.total_pallets
    )
}

fn ltl_default_document_types() -> &'static [&'static str] {
    &["BOL", "Rate confirmation", "Invoice"]
}

impl NormalizedLtlOrderUpdateRequest {
    fn has_changes(&self) -> bool {
        self.load_number.is_some()
            || self.clear_load_number
            || self.customer.is_some()
            || self.shipper.is_some()
            || self.consignee.is_some()
            || self.pickup_at.is_some()
            || self.delivery_eta_at.is_some()
            || self.origin.is_some()
            || self.destination.is_some()
            || self.freight_lines.is_some()
            || self.accessorials.is_some()
            || self.references.is_some()
            || self.billing_terms.is_some()
            || self.special_instructions.is_some()
            || self.clear_special_instructions
    }
}

fn ltl_update_changed_fields(
    before: &LtlOrderEditSnapshot,
    request: &NormalizedLtlOrderUpdateRequest,
) -> Vec<String> {
    let mut fields = Vec::new();
    if request.clear_load_number
        || request
            .load_number
            .as_ref()
            .is_some_and(|value| before.load_number.as_deref() != Some(value.as_str()))
    {
        fields.push("load_number".to_string());
    }
    if request
        .customer
        .as_ref()
        .is_some_and(|party| before.customer_name != party.name)
    {
        fields.push("customer".to_string());
    }
    if request
        .shipper
        .as_ref()
        .is_some_and(|party| before.shipper_name != party.name)
    {
        fields.push("shipper".to_string());
    }
    if request
        .consignee
        .as_ref()
        .is_some_and(|party| before.consignee_name != party.name)
    {
        fields.push("consignee".to_string());
    }
    if request
        .pickup_at
        .is_some_and(|pickup| before.pickup_at != Some(pickup))
    {
        fields.push("pickup_at".to_string());
    }
    if request
        .delivery_eta_at
        .is_some_and(|delivery| before.delivery_eta_at != Some(delivery))
    {
        fields.push("delivery_eta_at".to_string());
    }
    if request
        .origin
        .as_ref()
        .is_some_and(|origin| before.origin_name != origin.name)
    {
        fields.push("origin".to_string());
    }
    if request
        .destination
        .as_ref()
        .is_some_and(|destination| before.destination_name != destination.name)
    {
        fields.push("destination".to_string());
    }
    if request.freight_lines.is_some() {
        fields.push("freight_lines".to_string());
    }
    if request.references.is_some() {
        fields.push("references".to_string());
    }
    if request.accessorials.is_some() {
        fields.push("accessorials".to_string());
    }
    if request.billing_terms.is_some() {
        fields.push("billing_terms".to_string());
    }
    if request.special_instructions.is_some() || request.clear_special_instructions {
        fields.push("special_instructions".to_string());
    }
    fields
}

fn ltl_update_status_blocker(
    status: &str,
    tender_state: &str,
    billing_state: &str,
    claim_state: &str,
    has_locked_documents: bool,
    rate_state: &str,
) -> Option<&'static str> {
    if matches!(status, "closed" | "canceled") {
        return Some("ltl_update_terminal_state");
    }
    if matches!(tender_state, "queued" | "sent" | "accepted") {
        return Some("ltl_update_active_tender");
    }
    if matches!(billing_state, "handed_off" | "invoiced" | "closed") {
        return Some("ltl_update_billing_handoff");
    }
    if !matches!(claim_state, "none" | "closed" | "") {
        return Some("ltl_update_claim_open");
    }
    if has_locked_documents {
        return Some("ltl_update_documents_locked");
    }
    if rate_state == "expired" {
        return Some("ltl_update_expired_rate");
    }
    None
}

fn ltl_order_sort_sql(sort: Option<&str>) -> (&'static str, &'static str) {
    match sort.map(str::trim).unwrap_or_default() {
        "order_asc" => ("order_asc", "lower(order_number) asc"),
        "order_desc" => ("order_desc", "lower(order_number) desc"),
        "load_asc" => ("load_asc", "lower(load_number) asc nulls last"),
        "load_desc" => ("load_desc", "lower(load_number) desc nulls last"),
        "customer_asc" => ("customer_asc", "lower(customer_name) asc"),
        "customer_desc" => ("customer_desc", "lower(customer_name) desc"),
        "shipper_asc" => ("shipper_asc", "lower(shipper_name) asc"),
        "shipper_desc" => ("shipper_desc", "lower(shipper_name) desc"),
        "consignee_asc" => ("consignee_asc", "lower(consignee_name) asc"),
        "consignee_desc" => ("consignee_desc", "lower(consignee_name) desc"),
        "carrier_asc" => ("carrier_asc", "lower(carrier_name) asc nulls last"),
        "carrier_desc" => ("carrier_desc", "lower(carrier_name) desc nulls last"),
        "pickup_asc" => ("pickup_asc", "pickup_at asc nulls last"),
        "pickup_desc" => ("pickup_desc", "pickup_at desc nulls last"),
        "delivery_eta_asc" => ("delivery_eta_asc", "delivery_eta_at asc nulls last"),
        "delivery_eta_desc" => ("delivery_eta_desc", "delivery_eta_at desc nulls last"),
        "status_asc" => ("status_asc", "status asc, pickup_at asc nulls last"),
        "status_desc" => ("status_desc", "status desc, pickup_at desc nulls last"),
        "exception_asc" => ("exception_asc", "exception_state asc, updated_at desc"),
        "exception_desc" => ("exception_desc", "exception_state desc, updated_at desc"),
        "billing_asc" => ("billing_asc", "billing_state asc, updated_at desc"),
        "billing_desc" => ("billing_desc", "billing_state desc, updated_at desc"),
        _ => ("updated_desc", "updated_at desc"),
    }
}

fn normalize_ltl_lifecycle_transition(
    mut request: LtlLifecycleTransitionRequest,
) -> Result<LtlLifecycleTransitionRequest, &'static str> {
    request.next_status = request.next_status.trim().to_ascii_lowercase();
    if request.next_status.is_empty() {
        return Err("ltl_transition_invalid");
    }
    request.reason_code = clean_optional(&request.reason_code);
    request.reason_note = clean_optional(&request.reason_note);
    Ok(request)
}

fn ltl_transition_allowed(current: &str, next: &str) -> bool {
    matches!(
        (current, next),
        ("draft", "rated")
            | ("rated", "carrier_selected")
            | ("carrier_selected", "tendered")
            | ("tendered", "pickup_scheduled")
            | ("pickup_scheduled", "picked_up")
            | ("picked_up", "in_transit")
            | ("in_transit", "delivered")
            | ("delivered", "billing_ready")
            | ("delivered", "billing_hold")
            | ("billing_hold", "billing_ready")
            | ("billing_ready", "closed")
            | ("draft", "canceled")
            | ("rated", "canceled")
            | ("carrier_selected", "canceled")
            | ("tendered", "canceled")
            | ("pickup_scheduled", "canceled")
    )
}

fn ltl_transition_prerequisite_missing(
    snapshot: &LtlOrderExecutionSnapshot,
    next: &str,
) -> Option<&'static str> {
    match next {
        "rated"
            if !matches!(
                snapshot.rate_state.as_deref(),
                Some("rated" | "manual_override")
            ) =>
        {
            Some("ltl_transition_prerequisite_missing")
        }
        "carrier_selected"
            if snapshot
                .selected_carrier
                .as_deref()
                .unwrap_or("")
                .trim()
                .is_empty() =>
        {
            Some("ltl_transition_prerequisite_missing")
        }
        "tendered"
            if !matches!(
                snapshot.tender_state.as_deref(),
                Some("pending" | "queued" | "sent" | "accepted" | "retried")
            ) =>
        {
            Some("ltl_transition_prerequisite_missing")
        }
        "pickup_scheduled" if snapshot.confirmed_pickup_count == 0 => {
            Some("ltl_transition_prerequisite_missing")
        }
        "delivered" if snapshot.delivered_event_count == 0 => {
            Some("ltl_transition_prerequisite_missing")
        }
        "billing_ready" if !ltl_billing_readiness_blockers(snapshot).is_empty() => {
            Some("ltl_transition_prerequisite_missing")
        }
        "canceled"
            if matches!(snapshot.tender_state.as_deref(), Some("sent" | "accepted"))
                || snapshot.pod_document_count > 0
                || snapshot.delivered_event_count > 0 =>
        {
            Some("ltl_transition_prerequisite_missing")
        }
        _ => None,
    }
}

fn ltl_billing_readiness_blockers(snapshot: &LtlOrderExecutionSnapshot) -> Vec<String> {
    let mut blockers = Vec::new();
    if snapshot.pod_document_count == 0 {
        blockers.push("missing POD".to_string());
    }
    if snapshot.carrier_invoice_count == 0 {
        blockers.push("missing carrier invoice".to_string());
    }
    if !matches!(
        snapshot.rate_state.as_deref(),
        Some("rated" | "manual_override")
    ) {
        blockers.push("missing selected quote or rate".to_string());
    }
    if snapshot.unapproved_accessorial_count > 0 {
        blockers.push("unapproved accessorial".to_string());
    }
    if snapshot.unresolved_exception_count > 0 {
        blockers.push("unresolved exception".to_string());
    }
    if snapshot.open_claim_blocker_count > 0 {
        blockers.push("open claim blocker".to_string());
    }
    if snapshot.required_document_missing_count > 0 {
        blockers.push("missing required document".to_string());
    }
    blockers
}

fn ltl_manual_quote_output(
    row: LtlManualQuoteRow,
    can_view_financials: bool,
) -> LtlManualQuoteOutput {
    LtlManualQuoteOutput {
        id: row.id,
        carrier_id: row.carrier_id,
        carrier_name: row.carrier_name,
        service_level: row.service_level,
        linehaul_cents: can_view_financials.then_some(row.linehaul_cents),
        fuel_cents: can_view_financials.then_some(row.fuel_cents),
        accessorial_cents: can_view_financials.then_some(row.accessorial_cents),
        total_cost_cents: can_view_financials.then_some(row.total_cost_cents),
        customer_revenue_cents: can_view_financials.then_some(row.customer_revenue_cents),
        margin_cents: can_view_financials.then_some(row.margin_cents),
        expires_at: row.expires_at,
        transit_days: row.transit_days,
        notes: row.notes,
        quote_state: row.quote_state,
        selected_at: row.selected_at,
        created_by: row.created_by,
        created_at: row.created_at,
        redacted_fields: if can_view_financials {
            Vec::new()
        } else {
            vec![
                "linehaul_cents",
                "fuel_cents",
                "accessorial_cents",
                "total_cost_cents",
                "customer_revenue_cents",
                "margin_cents",
            ]
        },
    }
}

fn redact_ltl_audit_event(mut row: LtlAuditEventRow) -> LtlAuditEventRow {
    row.before_snapshot = row.before_snapshot.map(redact_ltl_value);
    row.after_snapshot = row.after_snapshot.map(redact_ltl_value);
    row.metadata = redact_ltl_value(row.metadata);
    row
}

fn redact_ltl_value(value: Value) -> Value {
    match value {
        Value::Object(mut map) => {
            for key in [
                "raw_provider_payload",
                "private_pricing_strategy",
                "credentials",
                "tokens",
                "secrets",
                "restricted_margin",
                "private_notes",
                "sql_error",
                "stack_trace",
                "database_url",
            ] {
                if map.contains_key(key) {
                    map.insert(key.to_string(), Value::String("redacted".to_string()));
                }
            }
            Value::Object(
                map.into_iter()
                    .map(|(key, value)| (key, redact_ltl_value(value)))
                    .collect(),
            )
        }
        Value::Array(values) => Value::Array(values.into_iter().map(redact_ltl_value).collect()),
        other => other,
    }
}

fn ltl_tender_state_allowed(state: &str) -> bool {
    matches!(
        state,
        "pending"
            | "sent"
            | "accepted"
            | "rejected"
            | "failed"
            | "retried"
            | "canceled"
            | "expired"
    )
}

fn normalize_ltl_document_type(value: &str) -> Result<String, Response> {
    let value = clean_required(value, "ltl_document_type_required")?.to_ascii_lowercase();
    let normalized = match value.as_str() {
        "bol" | "bill_of_lading" => "bol",
        "label" | "labels" | "shipping_label" => "shipping_label",
        "pod" | "delivery_receipt" => "pod",
        "carrier_invoice" | "invoice" => "carrier_invoice",
        "accessorial_evidence" | "accessorial" => "accessorial_evidence",
        _ => {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "ltl_document_type_invalid",
            ))
        }
    };
    Ok(normalized.to_string())
}

fn ltl_tracking_event_type_allowed(event_type: &str) -> bool {
    matches!(
        event_type,
        "pickup_scheduled"
            | "picked_up"
            | "terminal_arrival"
            | "terminal_departure"
            | "in_transit"
            | "out_for_delivery"
            | "delivery_attempted"
            | "delivered"
            | "exception"
            | "pod_received"
    )
}

fn ltl_tracking_status_for_event(event_type: &str) -> &'static str {
    match event_type {
        "pickup_scheduled" | "picked_up" => "pickup",
        "terminal_arrival" | "terminal_departure" => "terminal",
        "out_for_delivery" => "out_for_delivery",
        "delivered" | "pod_received" => "delivered",
        "exception" | "delivery_attempted" => "exception",
        _ => "in_transit",
    }
}

fn ltl_provider_redacted_fields() -> Vec<&'static str> {
    vec![
        "credential_secret_ref",
        "raw_provider_payload",
        "raw_edi_payload",
        "api_token",
        "authorization",
        "cookies",
        "provider_secret",
        "account_mapping_private_fields",
        "document_contents",
        "unsafe_scan_payload",
        "pricing_internals",
        "margin",
    ]
}

fn ltl_provider_key(value: &Option<String>) -> Result<String, Response> {
    let value = clean_optional(value)
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_provider_required"))?;
    let normalized = value
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '.')
        .collect::<String>();
    if normalized.is_empty() || normalized.len() > 80 {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_provider_key_invalid",
        ));
    }
    Ok(normalized)
}

fn ltl_provider_secret_reference(value: &Option<String>) -> Result<Option<String>, Response> {
    let Some(reference) = clean_optional(value) else {
        return Ok(None);
    };
    let lower = reference.to_ascii_lowercase();
    if lower.contains("begin private key")
        || lower.contains("password=")
        || lower.contains("bearer ")
        || lower.starts_with("sk_")
        || lower.starts_with("pk_")
        || reference.contains('\n')
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_provider_secret_forbidden",
        ));
    }
    let allowed_reference = lower.starts_with("secret:")
        || lower.starts_with("sm://")
        || lower.starts_with("vault:")
        || lower.starts_with("ibm-secrets-manager:")
        || lower.starts_with("kms:")
        || lower.starts_with("arn:aws:secretsmanager:");
    if !allowed_reference || reference.len() > 256 {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_provider_secret_reference_invalid",
        ));
    }
    Ok(Some(reference))
}

fn ltl_provider_credential_state(
    request: &LtlProviderGovernanceRequest,
    existing: Option<&LtlProviderAccountRow>,
    operation_type: &str,
) -> Result<String, Response> {
    let default = if operation_type == "credentials_validated" {
        "valid"
    } else if request
        .credential_secret_ref
        .as_ref()
        .and_then(|value| clean_opt(value))
        .is_some()
    {
        "valid"
    } else {
        existing
            .map(|row| row.credential_state.as_str())
            .unwrap_or("missing")
    };
    let state = clean_optional(&request.credential_state)
        .unwrap_or_else(|| default.to_string())
        .to_ascii_lowercase();
    if matches!(
        state.as_str(),
        "missing" | "valid" | "invalid" | "expired" | "revoked" | "rotation_required"
    ) {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_provider_credential_state_invalid",
        ))
    }
}

fn ltl_provider_capability_state(
    request: &LtlProviderGovernanceRequest,
    existing: Option<&LtlProviderAccountRow>,
    operation_type: &str,
) -> Result<String, Response> {
    let default = if operation_type == "capabilities_upserted" {
        "enabled"
    } else {
        existing
            .map(|row| row.capability_state.as_str())
            .unwrap_or("unknown")
    };
    let state = clean_optional(&request.capability_state)
        .unwrap_or_else(|| default.to_string())
        .to_ascii_lowercase();
    if matches!(
        state.as_str(),
        "unknown" | "enabled" | "disabled" | "partial"
    ) {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_provider_capability_state_invalid",
        ))
    }
}

fn ltl_provider_health_state(
    request: &LtlProviderGovernanceRequest,
    existing: Option<&LtlProviderAccountRow>,
    operation_type: &str,
) -> Result<String, Response> {
    let default = match operation_type {
        "outage_recorded" => "outage",
        "maintenance_window_recorded" => "maintenance",
        "credentials_validated" => "healthy",
        _ => existing
            .map(|row| row.health_state.as_str())
            .unwrap_or("unknown"),
    };
    let state = clean_optional(&request.health_state)
        .unwrap_or_else(|| default.to_string())
        .to_ascii_lowercase();
    if matches!(
        state.as_str(),
        "unknown" | "healthy" | "degraded" | "outage" | "maintenance" | "disabled"
    ) {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_provider_health_state_invalid",
        ))
    }
}

fn ltl_provider_outage_state(
    request: &LtlProviderGovernanceRequest,
    existing: Option<&LtlProviderAccountRow>,
    operation_type: &str,
) -> Result<String, Response> {
    let default = if operation_type == "outage_recorded" {
        "active"
    } else {
        existing
            .map(|row| row.outage_state.as_str())
            .unwrap_or("clear")
    };
    let state = clean_optional(&request.outage_state)
        .unwrap_or_else(|| default.to_string())
        .to_ascii_lowercase();
    if matches!(
        state.as_str(),
        "clear" | "active" | "resolved" | "monitoring"
    ) {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_provider_outage_state_invalid",
        ))
    }
}

fn ltl_provider_capability_payload(
    requested: Option<&Value>,
    existing: Option<&LtlProviderAccountRow>,
) -> Result<Value, Response> {
    let mut map = serde_json::Map::new();
    for key in [
        "rating",
        "tendering",
        "pickup",
        "tracking",
        "documents",
        "labels",
        "invoice",
        "claims",
        "cancellation",
    ] {
        let inherited = existing
            .and_then(|row| row.capabilities.get(key))
            .and_then(Value::as_bool)
            .unwrap_or(true);
        map.insert(key.to_string(), Value::Bool(inherited));
    }
    if let Some(Value::Object(requested)) = requested {
        if ltl_provider_payload_contains_secret(&Value::Object(requested.clone())) {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "ltl_provider_payload_secret_forbidden",
            ));
        }
        for (key, value) in requested {
            if !map.contains_key(key) {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "ltl_provider_capability_invalid",
                ));
            }
            let Some(value) = value.as_bool() else {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "ltl_provider_capability_invalid",
                ));
            };
            map.insert(key.clone(), Value::Bool(value));
        }
    } else if requested.is_some() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_provider_capabilities_invalid",
        ));
    }
    Ok(Value::Object(map))
}

fn ltl_provider_payload_contains_secret(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.iter().any(|(key, value)| {
            let key = key.to_ascii_lowercase();
            key.contains("secret")
                || key.contains("password")
                || key.contains("token")
                || key.contains("authorization")
                || key.contains("cookie")
                || key.contains("api_key")
                || ltl_provider_payload_contains_secret(value)
        }),
        Value::Array(values) => values.iter().any(ltl_provider_payload_contains_secret),
        Value::String(value) => {
            let lower = value.to_ascii_lowercase();
            lower.contains("begin private key")
                || lower.starts_with("bearer ")
                || lower.starts_with("sk_")
                || lower.contains("password=")
        }
        _ => false,
    }
}

fn ltl_provider_payload_hash(value: &Value) -> String {
    let mut hasher = Sha256::new();
    hasher.update(serde_json::to_vec(value).unwrap_or_default());
    format!("{:x}", hasher.finalize())
}

fn ltl_provider_signature_state(
    route: &str,
    request: &LtlProviderOperationRequest,
) -> Result<&'static str, Response> {
    let signature = clean_optional(&request.signature);
    let required = route.contains("/providers/webhooks/");
    let Some(signature) = signature else {
        return if required {
            Err(api_error(
                StatusCode::BAD_REQUEST,
                "ltl_provider_webhook_signature_required",
            ))
        } else {
            Ok("not_required")
        };
    };
    let valid = signature.starts_with("sha256=")
        || signature.starts_with("v1=")
        || (signature.len() >= 32 && signature.chars().all(|ch| ch.is_ascii_hexdigit()));
    if valid {
        Ok("verified")
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_provider_webhook_signature_invalid",
        ))
    }
}

fn ltl_provider_tracking_event_type(
    operation_type: &str,
    request: &LtlProviderOperationRequest,
) -> Result<Option<String>, Response> {
    let requested = clean_optional(&request.event_type).unwrap_or_else(|| match operation_type {
        "pod_ingested" => "pod_received".to_string(),
        "document_ingested" | "label_ingested" => "in_transit".to_string(),
        "status_reconciled" | "provider_event_ingested" | "provider_webhook_ingested" => {
            clean_optional(&request.provider_response_state)
                .unwrap_or_else(|| "in_transit".to_string())
        }
        _ => "in_transit".to_string(),
    });
    let normalized = match requested
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "pickup" | "pickup_scheduled" | "appointment_scheduled" => "pickup_scheduled",
        "picked_up" | "pickup_complete" => "picked_up",
        "terminal_arrival" | "arrived_terminal" => "terminal_arrival",
        "terminal_departure" | "departed_terminal" => "terminal_departure",
        "transit" | "in_transit" => "in_transit",
        "out_for_delivery" => "out_for_delivery",
        "delivery_attempted" | "attempted" => "delivery_attempted",
        "delivered" => "delivered",
        "exception" | "failed" | "refused" => "exception",
        "pod" | "pod_received" | "proof_of_delivery" => "pod_received",
        _ => {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "ltl_provider_event_type_invalid",
            ))
        }
    };
    Ok(Some(normalized.to_string()))
}

fn ltl_provider_failure_class(
    operation_type: &str,
    request: &LtlProviderOperationRequest,
) -> Result<Option<String>, Response> {
    let default = if matches!(
        operation_type,
        "retry_previewed" | "retry_executed" | "provider_operation_replayed"
    ) {
        Some("retryable".to_string())
    } else {
        None
    };
    let Some(value) = clean_optional(&request.failure_class).or(default) else {
        return Ok(None);
    };
    let value = value.to_ascii_lowercase().replace([' ', '-'], "_");
    if matches!(
        value.as_str(),
        "retryable"
            | "non_retryable"
            | "credential_failure"
            | "validation_failure"
            | "provider_outage"
            | "duplicate"
            | "stale_order"
            | "tenant_mismatch"
            | "manual_recovery_required"
    ) {
        Ok(Some(value))
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_provider_failure_class_invalid",
        ))
    }
}

fn ltl_provider_operation_state(
    operation_type: &str,
    request: &LtlProviderOperationRequest,
) -> Result<String, Response> {
    let default = match operation_type {
        "tender_acknowledged" => "accepted",
        "tender_rejected" => "rejected",
        "tender_canceled" => "canceled",
        "tender_timeout" => "timeout",
        "tender_status_reconciled" | "status_reconciled" => "reconciled",
        "dead_lettered" => "dead_letter",
        "manual_recovery_recorded" => "manual_recovery",
        "document_ingested"
        | "label_ingested"
        | "pod_ingested"
        | "provider_event_ingested"
        | "provider_webhook_ingested"
        | "provider_polling_recorded"
        | "tracking_sync_recorded" => "ingested",
        "retry_previewed" => "queued",
        "provider_incident_recorded" => "accepted",
        _ => "sent",
    };
    let state = clean_optional(&request.operation_state)
        .unwrap_or_else(|| default.to_string())
        .to_ascii_lowercase();
    if matches!(
        state.as_str(),
        "queued"
            | "sent"
            | "accepted"
            | "rejected"
            | "failed"
            | "retryable"
            | "dead_letter"
            | "manual_recovery"
            | "canceled"
            | "timeout"
            | "reconciled"
            | "ingested"
            | "quarantined"
            | "duplicate"
            | "skipped"
    ) {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_provider_operation_state_invalid",
        ))
    }
}

fn ltl_provider_duplicate_key(
    provider_key: &str,
    family: &str,
    operation_type: &str,
    request: &LtlProviderOperationRequest,
) -> Option<String> {
    let reference = clean_optional(&request.provider_event_id)
        .or_else(|| clean_optional(&request.provider_request_id))
        .or_else(|| clean_optional(&request.provider_correlation_id))?;
    Some(format!(
        "{provider_key}:{family}:{operation_type}:{reference}"
    ))
}

fn ltl_provider_operation_requires_valid_credentials(operation_type: &str) -> bool {
    !matches!(
        operation_type,
        "retry_previewed"
            | "dead_lettered"
            | "manual_recovery_recorded"
            | "provider_incident_recorded"
    )
}

fn ltl_provider_capability_allowed(
    account: &LtlProviderAccountRow,
    family: &str,
    operation_type: &str,
) -> bool {
    if account.capability_state == "disabled" {
        return false;
    }
    let key = match (family, operation_type) {
        ("tender_dispatch", _) => "tendering",
        ("tracking", _) | ("status", _) | ("webhook", _) => "tracking",
        ("document", "label_ingested") => "labels",
        ("document", _) => "documents",
        ("retry", _) => "tendering",
        ("incident", _) => return true,
        _ => "tendering",
    };
    account
        .capabilities
        .get(key)
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn ltl_provider_outage_blocks(account: &LtlProviderAccountRow, operation_type: &str) -> bool {
    if matches!(
        operation_type,
        "dead_lettered" | "manual_recovery_recorded" | "provider_incident_recorded"
    ) {
        return false;
    }
    matches!(account.health_state.as_str(), "outage" | "disabled")
        || account.outage_state == "active"
}

fn ltl_provider_is_event_ingestion(family: &str, operation_type: &str) -> bool {
    matches!(family, "tracking" | "status" | "webhook" | "document")
        || matches!(operation_type, "pod_ingested")
}

fn ltl_provider_tender_state(
    operation_type: &str,
    request: &LtlProviderOperationRequest,
) -> String {
    let provider_state = clean_optional(&request.provider_response_state)
        .unwrap_or_default()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    match operation_type {
        "tender_acknowledged" => "accepted",
        "tender_rejected" => "rejected",
        "tender_canceled" => "canceled",
        "tender_timeout" => "failed",
        "api_tender_retried" => "retried",
        "tender_status_reconciled" if provider_state == "accepted" => "accepted",
        "tender_status_reconciled" if provider_state == "rejected" => "rejected",
        "tender_status_reconciled" if provider_state == "canceled" => "canceled",
        "tender_status_reconciled" if provider_state == "failed" => "failed",
        "edi_dispatch" | "edi_204_sent" | "api_tender_sent" => "sent",
        _ => "queued",
    }
    .to_string()
}

fn ltl_provider_document_type(
    operation_type: &str,
    request: &LtlProviderOperationRequest,
) -> Result<String, Response> {
    if operation_type == "label_ingested" {
        return Ok("shipping_label".to_string());
    }
    if operation_type == "pod_ingested" {
        return Ok("pod".to_string());
    }
    let value = clean_optional(&request.document_type).unwrap_or_else(|| "bol".to_string());
    normalize_ltl_document_type(&value)
}

fn ltl_provider_operation_blockers(state: &str, failure_class: Option<&str>) -> Vec<String> {
    let mut blockers = Vec::new();
    if matches!(state, "rejected" | "failed" | "dead_letter" | "timeout") {
        blockers.push(format!("provider_operation_{state}"));
    }
    if let Some(failure_class) = failure_class {
        if matches!(
            failure_class,
            "credential_failure"
                | "provider_outage"
                | "validation_failure"
                | "manual_recovery_required"
        ) {
            blockers.push(format!("provider_failure_{failure_class}"));
        }
    }
    blockers
}

fn ltl_correlation_id(headers: &HeaderMap) -> String {
    headers
        .get("x-correlation-id")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| Uuid::new_v4().to_string())
}

fn clean_required(value: &str, code: &'static str) -> Result<String, Response> {
    clean_opt(value).ok_or_else(|| api_error(StatusCode::BAD_REQUEST, code))
}

fn clean_optional(value: &Option<String>) -> Option<String> {
    value.as_deref().and_then(clean_opt)
}

fn clean_opt(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

fn value_uuid(value: &Value, key: &str, code: &'static str) -> Result<Uuid, Response> {
    value
        .get(key)
        .and_then(Value::as_str)
        .and_then(|value| Uuid::parse_str(value).ok())
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, code))
}

fn non_negative_cents(value: i64, code: &'static str) -> Result<i64, Response> {
    if value < 0 {
        Err(api_error(StatusCode::BAD_REQUEST, code))
    } else {
        Ok(value)
    }
}

fn ltl_quote_provider_state(request: &LtlQuoteLifecycleRequest) -> Result<String, Response> {
    let provider = clean_optional(&request.provider)
        .unwrap_or_else(|| "local".to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    match provider.as_str() {
        "none" | "disabled" | "unavailable" | "failed" => Err(api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "ltl_quote_provider_unavailable",
        )),
        "local" | "saber_ltl_tariff" | "requested" | "available" | "partial" => {
            Ok(if provider == "saber_ltl_tariff" {
                "available".to_string()
            } else {
                provider
            })
        }
        _ => Ok("requested".to_string()),
    }
}

fn ltl_quote_approval_state(request: &LtlQuoteLifecycleRequest) -> Result<String, Response> {
    let approval = clean_optional(&request.customer_approval)
        .unwrap_or_else(|| "not_required".to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    match approval.as_str() {
        "not_required" | "pending" | "approved" => Ok(approval),
        "rejected" => Err(api_error(
            StatusCode::CONFLICT,
            "ltl_quote_customer_unapproved",
        )),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_quote_customer_approval_invalid",
        )),
    }
}

fn ltl_quote_redacted_field_names() -> Vec<&'static str> {
    vec![
        "private_pricing_strategy",
        "provider_payloads",
        "customer_rate_rules",
        "margin",
        "credential_material",
    ]
}

fn ltl_quote_redacted_fields(user: &AuthUser) -> Vec<&'static str> {
    if can_view_ltl_financials(user) {
        vec![
            "private_pricing_strategy",
            "provider_payloads",
            "credential_material",
        ]
    } else {
        ltl_quote_redacted_field_names()
    }
}

fn ltl_quote_audit_action(next_state: &str) -> &'static str {
    match next_state {
        "selected" => "select",
        "expired" => "expire",
        "rejected" => "reject",
        "requote" => "requote",
        _ => "compare",
    }
}

fn ltl_pickup_timezone(request: &LtlPickupExecutionRequest) -> Result<String, Response> {
    let timezone =
        clean_optional(&request.timezone).unwrap_or_else(|| "America/New_York".to_string());
    if timezone.len() > 64
        || !(timezone == "UTC"
            || timezone.contains('/')
            || timezone.starts_with("Etc/")
            || timezone.starts_with("GMT"))
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_pickup_timezone_invalid",
        ));
    }
    Ok(timezone)
}

fn ltl_pickup_request_blocker(
    event_type: &str,
    request: &LtlPickupExecutionRequest,
) -> Option<&'static str> {
    if request
        .appointment_window_end
        .zip(request.appointment_window_start)
        .is_some_and(|(end, start)| end < start)
    {
        return Some("ltl_pickup_window_invalid");
    }
    match event_type {
        "request" | "reschedule" => {
            if request.appointment_at.is_none() && request.appointment_window_start.is_none() {
                Some("ltl_pickup_window_required")
            } else {
                None
            }
        }
        "confirm" => clean_optional(&request.confirmation_number)
            .is_none()
            .then_some("ltl_pickup_confirmation_required"),
        "missed" | "exceptions" => clean_optional(&request.reason)
            .is_none()
            .then_some("ltl_pickup_reason_required"),
        "documents" => {
            if request.document_id.is_none() && clean_optional(&request.document_type).is_none() {
                Some("ltl_pickup_document_required")
            } else {
                None
            }
        }
        "dock_event" => clean_optional(&request.dock_event_type)
            .is_none()
            .then_some("ltl_pickup_dock_event_required"),
        _ => None,
    }
}

fn ltl_pickup_event_state(event_type: &str) -> &'static str {
    match event_type {
        "request" => "scheduled",
        "confirm" => "confirmed",
        "dock_ready" => "recorded",
        "missed" => "missed",
        "reschedule" => "rescheduled",
        "documents" | "manifest" | "appointment_link" => "linked",
        "signoff" => "signed",
        "exceptions" | "dock_event" => "exception",
        _ => "recorded",
    }
}

fn ltl_accessorial_control_code(
    request: &LtlAccessorialControlRequest,
    existing: Option<&LtlAccessorialControlRow>,
) -> Result<String, Response> {
    let code = clean_optional(&request.accessorial_code)
        .or_else(|| existing.map(|row| row.accessorial_code.clone()))
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_accessorial_code_invalid"))?
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if !ltl_accessorial_code_allowed(&code) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_accessorial_code_invalid",
        ));
    }
    Ok(code)
}

fn ltl_accessorial_code_allowed(code: &str) -> bool {
    matches!(
        code,
        "liftgate"
            | "residential"
            | "inside_pickup"
            | "inside_delivery"
            | "limited_access"
            | "appointment"
            | "sort_seg"
            | "detention"
            | "reweigh"
            | "reclass"
            | "redelivery"
            | "storage"
            | "notification"
            | "fuel"
            | "guaranteed_service_failure"
            | "manual"
    )
}

fn ltl_accessorial_label(code: &str) -> &'static str {
    match code {
        "liftgate" => "Liftgate",
        "residential" => "Residential",
        "inside_pickup" => "Inside pickup",
        "inside_delivery" => "Inside delivery",
        "limited_access" => "Limited access",
        "appointment" => "Appointment",
        "sort_seg" => "Sort and segregate",
        "detention" => "Detention",
        "reweigh" => "Reweigh",
        "reclass" => "Reclass",
        "redelivery" => "Redelivery",
        "storage" => "Storage",
        "notification" => "Notification",
        "fuel" => "Fuel",
        "guaranteed_service_failure" => "Guaranteed service failure",
        "manual" => "Manual",
        _ => "Accessorial",
    }
}

fn ltl_accessorial_control_state(
    operation_type: &str,
    request: &LtlAccessorialControlRequest,
    existing: Option<&LtlAccessorialControlRow>,
) -> Result<String, Response> {
    let default = match operation_type {
        "accessorial_approved" => "approved",
        "accessorial_rejected" => "rejected",
        "accessorial_disputed" => "disputed",
        "accessorial_provider_evidence_recorded" => "provider_evidence",
        "accessorial_billing_handoff_recorded" => "billing_ready",
        "accessorial_evidence_uploaded" => existing
            .map(|row| row.accessorial_state.as_str())
            .unwrap_or("requested"),
        _ => "requested",
    };
    let state = clean_optional(&request.accessorial_state)
        .unwrap_or_else(|| default.to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(
        state.as_str(),
        "requested"
            | "approved"
            | "rejected"
            | "disputed"
            | "billed"
            | "customer_visible"
            | "provider_evidence"
            | "billing_ready"
            | "blocked"
    ) {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_accessorial_state_invalid",
        ))
    }
}

fn ltl_accessorial_billing_handoff_state(
    operation_type: &str,
    request: &LtlAccessorialControlRequest,
    existing: Option<&LtlAccessorialControlRow>,
) -> Result<String, Response> {
    let default = if operation_type == "accessorial_billing_handoff_recorded" {
        "handed_off"
    } else {
        existing
            .map(|row| row.billing_handoff_state.as_str())
            .unwrap_or("not_ready")
    };
    let state = clean_optional(&request.billing_handoff_state)
        .unwrap_or_else(|| default.to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(
        state.as_str(),
        "not_ready" | "ready" | "handed_off" | "blocked"
    ) {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_accessorial_billing_state_invalid",
        ))
    }
}

fn ltl_accessorial_control_blockers(
    operation_type: &str,
    accessorial_code: &str,
    accessorial_state: &str,
    billing_handoff_state: &str,
    customer_visible: bool,
    request: &LtlAccessorialControlRequest,
    existing: Option<&LtlAccessorialControlRow>,
) -> Result<Vec<String>, Response> {
    let mut blockers = Vec::new();
    let has_evidence = ltl_accessorial_request_has_evidence(request)
        || existing
            .map(|row| ltl_json_has_evidence(&row.evidence))
            .unwrap_or(false);
    if ltl_accessorial_evidence_required(accessorial_code)
        && matches!(
            accessorial_state,
            "approved" | "billing_ready" | "billed" | "customer_visible"
        )
        && !has_evidence
    {
        blockers.push("ltl_accessorial_evidence_required".to_string());
    }
    if matches!(
        operation_type,
        "accessorial_rejected" | "accessorial_disputed"
    ) && clean_optional(&request.reason)
        .or_else(|| clean_optional(&request.dispute_reason))
        .is_none()
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_accessorial_reason_required",
        ));
    }
    if customer_visible && request.redaction_applied != Some(true) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_accessorial_redaction_required",
        ));
    }
    if billing_handoff_state == "handed_off" && accessorial_state != "approved" {
        blockers.push("ltl_accessorial_approval_required".to_string());
    }
    if billing_handoff_state == "handed_off" && !has_evidence {
        blockers.push("ltl_accessorial_evidence_required".to_string());
    }
    blockers.sort();
    blockers.dedup();
    Ok(blockers)
}

fn ltl_accessorial_evidence_required(code: &str) -> bool {
    matches!(
        code,
        "detention"
            | "reweigh"
            | "reclass"
            | "redelivery"
            | "storage"
            | "sort_seg"
            | "guaranteed_service_failure"
            | "manual"
    )
}

fn ltl_accessorial_request_has_evidence(request: &LtlAccessorialControlRequest) -> bool {
    request
        .evidence_document_ids
        .as_ref()
        .is_some_and(|ids| !ids.is_empty())
        || request
            .photo_ids
            .as_ref()
            .is_some_and(|ids| !ids.is_empty())
        || request
            .provider_evidence
            .as_ref()
            .is_some_and(ltl_json_has_evidence)
        || request.evidence.as_ref().is_some_and(ltl_json_has_evidence)
}

fn ltl_json_has_evidence(value: &Value) -> bool {
    match value {
        Value::Object(map) => !map.is_empty(),
        Value::Array(values) => !values.is_empty(),
        Value::String(value) => !value.trim().is_empty(),
        Value::Null => false,
        _ => true,
    }
}

fn ltl_accessorial_control_evidence(
    operation_type: &str,
    request: &LtlAccessorialControlRequest,
    evidence_input: &Value,
    provider_evidence: &Value,
) -> Value {
    redact_ltl_value(json!({
        "operation_type": operation_type,
        "accessorial_code": request.accessorial_code,
        "accessorial_cents": request.accessorial_cents,
        "evidence_document_ids": request.evidence_document_ids,
        "photo_ids": request.photo_ids,
        "provider_key": request.provider_key,
        "provider_evidence": provider_evidence,
        "customer_visible": request.customer_visible,
        "redaction_applied": request.redaction_applied,
        "approval_state": request.approval_state,
        "approved_by": request.approved_by,
        "dispute_reason": request.dispute_reason,
        "operator_evidence": evidence_input,
        "raw_provider_payload": "redacted",
        "private_notes": "redacted",
        "restricted_margin": "redacted",
    }))
}

fn ltl_accessorial_redacted_fields() -> Vec<&'static str> {
    vec![
        "provider_evidence",
        "raw_provider_payload",
        "internal_dispute_notes",
        "carrier_cost",
        "customer_sell",
        "margin",
        "private_billing_rules",
        "private_notes",
        "credentials",
        "tokens",
    ]
}

fn ltl_billing_terms_for_control(
    control_type: &str,
    request: &LtlBillingControlRequest,
) -> Result<Option<String>, Response> {
    let default = if control_type == "third_party_billing" {
        Some("third_party".to_string())
    } else {
        None
    };
    let Some(terms) = clean_optional(&request.billing_terms).or(default) else {
        return Ok(None);
    };
    let normalized = terms.to_ascii_lowercase().replace([' ', '-'], "_");
    if matches!(normalized.as_str(), "prepaid" | "collect" | "third_party") {
        Ok(Some(normalized))
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_billing_terms_invalid",
        ))
    }
}

fn ltl_billing_validation_state(control_type: &str, request: &LtlBillingControlRequest) -> String {
    clean_optional(&request.approval_state)
        .filter(|_| control_type == "billing_account_approval")
        .map(|_| "approved".to_string())
        .unwrap_or_else(|| {
            if control_type == "terms_override" {
                "overridden".to_string()
            } else {
                "valid".to_string()
            }
        })
}

fn ltl_billing_approval_state(
    control_type: &str,
    request: &LtlBillingControlRequest,
) -> Result<String, Response> {
    let default = if control_type == "billing_account_approval" {
        "approved"
    } else {
        "not_required"
    };
    let state = clean_optional(&request.approval_state)
        .unwrap_or_else(|| default.to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(
        state.as_str(),
        "not_required" | "pending" | "approved" | "rejected"
    ) {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_billing_approval_state_invalid",
        ))
    }
}

fn ltl_billing_control_blockers(
    control_type: &str,
    request: &LtlBillingControlRequest,
    billing_terms: Option<&str>,
) -> Result<Vec<String>, Response> {
    let mut blockers = Vec::new();
    if request.restricted_note_redacted == Some(false) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_billing_restricted_note_redaction_required",
        ));
    }
    if matches!(billing_terms, Some("third_party")) {
        if clean_optional(&request.billing_account).is_none() {
            blockers.push("ltl_billing_account_required".to_string());
        }
        if clean_optional(&request.third_party_payer).is_none() {
            blockers.push("ltl_third_party_payer_required".to_string());
        }
        if request.customer_authorized != Some(true) {
            blockers.push("ltl_billing_customer_authorization_required".to_string());
        }
    }
    if request.carrier_billing_required == Some(true)
        && clean_optional(&request.billing_account).is_none()
    {
        blockers.push("ltl_billing_account_required".to_string());
    }
    if matches!(control_type, "billing_validation" | "third_party_billing")
        && clean_optional(&request.invoice_recipient).is_none()
    {
        blockers.push("ltl_billing_invoice_recipient_required".to_string());
    }
    if matches!(control_type, "billing_validation" | "third_party_billing")
        && clean_optional(&request.remittance_profile).is_none()
    {
        blockers.push("ltl_billing_remittance_profile_required".to_string());
    }
    if control_type == "billing_account_approval"
        && (clean_optional(&request.approved_by).is_none()
            || request
                .approval_state
                .as_ref()
                .map(|state| state.to_ascii_lowercase())
                .as_deref()
                != Some("approved"))
    {
        blockers.push("ltl_billing_approval_required".to_string());
    }
    if control_type == "terms_override" && clean_optional(&request.override_reason).is_none() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_billing_override_reason_required",
        ));
    }
    if control_type == "tax_surcharge" {
        if clean_optional(&request.tax_jurisdiction).is_none() {
            blockers.push("ltl_billing_tax_jurisdiction_required".to_string());
        }
        let visibility = clean_optional(&request.surcharge_visibility)
            .unwrap_or_else(|| "restricted".to_string())
            .to_ascii_lowercase();
        if !matches!(
            visibility.as_str(),
            "internal" | "customer_visible" | "restricted"
        ) {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "ltl_billing_surcharge_visibility_invalid",
            ));
        }
    }
    if control_type == "currency" && ltl_currency_code(&request.currency)?.is_none() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_billing_currency_invalid",
        ));
    }
    if control_type == "billing_contact" && clean_optional(&request.billing_contact_email).is_none()
    {
        blockers.push("ltl_billing_contact_required".to_string());
    }
    blockers.sort();
    blockers.dedup();
    Ok(blockers)
}

fn ltl_currency_code(value: &Option<String>) -> Result<Option<String>, Response> {
    let Some(currency) = clean_optional(value) else {
        return Ok(None);
    };
    let normalized = currency.trim().to_ascii_uppercase();
    if normalized.len() == 3 && normalized.chars().all(|ch| ch.is_ascii_alphabetic()) {
        Ok(Some(normalized))
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_billing_currency_invalid",
        ))
    }
}

fn ltl_billing_control_evidence(
    control_type: &str,
    request: &LtlBillingControlRequest,
    evidence_input: &Value,
) -> Value {
    redact_ltl_value(json!({
        "control_type": control_type,
        "billing_terms": request.billing_terms,
        "payer": request.payer,
        "billing_account": "redacted",
        "third_party_payer": request.third_party_payer,
        "customer_authorized": request.customer_authorized,
        "carrier_billing_required": request.carrier_billing_required,
        "invoice_recipient": request.invoice_recipient,
        "remittance_profile": request.remittance_profile,
        "tax_jurisdiction": request.tax_jurisdiction,
        "surcharge_visibility": request.surcharge_visibility,
        "currency": request.currency,
        "billing_contact_name": request.billing_contact_name,
        "billing_contact_email": request.billing_contact_email,
        "restricted_note_redacted": request.restricted_note_redacted,
        "approval_state": request.approval_state,
        "approved_by": request.approved_by,
        "override_reason": request.override_reason,
        "operator_evidence": evidence_input,
        "private_notes": "redacted",
        "raw_provider_payload": "redacted",
    }))
}

fn ltl_billing_redacted_fields() -> Vec<&'static str> {
    vec![
        "billing_account",
        "remittance_profile",
        "restricted_billing_notes",
        "private_customer_contract",
        "carrier_billing_rules",
        "tax_profile",
        "surcharge_internals",
        "raw_provider_payload",
        "private_notes",
    ]
}

fn ltl_customer_billing_handoff_blockers_from_rows(rows: &[LtlBillingControlRow]) -> Vec<String> {
    let mut blockers = Vec::new();
    let third_party = rows
        .iter()
        .find(|row| row.control_type == "third_party_billing");
    let validation = rows
        .iter()
        .find(|row| row.control_type == "billing_validation");
    let approval = rows
        .iter()
        .find(|row| row.control_type == "billing_account_approval");
    let customer_rule = rows
        .iter()
        .find(|row| row.control_type == "customer_billing_rule");
    let contact = rows
        .iter()
        .find(|row| row.control_type == "billing_contact");

    if third_party.is_none() && customer_rule.is_none() {
        blockers.push("ltl_billing_account_required".to_string());
    }
    if let Some(row) = third_party {
        if row.billing_terms.as_deref() == Some("third_party") {
            if row
                .billing_account
                .as_ref()
                .map_or(true, |value| value.trim().is_empty())
            {
                blockers.push("ltl_billing_account_required".to_string());
            }
            if row
                .third_party_payer
                .as_ref()
                .map_or(true, |value| value.trim().is_empty())
            {
                blockers.push("ltl_third_party_payer_required".to_string());
            }
        }
        if row
            .invoice_recipient
            .as_ref()
            .map_or(true, |value| value.trim().is_empty())
        {
            blockers.push("ltl_billing_invoice_recipient_required".to_string());
        }
        if row
            .remittance_profile
            .as_ref()
            .map_or(true, |value| value.trim().is_empty())
        {
            blockers.push("ltl_billing_remittance_profile_required".to_string());
        }
    }
    if validation.map(|row| {
        matches!(
            row.validation_state.as_str(),
            "valid" | "approved" | "overridden"
        )
    }) != Some(true)
    {
        blockers.push("ltl_billing_validation_required".to_string());
    }
    if approval.map(|row| row.approval_state.as_str() == "approved") == Some(false) {
        blockers.push("ltl_billing_approval_required".to_string());
    }
    if contact
        .and_then(|row| row.billing_contact_email.as_ref())
        .map_or(true, |value| value.trim().is_empty())
    {
        blockers.push("ltl_billing_contact_required".to_string());
    }
    for row in rows {
        if let Value::Array(values) = &row.blockers {
            blockers.extend(values.iter().filter_map(Value::as_str).map(str::to_string));
        }
    }
    blockers.sort();
    blockers.dedup();
    blockers
}

async fn ltl_carrier_invoice_duplicate_invoice_exists(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    control_id: Uuid,
    invoice_id: Uuid,
) -> Result<bool, Response> {
    let existing: Option<(Uuid,)> = sqlx::query_as(
        r#"
        select id from ltl_carrier_invoice_audit_controls
        where company_name = $1 and order_id = $2 and invoice_id = $3 and id <> $4
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(invoice_id)
    .bind(control_id)
    .fetch_optional(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_carrier_invoice_duplicate_check_failed",
        )
    })?;
    Ok(existing.is_some())
}

async fn ltl_carrier_invoice_duplicate_key_exists(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    control_id: Uuid,
    duplicate_key: &str,
) -> Result<bool, Response> {
    let existing: Option<(Uuid,)> = sqlx::query_as(
        r#"
        select id from ltl_carrier_invoice_audit_controls
        where company_name = $1 and order_id = $2 and duplicate_key = $3 and id <> $4
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(duplicate_key)
    .bind(control_id)
    .fetch_optional(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_carrier_invoice_duplicate_check_failed",
        )
    })?;
    Ok(existing.is_some())
}

async fn ltl_overcharge_duplicate_exists(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    control_id: Uuid,
    duplicate_key: &str,
) -> Result<bool, Response> {
    let existing: Option<(Uuid,)> = sqlx::query_as(
        r#"
        select id from ltl_overcharge_dispute_controls
        where company_name = $1 and order_id = $2 and duplicate_key = $3 and id <> $4
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(duplicate_key)
    .bind(control_id)
    .fetch_optional(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_overcharge_dispute_duplicate_check_failed",
        )
    })?;
    Ok(existing.is_some())
}

async fn ltl_customer_rebill_duplicate_exists(
    transaction: &mut Transaction<'_, Postgres>,
    company_name: &str,
    order_id: Uuid,
    control_id: Uuid,
    duplicate_key: &str,
) -> Result<bool, Response> {
    let existing: Option<(Uuid,)> = sqlx::query_as(
        r#"
        select id from ltl_customer_rebill_controls
        where company_name = $1 and order_id = $2 and duplicate_key = $3 and id <> $4
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(order_id)
    .bind(duplicate_key)
    .bind(control_id)
    .fetch_optional(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_customer_rebill_duplicate_check_failed",
        )
    })?;
    Ok(existing.is_some())
}

async fn apply_ltl_carrier_invoice_side_effect(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    company_name: &str,
    order_id: Uuid,
    invoice_id: Uuid,
    invoice_state: &str,
    document_ids: &[Uuid],
    blockers: &[String],
) -> Result<(), Response> {
    let document_state = if matches!(invoice_state, "matched" | "approved") && blockers.is_empty() {
        "approved"
    } else {
        "review_required"
    };
    for document_id in document_ids {
        sqlx::query(
            r#"
            insert into ltl_order_document_links (
                id, company_name, order_id, document_id, document_type, document_state,
                generated, export_state, updated_at
            )
            values ($1, $2, $3, $4, 'carrier_invoice', $5, false, 'not_exported', now())
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(document_id)
        .bind(document_state)
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_carrier_invoice_document_link_failed",
            )
        })?;
    }

    let carrier_invoice_state = match invoice_state {
        "matched" => "matched",
        "approved" => "approved",
        "disputed" => "disputed",
        "received" => "received",
        _ => "variance",
    };
    let billing_state =
        if blockers.is_empty() && matches!(carrier_invoice_state, "matched" | "approved") {
            "ready"
        } else {
            "blocked"
        };
    sqlx::query(
        r#"
        insert into ltl_order_billing_state (
            id, company_name, order_id, billing_state, readiness_blockers,
            invoice_id, carrier_invoice_state, updated_at
        )
        values ($1, $2, $3, $4, $5::jsonb, $6, $7, now())
        on conflict (company_name, order_id) do update set
            billing_state = excluded.billing_state,
            readiness_blockers = excluded.readiness_blockers,
            invoice_id = excluded.invoice_id,
            carrier_invoice_state = excluded.carrier_invoice_state,
            updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(billing_state)
    .bind(json!(blockers))
    .bind(invoice_id)
    .bind(carrier_invoice_state)
    .execute(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_carrier_invoice_billing_state_failed",
        )
    })?;
    if billing_state == "blocked" {
        sqlx::query(
            r#"
            update ltl_orders
            set billing_state = 'blocked',
                exception_state = case when exception_state = 'clear' then 'blocked' else exception_state end,
                updated_at = now(),
                updated_by_user_id = $3,
                updated_by = $4
            where company_name = $1 and id = $2
            "#,
        )
        .bind(company_name)
        .bind(order_id)
        .bind(user.id)
        .bind(&user.email)
        .execute(&mut **transaction)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_carrier_invoice_order_state_failed"))?;
    }
    Ok(())
}

async fn apply_ltl_overcharge_dispute_side_effect(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    company_name: &str,
    order_id: Uuid,
    carrier_invoice_audit_id: Option<Uuid>,
    invoice_id: Option<Uuid>,
    dispute_state: &str,
    accounting_hold_state: &str,
    document_ids: &[Uuid],
    blockers: &[String],
) -> Result<(), Response> {
    for document_id in document_ids {
        sqlx::query(
            r#"
            insert into ltl_order_document_links (
                id, company_name, order_id, document_id, document_type, document_state,
                generated, export_state, updated_at
            )
            values ($1, $2, $3, $4, 'invoice_packet', 'linked', false, 'not_exported', now())
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(document_id)
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_overcharge_dispute_document_link_failed",
            )
        })?;
    }

    if let Some(audit_id) = carrier_invoice_audit_id {
        sqlx::query(
            r#"
            update ltl_carrier_invoice_audit_controls
            set invoice_state = case when $4 then 'approved' else 'disputed' end,
                variance_state = case when $4 then 'approved' else 'disputed' end,
                updated_at = now()
            where company_name = $1 and order_id = $2 and id = $3
            "#,
        )
        .bind(company_name)
        .bind(order_id)
        .bind(audit_id)
        .bind(matches!(dispute_state, "accepted" | "closed"))
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_overcharge_invoice_link_failed",
            )
        })?;
    }

    let billing_state = if blockers.is_empty()
        && matches!(accounting_hold_state, "none" | "released")
        && matches!(dispute_state, "accepted" | "closed")
    {
        "ready"
    } else {
        "blocked"
    };
    sqlx::query(
        r#"
        insert into ltl_order_billing_state (
            id, company_name, order_id, billing_state, readiness_blockers,
            invoice_id, carrier_invoice_state, updated_at
        )
        values ($1, $2, $3, $4, $5::jsonb, $6, 'disputed', now())
        on conflict (company_name, order_id) do update set
            billing_state = excluded.billing_state,
            readiness_blockers = excluded.readiness_blockers,
            invoice_id = coalesce(excluded.invoice_id, ltl_order_billing_state.invoice_id),
            carrier_invoice_state = 'disputed',
            updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(billing_state)
    .bind(json!(blockers))
    .bind(invoice_id)
    .execute(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_overcharge_dispute_billing_state_failed",
        )
    })?;
    if billing_state == "blocked" {
        sqlx::query(
            r#"
            update ltl_orders
            set billing_state = 'blocked',
                exception_state = case when exception_state = 'clear' then 'blocked' else exception_state end,
                updated_at = now(),
                updated_by_user_id = $3,
                updated_by = $4
            where company_name = $1 and id = $2
            "#,
        )
        .bind(company_name)
        .bind(order_id)
        .bind(user.id)
        .bind(&user.email)
        .execute(&mut **transaction)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_overcharge_dispute_order_state_failed"))?;
    }
    Ok(())
}

async fn apply_ltl_customer_rebill_side_effect(
    transaction: &mut Transaction<'_, Postgres>,
    user: &AuthUser,
    company_name: &str,
    order_id: Uuid,
    invoice_id: Option<Uuid>,
    release_state: &str,
    customer_dispute_state: &str,
    document_ids: &[Uuid],
    blockers: &[String],
) -> Result<(), Response> {
    for document_id in document_ids {
        sqlx::query(
            r#"
            insert into ltl_order_document_links (
                id, company_name, order_id, document_id, document_type, document_state,
                generated, export_state, updated_at
            )
            values ($1, $2, $3, $4, 'invoice_packet', 'linked', false, 'not_exported', now())
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(order_id)
        .bind(document_id)
        .execute(&mut **transaction)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ltl_customer_rebill_document_link_failed",
            )
        })?;
    }

    let rebill_state = match release_state {
        "rebill_ready" | "released" => "approved",
        "credit_ready" => "credit",
        "disputed" => "disputed",
        _ => "pending",
    };
    let billing_state =
        if blockers.is_empty() && !matches!(customer_dispute_state, "opened" | "denied") {
            "ready"
        } else {
            "blocked"
        };
    sqlx::query(
        r#"
        insert into ltl_order_billing_state (
            id, company_name, order_id, billing_state, readiness_blockers,
            invoice_id, rebill_state, updated_at
        )
        values ($1, $2, $3, $4, $5::jsonb, $6, $7, now())
        on conflict (company_name, order_id) do update set
            billing_state = excluded.billing_state,
            readiness_blockers = excluded.readiness_blockers,
            invoice_id = coalesce(excluded.invoice_id, ltl_order_billing_state.invoice_id),
            rebill_state = excluded.rebill_state,
            updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(order_id)
    .bind(billing_state)
    .bind(json!(blockers))
    .bind(invoice_id)
    .bind(rebill_state)
    .execute(&mut **transaction)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ltl_customer_rebill_billing_state_failed",
        )
    })?;
    if billing_state == "blocked" {
        sqlx::query(
            r#"
            update ltl_orders
            set billing_state = 'blocked',
                exception_state = case when exception_state = 'clear' then 'blocked' else exception_state end,
                updated_at = now(),
                updated_by_user_id = $3,
                updated_by = $4
            where company_name = $1 and id = $2
            "#,
        )
        .bind(company_name)
        .bind(order_id)
        .bind(user.id)
        .bind(&user.email)
        .execute(&mut **transaction)
        .await
        .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_customer_rebill_order_state_failed"))?;
    }
    Ok(())
}

fn ltl_carrier_invoice_control_type(operation_type: &str) -> &'static str {
    match operation_type {
        "carrier_invoice_matched" => "match",
        "carrier_invoice_variance_reviewed" => "variance_review",
        "carrier_invoice_approved" => "approve",
        "carrier_invoice_rejected" => "reject",
        "carrier_invoice_disputed" => "dispute",
        "carrier_invoice_document_linked" => "document_link",
        _ => "intake",
    }
}

fn ltl_carrier_invoice_document_ids(
    request: &LtlCarrierInvoiceAuditRequest,
    existing: Option<&LtlCarrierInvoiceAuditControlRow>,
) -> Vec<Uuid> {
    request
        .document_ids
        .clone()
        .filter(|ids| !ids.is_empty())
        .or_else(|| existing.map(|row| row.document_ids.clone()))
        .unwrap_or_default()
}

fn ltl_carrier_invoice_state(
    operation_type: &str,
    request: &LtlCarrierInvoiceAuditRequest,
    existing: Option<&LtlCarrierInvoiceAuditControlRow>,
    variance_cents: i64,
    threshold_cents: i64,
    document_ids: &[Uuid],
) -> Result<String, Response> {
    let default = match operation_type {
        "carrier_invoice_matched" => "matched",
        "carrier_invoice_variance_reviewed" => {
            if variance_cents.abs() > threshold_cents {
                "variance"
            } else {
                "matched"
            }
        }
        "carrier_invoice_approved" => "approved",
        "carrier_invoice_rejected" => "rejected",
        "carrier_invoice_disputed" => "disputed",
        "carrier_invoice_document_linked" => existing
            .map(|row| row.invoice_state.as_str())
            .unwrap_or("received"),
        _ => {
            if document_ids.is_empty() || request.matched_invoice == Some(false) {
                "received"
            } else if variance_cents.abs() <= threshold_cents {
                "matched"
            } else {
                "variance"
            }
        }
    };
    let state = clean_optional(&request.invoice_state)
        .unwrap_or_else(|| default.to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(
        state.as_str(),
        "received" | "matched" | "variance" | "approved" | "rejected" | "disputed"
    ) {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_carrier_invoice_state_invalid",
        ))
    }
}

fn ltl_carrier_invoice_variance_state(
    operation_type: &str,
    variance_cents: i64,
    threshold_cents: i64,
    invoice_state: &str,
) -> String {
    match operation_type {
        "carrier_invoice_approved" => "approved".to_string(),
        "carrier_invoice_rejected" => "rejected".to_string(),
        "carrier_invoice_disputed" => "disputed".to_string(),
        _ if invoice_state == "matched" || variance_cents.abs() <= threshold_cents => {
            "within_threshold".to_string()
        }
        _ => "over_threshold".to_string(),
    }
}

fn ltl_carrier_invoice_manager_state(
    operation_type: &str,
    request: &LtlCarrierInvoiceAuditRequest,
    variance_cents: i64,
    threshold_cents: i64,
) -> Result<String, Response> {
    let default = if variance_cents.abs() > threshold_cents {
        if operation_type == "carrier_invoice_approved" {
            "approved"
        } else if operation_type == "carrier_invoice_rejected" {
            "rejected"
        } else {
            "pending"
        }
    } else {
        "not_required"
    };
    let state = clean_optional(&request.manager_approval_state)
        .unwrap_or_else(|| default.to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(
        state.as_str(),
        "not_required" | "pending" | "approved" | "rejected"
    ) {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_carrier_invoice_manager_state_invalid",
        ))
    }
}

fn ltl_carrier_invoice_lock_state(
    operation_type: &str,
    request: &LtlCarrierInvoiceAuditRequest,
    existing: Option<&LtlCarrierInvoiceAuditControlRow>,
) -> Result<String, Response> {
    let default = if matches!(
        operation_type,
        "carrier_invoice_approved" | "carrier_invoice_disputed"
    ) {
        "locked"
    } else {
        existing
            .map(|row| row.lock_state.as_str())
            .unwrap_or("unlocked")
    };
    let state = clean_optional(&request.lock_state)
        .unwrap_or_else(|| default.to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(state.as_str(), "unlocked" | "locked") {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_carrier_invoice_lock_state_invalid",
        ))
    }
}

fn ltl_carrier_invoice_blockers(
    operation_type: &str,
    request: &LtlCarrierInvoiceAuditRequest,
    variance_cents: i64,
    threshold_cents: i64,
    invoice_state: &str,
    manager_approval_state: &str,
    document_ids: &[Uuid],
    tender_cents: Option<i64>,
    expected_total_cents: i64,
) -> Result<Vec<String>, Response> {
    let mut blockers = Vec::new();
    if document_ids.is_empty() {
        blockers.push("ltl_carrier_invoice_document_required".to_string());
    }
    if request.matched_invoice == Some(false) {
        blockers.push("ltl_carrier_invoice_unmatched".to_string());
    }
    if let Some(tender_cents) = tender_cents {
        if tender_cents != expected_total_cents {
            blockers.push("ltl_carrier_invoice_tender_variance".to_string());
        }
    }
    if variance_cents.abs() > threshold_cents {
        blockers.push("ltl_carrier_invoice_variance_over_threshold".to_string());
        if manager_approval_state != "approved" && operation_type == "carrier_invoice_approved" {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "ltl_carrier_invoice_manager_approval_required",
            ));
        }
    }
    if operation_type == "carrier_invoice_approved"
        && variance_cents.abs() > threshold_cents
        && clean_optional(&request.approved_by).is_none()
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_carrier_invoice_manager_approval_required",
        ));
    }
    if matches!(
        operation_type,
        "carrier_invoice_rejected" | "carrier_invoice_disputed"
    ) && clean_optional(&request.reason).is_none()
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_carrier_invoice_reason_required",
        ));
    }
    if invoice_state == "approved" && !blockers.is_empty() && variance_cents.abs() > threshold_cents
    {
        blockers.retain(|blocker| blocker != "ltl_carrier_invoice_variance_over_threshold");
    }
    blockers.sort();
    blockers.dedup();
    Ok(blockers)
}

fn ltl_carrier_invoice_audit_evidence(
    operation_type: &str,
    request: &LtlCarrierInvoiceAuditRequest,
    evidence_input: &Value,
    expected_total_cents: i64,
    variance_cents: i64,
    overcharge_cents: i64,
    undercharge_cents: i64,
    document_ids: &[Uuid],
) -> Value {
    redact_ltl_value(json!({
        "operation_type": operation_type,
        "invoice_id": request.invoice_id,
        "carrier": request.carrier,
        "carrier_invoice_cents": request.carrier_invoice_cents,
        "selected_quote_cents": request.selected_quote_cents.or(request.quoted_total_cents),
        "tender_cents": request.tender_cents,
        "accessorial_cents": request.accessorial_cents,
        "fuel_cents": request.fuel_cents,
        "reweigh_reclass_cents": request.reweigh_reclass_cents,
        "detention_cents": request.detention_cents,
        "storage_cents": request.storage_cents,
        "guaranteed_service_cents": request.guaranteed_service_cents,
        "approved_override_cents": request.approved_override_cents,
        "expected_total_cents": expected_total_cents,
        "variance_cents": variance_cents,
        "overcharge_cents": overcharge_cents,
        "undercharge_cents": undercharge_cents,
        "document_ids": document_ids,
        "operator_evidence": evidence_input,
        "raw_provider_payload": "redacted",
        "private_notes": "redacted",
        "restricted_margin": "redacted",
    }))
}

fn ltl_carrier_invoice_audit_redacted_fields() -> Vec<&'static str> {
    vec![
        "carrier_cost",
        "margin",
        "private_billing_rules",
        "provider_payloads",
        "raw_invoice_payload",
        "restricted_rates",
        "customer_contract",
        "private_notes",
        "credentials",
        "tokens",
    ]
}

fn ltl_carrier_invoice_audit_summary_from_rows(rows: &[LtlCarrierInvoiceAuditControlRow]) -> Value {
    let blockers = ltl_carrier_invoice_handoff_blockers_from_rows(rows);
    json!({
        "summary_state": if blockers.is_empty() { "ready" } else { "blocked" },
        "invoice_count": rows.len(),
        "matched_count": rows.iter().filter(|row| row.invoice_state == "matched").count(),
        "variance_count": rows.iter().filter(|row| row.invoice_state == "variance").count(),
        "disputed_count": rows.iter().filter(|row| row.invoice_state == "disputed").count(),
        "overcharge_cents": rows.iter().map(|row| row.overcharge_cents).sum::<i64>(),
        "undercharge_cents": rows.iter().map(|row| row.undercharge_cents).sum::<i64>(),
        "blockers": blockers,
    })
}

fn ltl_carrier_invoice_handoff_blockers_from_rows(
    rows: &[LtlCarrierInvoiceAuditControlRow],
) -> Vec<String> {
    let mut blockers = Vec::new();
    if rows.is_empty() {
        blockers.push("missing carrier invoice".to_string());
    }
    for row in rows {
        blockers.extend(ltl_blockers_from_json(&row.blockers));
        if matches!(
            row.invoice_state.as_str(),
            "variance" | "rejected" | "disputed"
        ) {
            blockers.push("ltl_carrier_invoice_unresolved".to_string());
        }
        if row.document_ids.is_empty() {
            blockers.push("ltl_carrier_invoice_document_required".to_string());
        }
    }
    blockers.sort();
    blockers.dedup();
    blockers
}

fn ltl_overcharge_dispute_state(
    operation_type: &str,
    request: &LtlOverchargeDisputeRequest,
    existing: Option<&LtlOverchargeDisputeControlRow>,
) -> Result<String, Response> {
    let default = match operation_type {
        "overcharge_dispute_submitted" => "submitted",
        "overcharge_dispute_carrier_response_recorded" => "carrier_responded",
        "overcharge_dispute_accepted" => "accepted",
        "overcharge_dispute_denied" => "denied",
        "overcharge_dispute_escalated" => "escalated",
        "overcharge_dispute_closed" => "closed",
        "overcharge_dispute_updated" => "updated",
        "overcharge_dispute_document_linked" => existing
            .map(|row| row.dispute_state.as_str())
            .unwrap_or("draft"),
        _ => "draft",
    };
    let state = clean_optional(&request.dispute_state)
        .or_else(|| clean_optional(&request.status))
        .unwrap_or_else(|| default.to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(
        state.as_str(),
        "draft"
            | "updated"
            | "submitted"
            | "carrier_responded"
            | "accepted"
            | "denied"
            | "escalated"
            | "closed"
    ) {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_overcharge_dispute_status_invalid",
        ))
    }
}

fn ltl_overcharge_carrier_response_state(
    operation_type: &str,
    request: &LtlOverchargeDisputeRequest,
    existing: Option<&LtlOverchargeDisputeControlRow>,
) -> Result<String, Response> {
    let default = match operation_type {
        "overcharge_dispute_accepted" => "accepted",
        "overcharge_dispute_denied" => "denied",
        "overcharge_dispute_carrier_response_recorded" => "partial",
        _ => existing
            .map(|row| row.carrier_response_state.as_str())
            .unwrap_or("pending"),
    };
    let state = clean_optional(&request.carrier_response_state)
        .unwrap_or_else(|| default.to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(
        state.as_str(),
        "pending" | "accepted" | "denied" | "partial" | "no_response"
    ) {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_overcharge_dispute_response_state_invalid",
        ))
    }
}

fn ltl_overcharge_escalation_state(
    operation_type: &str,
    request: &LtlOverchargeDisputeRequest,
    existing: Option<&LtlOverchargeDisputeControlRow>,
) -> Result<String, Response> {
    let default = if operation_type == "overcharge_dispute_escalated" {
        "escalated"
    } else {
        existing
            .map(|row| row.escalation_state.as_str())
            .unwrap_or("none")
    };
    let state = clean_optional(&request.escalation_state)
        .unwrap_or_else(|| default.to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(state.as_str(), "none" | "escalated" | "manager_review") {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_overcharge_dispute_escalation_state_invalid",
        ))
    }
}

fn ltl_overcharge_accounting_hold_state(
    operation_type: &str,
    request: &LtlOverchargeDisputeRequest,
    dispute_state: &str,
    existing: Option<&LtlOverchargeDisputeControlRow>,
) -> Result<String, Response> {
    let default = if matches!(dispute_state, "accepted" | "closed") {
        "released"
    } else if operation_type == "overcharge_dispute_document_linked" {
        existing
            .map(|row| row.accounting_hold_state.as_str())
            .unwrap_or("hold")
    } else {
        "hold"
    };
    let state = clean_optional(&request.accounting_hold_state)
        .unwrap_or_else(|| default.to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(state.as_str(), "none" | "hold" | "released") {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_overcharge_dispute_hold_state_invalid",
        ))
    }
}

fn ltl_overcharge_document_ids(
    request: &LtlOverchargeDisputeRequest,
    existing: Option<&LtlOverchargeDisputeControlRow>,
) -> Vec<Uuid> {
    request
        .document_ids
        .clone()
        .filter(|ids| !ids.is_empty())
        .or_else(|| existing.map(|row| row.document_ids.clone()))
        .unwrap_or_default()
}

fn ltl_overcharge_dispute_blockers(
    operation_type: &str,
    request: &LtlOverchargeDisputeRequest,
    carrier_invoice_audit_id: Option<Uuid>,
    invoice_id: Option<Uuid>,
    carrier: Option<&str>,
    dispute_amount_cents: i64,
    deadline: Option<&str>,
    dispute_state: &str,
    document_ids: &[Uuid],
    provider_evidence: &Value,
) -> Result<Vec<String>, Response> {
    let mut blockers = Vec::new();
    if carrier_invoice_audit_id.is_none() && invoice_id.is_none() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_overcharge_dispute_invoice_required",
        ));
    }
    if carrier.map_or(true, |value| value.trim().is_empty()) {
        blockers.push("ltl_overcharge_dispute_carrier_required".to_string());
    }
    if dispute_amount_cents <= 0 {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_overcharge_dispute_amount_required",
        ));
    }
    if clean_optional(&request.reason)
        .or_else(|| clean_optional(&request.status_note))
        .is_none()
        && !matches!(operation_type, "overcharge_dispute_document_linked")
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_overcharge_dispute_reason_required",
        ));
    }
    let Some(deadline) = deadline else {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_overcharge_dispute_deadline_required",
        ));
    };
    if operation_type == "overcharge_dispute_submitted"
        && ltl_overcharge_deadline_missed(deadline)
        && clean_optional(&request.deadline_override_reason).is_none()
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_overcharge_dispute_deadline_missed",
        ));
    }
    if document_ids.is_empty() && !matches!(operation_type, "overcharge_dispute_updated") {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_overcharge_dispute_evidence_required",
        ));
    }
    if matches!(
        operation_type,
        "overcharge_dispute_submitted" | "overcharge_dispute_carrier_response_recorded"
    ) && request.redaction_applied != Some(true)
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_overcharge_dispute_redaction_required",
        ));
    }
    if operation_type == "overcharge_dispute_carrier_response_recorded"
        && !ltl_json_has_evidence(provider_evidence)
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_overcharge_dispute_carrier_response_required",
        ));
    }
    if !matches!(dispute_state, "accepted" | "closed") {
        blockers.push("ltl_overcharge_dispute_open".to_string());
    }
    blockers.sort();
    blockers.dedup();
    Ok(blockers)
}

fn ltl_overcharge_deadline_missed(deadline: &str) -> bool {
    NaiveDate::parse_from_str(deadline.trim(), "%Y-%m-%d")
        .ok()
        .is_some_and(|deadline| deadline < Utc::now().date_naive())
}

fn ltl_overcharge_dispute_evidence(
    operation_type: &str,
    request: &LtlOverchargeDisputeRequest,
    evidence_input: &Value,
    provider_evidence: &Value,
    document_ids: &[Uuid],
    dispute_state: &str,
    carrier_response_state: &str,
) -> Value {
    redact_ltl_value(json!({
        "operation_type": operation_type,
        "carrier_invoice_audit_id": request.carrier_invoice_audit_id,
        "invoice_id": request.invoice_id,
        "carrier": request.carrier,
        "dispute_amount_cents": request.dispute_amount_cents,
        "deadline": request.deadline,
        "dispute_state": dispute_state,
        "carrier_response_state": carrier_response_state,
        "document_ids": document_ids,
        "provider_evidence": provider_evidence,
        "operator_evidence": evidence_input,
        "carrier_communication": "redacted",
        "private_notes": "redacted",
        "raw_provider_payload": "redacted",
    }))
}

fn ltl_overcharge_dispute_redacted_fields() -> Vec<&'static str> {
    vec![
        "carrier_communication",
        "provider_evidence",
        "raw_provider_payload",
        "private_dispute_notes",
        "restricted_rates",
        "margin",
        "customer_contract",
        "credentials",
        "tokens",
    ]
}

fn ltl_overcharge_dispute_summary_from_rows(rows: &[LtlOverchargeDisputeControlRow]) -> Value {
    let blockers = ltl_overcharge_handoff_blockers_from_rows(rows);
    json!({
        "summary_state": if blockers.is_empty() { "ready" } else { "blocked" },
        "dispute_count": rows.len(),
        "open_count": rows.iter().filter(|row| !matches!(row.dispute_state.as_str(), "accepted" | "closed")).count(),
        "accepted_count": rows.iter().filter(|row| row.dispute_state == "accepted").count(),
        "denied_count": rows.iter().filter(|row| row.dispute_state == "denied").count(),
        "dispute_amount_cents": rows.iter().map(|row| row.dispute_amount_cents).sum::<i64>(),
        "blockers": blockers,
    })
}

fn ltl_overcharge_handoff_blockers_from_rows(
    rows: &[LtlOverchargeDisputeControlRow],
) -> Vec<String> {
    let mut blockers = Vec::new();
    for row in rows {
        blockers.extend(ltl_blockers_from_json(&row.blockers));
        if !matches!(row.dispute_state.as_str(), "accepted" | "closed") {
            blockers.push("ltl_overcharge_dispute_open".to_string());
        }
        if row.accounting_hold_state == "hold" {
            blockers.push("ltl_overcharge_accounting_hold".to_string());
        }
    }
    blockers.sort();
    blockers.dedup();
    blockers
}

fn ltl_customer_rebill_source_type(
    request: &LtlCustomerRebillRequest,
    existing: Option<&LtlCustomerRebillControlRow>,
) -> Result<String, Response> {
    let source = clean_optional(&request.source_type)
        .or_else(|| existing.map(|row| row.source_type.clone()))
        .unwrap_or_else(|| "manual".to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(
        source.as_str(),
        "accessorial"
            | "carrier_invoice_variance"
            | "reweigh"
            | "reclass"
            | "overcharge_dispute"
            | "delivery_receipt"
            | "claim"
            | "customer_contract"
            | "manual"
            | "credit"
    ) {
        Ok(source)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_customer_rebill_source_invalid",
        ))
    }
}

fn ltl_customer_rebill_control_type(operation_type: &str) -> &'static str {
    match operation_type {
        "customer_rebill_approval_decided" => "approval",
        "customer_rebill_approved" => "approval_approved",
        "customer_rebill_rejected" => "approval_rejected",
        "customer_credit_recorded" => "credit",
        "customer_rebill_dispute_recorded" => "customer_dispute",
        "customer_invoice_adjustment_recorded" => "invoice_adjustment",
        _ => "rebill",
    }
}

fn ltl_customer_rebill_approval_state(
    request: &LtlCustomerRebillRequest,
    existing: Option<&LtlCustomerRebillControlRow>,
) -> Result<String, Response> {
    let state = clean_optional(&request.approval_state)
        .or_else(|| existing.map(|row| row.approval_state.clone()))
        .unwrap_or_else(|| "pending".to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(state.as_str(), "pending" | "approved" | "rejected") {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_customer_rebill_approval_state_invalid",
        ))
    }
}

fn ltl_customer_rebill_dispute_state(
    operation_type: &str,
    request: &LtlCustomerRebillRequest,
    existing: Option<&LtlCustomerRebillControlRow>,
) -> Result<String, Response> {
    let default = if operation_type == "customer_rebill_dispute_recorded" {
        "opened"
    } else {
        existing
            .map(|row| row.customer_dispute_state.as_str())
            .unwrap_or("none")
    };
    let state = clean_optional(&request.customer_dispute_state)
        .unwrap_or_else(|| default.to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(
        state.as_str(),
        "none" | "opened" | "accepted" | "denied" | "closed"
    ) {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_customer_rebill_dispute_state_invalid",
        ))
    }
}

fn ltl_customer_rebill_visibility_state(
    request: &LtlCustomerRebillRequest,
    existing: Option<&LtlCustomerRebillControlRow>,
) -> Result<String, Response> {
    let default = if request.customer_visible == Some(true) {
        "customer_visible"
    } else {
        existing
            .map(|row| row.customer_visibility_state.as_str())
            .unwrap_or("internal")
    };
    let state = clean_optional(&request.customer_visibility_state)
        .unwrap_or_else(|| default.to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(
        state.as_str(),
        "internal" | "customer_visible" | "restricted"
    ) {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_customer_rebill_visibility_state_invalid",
        ))
    }
}

fn ltl_customer_rebill_notification_state(
    request: &LtlCustomerRebillRequest,
    existing: Option<&LtlCustomerRebillControlRow>,
) -> Result<String, Response> {
    let state = clean_optional(&request.notification_state)
        .or_else(|| existing.map(|row| row.notification_state.clone()))
        .unwrap_or_else(|| "not_sent".to_string())
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(state.as_str(), "not_sent" | "ready" | "sent" | "suppressed") {
        Ok(state)
    } else {
        Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_customer_rebill_notification_state_invalid",
        ))
    }
}

fn ltl_customer_rebill_document_ids(
    request: &LtlCustomerRebillRequest,
    existing: Option<&LtlCustomerRebillControlRow>,
) -> Vec<Uuid> {
    request
        .document_ids
        .clone()
        .filter(|ids| !ids.is_empty())
        .or_else(|| existing.map(|row| row.document_ids.clone()))
        .unwrap_or_default()
}

fn ltl_customer_rebill_blockers(
    operation_type: &str,
    request: &LtlCustomerRebillRequest,
    invoice_id: Option<Uuid>,
    source_type: &str,
    carrier_cost_delta_cents: i64,
    customer_rebill_cents: i64,
    credit_cents: i64,
    adjustment_cents: i64,
    approval_state: &str,
    customer_dispute_state: &str,
    customer_visibility_state: &str,
    notification_state: &str,
    document_ids: &[Uuid],
) -> Result<Vec<String>, Response> {
    let mut blockers = Vec::new();
    if invoice_id.is_none() && !matches!(operation_type, "customer_credit_recorded") {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_customer_rebill_invoice_required",
        ));
    }
    if matches!(operation_type, "customer_credit_recorded") {
        if credit_cents == 0 {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "ltl_customer_credit_amount_required",
            ));
        }
    } else if matches!(operation_type, "customer_invoice_adjustment_recorded") {
        if adjustment_cents == 0 {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "ltl_customer_rebill_adjustment_amount_required",
            ));
        }
    } else if carrier_cost_delta_cents == 0 || customer_rebill_cents == 0 {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_customer_rebill_amount_required",
        ));
    }
    if source_type == "manual" && clean_optional(&request.reason).is_none() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_customer_rebill_explanation_required",
        ));
    }
    if document_ids.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_customer_rebill_evidence_required",
        ));
    }
    if customer_visibility_state == "customer_visible" && request.redaction_applied != Some(true) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_customer_rebill_redaction_required",
        ));
    }
    if matches!(notification_state, "ready" | "sent")
        && customer_visibility_state != "customer_visible"
    {
        blockers.push("ltl_customer_rebill_notification_visibility_required".to_string());
    }
    if approval_state == "approved"
        && (clean_optional(&request.approved_by).is_none()
            || clean_optional(&request.approval_note).is_none())
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_customer_rebill_approval_note_required",
        ));
    }
    if customer_rebill_cents >= 10_000 && approval_state != "approved" {
        blockers.push("ltl_customer_rebill_threshold_approval_required".to_string());
    }
    if matches!(customer_dispute_state, "opened" | "denied") {
        blockers.push("ltl_customer_rebill_customer_dispute_open".to_string());
    }
    blockers.sort();
    blockers.dedup();
    Ok(blockers)
}

fn ltl_customer_rebill_release_state(
    control_type: &str,
    approval_state: &str,
    customer_dispute_state: &str,
    credit_cents: i64,
    blockers: &[String],
) -> String {
    if !blockers.is_empty() {
        "blocked".to_string()
    } else if matches!(customer_dispute_state, "opened" | "denied") {
        "disputed".to_string()
    } else if control_type == "credit" || credit_cents > 0 {
        "credit_ready".to_string()
    } else if approval_state == "approved" {
        "rebill_ready".to_string()
    } else {
        "approval_required".to_string()
    }
}

fn ltl_customer_rebill_evidence(
    operation_type: &str,
    request: &LtlCustomerRebillRequest,
    evidence_input: &Value,
    source_type: &str,
    approval_state: &str,
    customer_dispute_state: &str,
    document_ids: &[Uuid],
) -> Value {
    redact_ltl_value(json!({
        "operation_type": operation_type,
        "invoice_id": request.invoice_id,
        "source_type": source_type,
        "carrier_cost_delta_cents": request.carrier_cost_delta_cents,
        "customer_rebill_cents": request.customer_rebill_cents,
        "credit_cents": request.credit_cents,
        "adjustment_cents": request.adjustment_cents,
        "approval_state": approval_state,
        "customer_dispute_state": customer_dispute_state,
        "customer_visibility_state": request.customer_visibility_state,
        "notification_state": request.notification_state,
        "document_ids": document_ids,
        "linked_overcharge_dispute_id": request.linked_overcharge_dispute_id,
        "linked_claim_id": request.linked_claim_id,
        "operator_evidence": evidence_input,
        "customer_contract_rules": "redacted",
        "restricted_margin": "redacted",
        "private_notes": "redacted",
    }))
}

fn ltl_customer_rebill_redacted_fields() -> Vec<&'static str> {
    vec![
        "margin",
        "carrier_cost",
        "customer_contract_rules",
        "private_billing_notes",
        "customer_contact_private",
        "provider_payloads",
        "restricted_rates",
        "private_notes",
    ]
}

fn ltl_customer_rebill_summary_from_rows(rows: &[LtlCustomerRebillControlRow]) -> Value {
    let blockers = ltl_customer_rebill_handoff_blockers_from_rows(rows);
    json!({
        "summary_state": if blockers.is_empty() { "ready" } else { "blocked" },
        "rebill_count": rows.len(),
        "pending_count": rows.iter().filter(|row| row.approval_state == "pending").count(),
        "approved_count": rows.iter().filter(|row| row.approval_state == "approved").count(),
        "credit_cents": rows.iter().map(|row| row.credit_cents).sum::<i64>(),
        "customer_rebill_cents": rows.iter().map(|row| row.customer_rebill_cents).sum::<i64>(),
        "blockers": blockers,
    })
}

fn ltl_customer_rebill_handoff_blockers_from_rows(
    rows: &[LtlCustomerRebillControlRow],
) -> Vec<String> {
    let mut blockers = Vec::new();
    for row in rows {
        blockers.extend(ltl_blockers_from_json(&row.blockers));
        if row.approval_state == "pending" {
            blockers.push("ltl_customer_rebill_approval_required".to_string());
        }
        if matches!(row.customer_dispute_state.as_str(), "opened" | "denied") {
            blockers.push("ltl_customer_rebill_customer_dispute_open".to_string());
        }
        if row.release_state == "blocked" {
            blockers.push("ltl_customer_rebill_blocked".to_string());
        }
    }
    blockers.sort();
    blockers.dedup();
    blockers
}

fn ltl_enterprise_control_blockers(
    control_domain: &str,
    control_type: &str,
    request: &LtlEnterpriseControlRequest,
    snapshot: Option<&LtlOrderExecutionSnapshot>,
) -> Result<Vec<String>, Response> {
    let mut blockers = Vec::new();
    match control_domain {
        "liability" => {
            for amount in [
                request.declared_value_cents,
                request.carrier_liability_cents,
                request.excess_insurance_cents,
                request.high_value_threshold_cents,
                request.settlement_cents,
            ]
            .into_iter()
            .flatten()
            {
                non_negative_cents(amount, "ltl_liability_amount_invalid")?;
            }
            let declared = request.declared_value_cents.unwrap_or(0);
            let carrier_liability = request.carrier_liability_cents.unwrap_or(0);
            let excess = request.excess_insurance_cents.unwrap_or(0);
            let threshold = request.high_value_threshold_cents.unwrap_or(1_000_000);
            let approval_state = clean_optional(&request.approval_state)
                .unwrap_or_else(|| "pending".to_string())
                .to_ascii_lowercase();
            let approved =
                approval_state == "approved" && clean_optional(&request.approved_by).is_some();
            if declared > threshold && !approved {
                blockers.push("ltl_liability_approval_required".to_string());
            }
            if declared > carrier_liability + excess && !approved {
                blockers.push("ltl_liability_approval_required".to_string());
            }
            if request.restricted_commodity.unwrap_or(false) && !approved {
                blockers.push("ltl_restricted_commodity_approval_required".to_string());
            }
            if request.carrier_supports_high_value == Some(false) {
                blockers.push("ltl_high_value_carrier_ineligible".to_string());
            }
            if declared > threshold
                && request
                    .required_document_ids
                    .as_ref()
                    .map_or(true, |documents| documents.is_empty())
            {
                blockers.push("ltl_high_value_document_required".to_string());
            }
            if control_type.contains("approved") && !approved {
                blockers.push("ltl_liability_approval_required".to_string());
            }
        }
        "notification" => {
            if let Some(event) = clean_optional(&request.notification_event) {
                if !ltl_notification_event_allowed(&event) {
                    return Err(api_error(
                        StatusCode::BAD_REQUEST,
                        "ltl_notification_event_invalid",
                    ));
                }
            } else if !control_type.contains("carrier_response") {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "ltl_notification_event_invalid",
                ));
            }
            if !control_type.contains("carrier_communication")
                && clean_optional(&request.recipient_scope).is_none()
            {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "ltl_notification_recipient_scope_required",
                ));
            }
            if !control_type.contains("carrier_response")
                && !control_type.contains("notification_retried")
                && clean_optional(&request.template_id).is_none()
            {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "ltl_notification_template_required",
                ));
            }
            if request.redaction_applied != Some(true) {
                blockers.push("ltl_notification_redaction_required".to_string());
            }
            if clean_optional(&request.provider_state)
                .as_deref()
                .is_some_and(|state| matches!(state, "failed" | "rejected" | "timeout"))
            {
                blockers.push("ltl_notification_provider_failed".to_string());
            }
            if control_type == "notification_retried" && request.retry_of.is_none() {
                blockers.push("ltl_notification_retry_source_required".to_string());
            }
        }
        "margin" => {
            if request.redaction_applied != Some(true) {
                blockers.push("ltl_margin_redaction_required".to_string());
            }
            if control_type == "margin_approved" {
                let approval_state = clean_optional(&request.approval_state)
                    .unwrap_or_else(|| "pending".to_string())
                    .to_ascii_lowercase();
                if approval_state != "approved" || clean_optional(&request.approved_by).is_none() {
                    blockers.push("ltl_margin_approval_required".to_string());
                }
            }
            if request.manager_override.unwrap_or(false)
                && clean_optional(&request.override_reason).is_none()
            {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "ltl_margin_override_reason_required",
                ));
            }
        }
        "data_quality" => {
            if let Some(issue) = clean_optional(&request.issue_type) {
                if !ltl_data_quality_issue_allowed(&issue) {
                    return Err(api_error(
                        StatusCode::BAD_REQUEST,
                        "ltl_data_quality_issue_invalid",
                    ));
                }
            } else if control_type == "data_quality_remediated" {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "ltl_data_quality_issue_invalid",
                ));
            }
            if control_type == "data_quality_remediated" {
                let Some(action) = clean_optional(&request.remediation_action) else {
                    return Err(api_error(
                        StatusCode::BAD_REQUEST,
                        "ltl_data_quality_remediation_required",
                    ));
                };
                if !ltl_data_quality_remediation_allowed(&action) {
                    return Err(api_error(
                        StatusCode::BAD_REQUEST,
                        "ltl_data_quality_remediation_required",
                    ));
                }
            }
            if let Some(snapshot) = snapshot {
                blockers.extend(ltl_enterprise_snapshot_blockers(control_domain, snapshot));
            }
            if request.provider_ready == Some(false) {
                blockers.push("ltl_provider_readiness_blocked".to_string());
            }
            if request.accounting_ready == Some(false) {
                blockers.push("ltl_accounting_readiness_blocked".to_string());
            }
        }
        "closeout" => {
            if request.manager_override.unwrap_or(false)
                && clean_optional(&request.override_reason).is_none()
            {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "ltl_closeout_override_reason_required",
                ));
            }
            if let Some(snapshot) = snapshot {
                blockers.extend(ltl_enterprise_snapshot_blockers(control_domain, snapshot));
            }
            if request.closeout_complete == Some(false) {
                blockers.push("ltl_closeout_not_ready".to_string());
            }
        }
        "freeze" => {
            if let Some(snapshot) = snapshot {
                blockers.extend(ltl_enterprise_snapshot_blockers(control_domain, snapshot));
            }
            if request.route_docs_complete == Some(false) {
                blockers.push("ltl_acceptance_route_docs_missing".to_string());
            }
            if request.evidence_current == Some(false) {
                blockers.push("ltl_acceptance_evidence_stale".to_string());
            }
            if request.release_blockers.unwrap_or(0) > 0 {
                blockers.push("ltl_acceptance_release_blocker".to_string());
            }
            if request.visual_checks_passed == Some(false) {
                blockers.push("ltl_acceptance_visual_check_missing".to_string());
            }
            if request.accessibility_passed == Some(false) {
                blockers.push("ltl_acceptance_accessibility_missing".to_string());
            }
            if request.smoke_evidence == Some(false) {
                blockers.push("ltl_acceptance_smoke_evidence_missing".to_string());
            }
            if request.owner_approved == Some(false) {
                blockers.push("ltl_acceptance_owner_approval_missing".to_string());
            }
            if request.accounting_ready == Some(false) {
                blockers.push("ltl_accounting_readiness_blocked".to_string());
            }
            if request.provider_ready == Some(false) {
                blockers.push("ltl_provider_readiness_blocked".to_string());
            }
            if request.closeout_complete == Some(false) {
                blockers.push("ltl_closeout_not_ready".to_string());
            }
        }
        _ => {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "ltl_enterprise_control_domain_invalid",
            ))
        }
    }
    blockers.sort();
    blockers.dedup();
    Ok(blockers)
}

fn ltl_enterprise_snapshot_blockers(
    control_domain: &str,
    snapshot: &LtlOrderExecutionSnapshot,
) -> Vec<String> {
    let mut blockers = Vec::new();
    if matches!(control_domain, "closeout" | "freeze") {
        if !matches!(
            snapshot.status.as_str(),
            "delivered" | "billing_ready" | "billed" | "closed"
        ) {
            blockers.push("ltl_closeout_not_ready".to_string());
        }
        if snapshot.pod_document_count == 0 {
            blockers.push("missing_pod_blocker".to_string());
        }
        if snapshot.open_claim_blocker_count > 0 {
            blockers.push("open_claim_blocker".to_string());
        }
        if snapshot.required_document_missing_count > 0 {
            blockers.push("documents_incomplete_blocker".to_string());
        }
        if snapshot.unapproved_accessorial_count > 0 {
            blockers.push("accessorials_unapproved_blocker".to_string());
        }
    }
    if matches!(control_domain, "data_quality" | "freeze") {
        if snapshot.selected_carrier.is_none() {
            blockers.push("missing_carrier".to_string());
        }
        if snapshot
            .tender_state
            .as_deref()
            .is_some_and(|state| state == "failed")
        {
            blockers.push("stale_tender".to_string());
        }
        if snapshot.unresolved_exception_count > 0 {
            blockers.push("unresolved_exception".to_string());
        }
        if snapshot.carrier_invoice_count == 0
            && matches!(snapshot.billing_state.as_str(), "ready" | "closed")
        {
            blockers.push("missing_invoice".to_string());
        }
    }
    blockers.sort();
    blockers.dedup();
    blockers
}

fn ltl_enterprise_control_state(
    _control_domain: &str,
    control_type: &str,
    request: &LtlEnterpriseControlRequest,
    blockers: &[String],
) -> Result<String, Response> {
    if let Some(state) = clean_optional(&request.control_state) {
        let normalized = state.to_ascii_lowercase().replace([' ', '-'], "_");
        if ltl_enterprise_control_state_allowed(&normalized) {
            return Ok(normalized);
        }
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_enterprise_control_state_invalid",
        ));
    }
    if !blockers.is_empty() {
        return Ok("blocked".to_string());
    }
    let state = match control_type {
        "customer_notification_previewed" => "previewed",
        "customer_notification_sent" | "provider_notification_sent" => "sent",
        "carrier_communication_created" | "notification_retried" => "queued",
        "liability_approved"
        | "high_value_approved"
        | "settlement_approved"
        | "margin_approved" => "approved",
        "data_quality_remediated" => "remediated",
        "bulk_reviewed" => "reviewed",
        "closeout_recorded" => "closed",
        "closeout_reopened" => "reopened",
        "closeout_override_recorded" => "approved",
        _ => "accepted",
    };
    Ok(state.to_string())
}

fn ltl_enterprise_control_state_allowed(state: &str) -> bool {
    matches!(
        state,
        "draft"
            | "previewed"
            | "queued"
            | "sent"
            | "approved"
            | "blocked"
            | "ready"
            | "remediated"
            | "suppressed"
            | "reviewed"
            | "closed"
            | "reopened"
            | "accepted"
            | "failed"
    )
}

fn ltl_enterprise_evidence(
    control_domain: &str,
    control_type: &str,
    request: &LtlEnterpriseControlRequest,
    evidence_input: &Value,
) -> Value {
    redact_ltl_value(json!({
        "control_domain": control_domain,
        "control_type": control_type,
        "issue_type": request.issue_type,
        "remediation_action": request.remediation_action,
        "declared_value_cents": request.declared_value_cents,
        "carrier_liability_cents": request.carrier_liability_cents,
        "excess_insurance_cents": request.excess_insurance_cents,
        "settlement_cents": request.settlement_cents,
        "high_value_threshold_cents": request.high_value_threshold_cents,
        "approval_state": request.approval_state,
        "approved_by": request.approved_by,
        "carrier": request.carrier,
        "carrier_supports_high_value": request.carrier_supports_high_value,
        "required_document_ids": request.required_document_ids,
        "restricted_commodity": request.restricted_commodity,
        "notification_event": request.notification_event,
        "recipient_scope": request.recipient_scope,
        "template_id": request.template_id,
        "provider_state": request.provider_state,
        "notification_id": request.notification_id,
        "communication_id": request.communication_id,
        "retry_of": request.retry_of,
        "margin_impact_cents": request.margin_impact_cents,
        "redaction_applied": request.redaction_applied,
        "manager_override": request.manager_override,
        "route_docs_complete": request.route_docs_complete,
        "evidence_current": request.evidence_current,
        "release_blockers": request.release_blockers,
        "visual_checks_passed": request.visual_checks_passed,
        "accessibility_passed": request.accessibility_passed,
        "smoke_evidence": request.smoke_evidence,
        "accounting_ready": request.accounting_ready,
        "provider_ready": request.provider_ready,
        "closeout_complete": request.closeout_complete,
        "operator_evidence": evidence_input,
        "restricted_margin": "redacted",
        "raw_provider_payload": "redacted",
        "private_notes": "redacted",
    }))
}

fn ltl_enterprise_duplicate_key(
    control_domain: &str,
    control_type: &str,
    request: &LtlEnterpriseControlRequest,
) -> Option<String> {
    clean_optional(&request.duplicate_key).or_else(|| {
        if control_domain == "notification" {
            request
                .notification_id
                .map(|id| format!("{control_domain}:{control_type}:{id}"))
                .or_else(|| {
                    request
                        .retry_of
                        .map(|id| format!("{control_domain}:retry:{id}"))
                })
        } else {
            None
        }
    })
}

fn ltl_notification_event_allowed(event: &str) -> bool {
    matches!(
        event.trim(),
        "tender"
            | "pickup"
            | "delay"
            | "exception"
            | "pod"
            | "claim"
            | "dispute"
            | "invoice_variance"
            | "rebill"
            | "cancellation"
            | "closeout"
    )
}

fn ltl_data_quality_issue_allowed(issue: &str) -> bool {
    matches!(
        issue.trim(),
        "missing_provider_credentials"
            | "provider_outage"
            | "stale_tender"
            | "stale_tracking"
            | "missing_pod"
            | "unresolved_exception"
            | "open_claim"
            | "missing_invoice"
            | "invoice_variance"
            | "missing_bill_to"
            | "unapproved_accessorial"
            | "reweigh_reclass_dispute"
            | "overcharge_dispute"
            | "missing_route_docs"
            | "missing_smoke_evidence"
            | "missing_pro"
            | "missing_bol"
            | "missing_carrier"
            | "duplicate_reference"
            | "orphaned_tracking_event"
    )
}

fn ltl_data_quality_remediation_allowed(action: &str) -> bool {
    matches!(
        action.trim(),
        "request_credentials"
            | "record_outage"
            | "refresh_tender"
            | "refresh_tracking"
            | "request_pod"
            | "resolve_exception"
            | "review_claim"
            | "request_invoice"
            | "review_invoice_variance"
            | "update_bill_to"
            | "approve_accessorial"
            | "review_reweigh_reclass"
            | "review_overcharge_dispute"
            | "update_route_docs"
            | "attach_smoke_evidence"
            | "request_pro"
            | "request_bol"
            | "assign_carrier"
            | "merge_duplicate_reference"
            | "link_tracking_event"
            | "bulk_review"
            | "suppress_false_positive"
    )
}

fn ltl_enterprise_redacted_fields() -> Vec<&'static str> {
    vec![
        "restricted_liability",
        "insurance_details",
        "restricted_commodity",
        "claim_settlement",
        "restricted_rates",
        "carrier_cost",
        "customer_sell",
        "margin",
        "private_tariffs",
        "provider_rates",
        "negotiated_discounts",
        "invoice_variance",
        "raw_provider_payload",
        "credentials",
        "tokens",
        "private_notes",
    ]
}

fn can_view_ltl_orders(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_VIEW)
        || has_permission(user, LTL_ORDERS_ADMIN)
        || has_permission(user, SEARCH_ADMIN)
}

fn can_create_ltl_orders(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_CREATE)
        || has_permission(user, LTL_ORDERS_ADMIN)
        || has_permission(user, SEARCH_ADMIN)
}

fn can_edit_ltl_orders(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_EDIT)
        || has_permission(user, LTL_ORDERS_ADMIN)
        || has_permission(user, SEARCH_ADMIN)
}

fn can_replay_ltl_orders(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_REPLAY)
        || has_permission(user, LTL_ORDERS_ADMIN)
        || has_permission(user, SEARCH_ADMIN)
}

fn can_admin_ltl_orders(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_ADMIN) || has_permission(user, SEARCH_ADMIN)
}

fn can_rate_ltl_orders(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_RATE)
        || has_permission(user, LTL_ORDERS_EDIT)
        || can_admin_ltl_orders(user)
}

fn can_select_ltl_carrier(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_SELECT_CARRIER)
        || has_permission(user, LTL_ORDERS_EDIT)
        || can_admin_ltl_orders(user)
}

fn can_tender_ltl_orders(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_TENDER)
        || has_permission(user, LTL_ORDERS_EDIT)
        || can_admin_ltl_orders(user)
}

fn can_manage_ltl_appointments(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_APPOINTMENTS)
        || has_permission(user, LTL_ORDERS_EDIT)
        || can_admin_ltl_orders(user)
}

fn can_manage_ltl_documents(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_DOCUMENTS)
        || has_permission(user, LTL_ORDERS_EDIT)
        || can_admin_ltl_orders(user)
}

fn can_manage_ltl_tracking(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_TRACKING)
        || has_permission(user, LTL_ORDERS_EDIT)
        || can_admin_ltl_orders(user)
}

fn can_view_ltl_billing(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_BILLING)
        || has_permission(user, LTL_ORDERS_VIEW)
        || can_admin_ltl_orders(user)
}

fn can_view_ltl_customer_accessorials(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_CUSTOMER_VISIBILITY)
        || has_permission(user, LTL_ORDERS_BILLING)
        || has_permission(user, LTL_ORDERS_VIEW)
        || can_admin_ltl_orders(user)
}

fn can_view_ltl_financials(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_BILLING) || can_admin_ltl_orders(user)
}

fn can_view_ltl_audit(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_AUDIT) || can_admin_ltl_orders(user)
}

fn can_cancel_ltl_orders(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_CANCEL)
        || has_permission(user, LTL_ORDERS_EDIT)
        || can_admin_ltl_orders(user)
}

fn can_manage_ltl_provider_operations(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_PROVIDER_OPERATIONS) || can_admin_ltl_orders(user)
}

fn can_manage_ltl_notifications(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_NOTIFICATIONS)
        || has_permission(user, LTL_ORDERS_CUSTOMER_VISIBILITY)
        || can_admin_ltl_orders(user)
}

fn can_manage_ltl_accounting_audit(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_ACCOUNTING_AUDIT)
        || has_permission(user, LTL_ORDERS_BILLING)
        || can_admin_ltl_orders(user)
}

fn can_manage_ltl_disputes(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_DISPUTE_MANAGEMENT)
        || has_permission(user, LTL_ORDERS_CLAIMS)
        || can_admin_ltl_orders(user)
}

fn can_manage_ltl_closeout(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_CLOSEOUT)
        || has_permission(user, LTL_ORDERS_BILLING)
        || can_admin_ltl_orders(user)
}

fn can_manage_ltl_billing(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_BILLING) || can_admin_ltl_orders(user)
}

fn can_manage_ltl_reweigh_reclass(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_BILLING)
        || has_permission(user, LTL_ORDERS_DISPUTE_MANAGEMENT)
        || has_permission(user, LTL_ORDERS_CLAIMS)
        || can_admin_ltl_orders(user)
}

fn can_manage_ltl_accessorial_controls(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_BILLING)
        || has_permission(user, LTL_ORDERS_DOCUMENTS)
        || has_permission(user, LTL_ORDERS_EDIT)
        || can_admin_ltl_orders(user)
}

fn can_manage_ltl_claims(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_CLAIMS)
        || has_permission(user, LTL_ORDERS_BILLING)
        || can_admin_ltl_orders(user)
}

fn can_manage_ltl_exceptions(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_EXCEPTIONS)
        || has_permission(user, LTL_ORDERS_TRACKING)
        || can_admin_ltl_orders(user)
}

fn can_export_ltl_orders(user: &AuthUser) -> bool {
    has_permission(user, LTL_ORDERS_EXPORT)
        || has_permission(user, "search.export")
        || can_admin_ltl_orders(user)
}

fn normalized_company_name(user: &AuthUser) -> Option<String> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|company| !company.is_empty())
        .map(str::to_string)
}

fn ltl_cancellation_stage_for_status(status: &str) -> Option<&'static str> {
    match status.trim() {
        "draft" | "rated" | "carrier_selected" => Some("before_tender"),
        "tendered" | "booked" => Some("after_tender"),
        "pickup_scheduled" => Some("after_pickup_request"),
        "picked_up" | "in_transit" | "out_for_delivery" | "delivered" | "billing_ready"
        | "billed" => Some("after_pickup"),
        _ => None,
    }
}

fn ltl_cancellation_stage_requires_carrier(stage: &str) -> bool {
    matches!(
        stage,
        "after_tender" | "after_pickup_request" | "after_pickup"
    )
}

fn ltl_cancellation_stage_requires_tender(stage: &str) -> bool {
    matches!(
        stage,
        "after_tender" | "after_pickup_request" | "after_pickup"
    )
}

fn ltl_cancellation_stage_requires_pickup_confirmation(stage: &str) -> bool {
    matches!(stage, "after_pickup_request" | "after_pickup")
}

fn ltl_cancellation_notification_state_for_stage(stage: &str) -> &'static str {
    match stage {
        "before_tender" => "not_required",
        "after_tender" => "carrier_notification_required",
        "after_pickup_request" => "pickup_cancellation_required",
        "after_pickup" => "return_or_terminal_disposition_required",
        _ => "manual_review_required",
    }
}

fn ltl_normalize_claim_type(value: &str) -> Result<String, Response> {
    let normalized = value.trim().to_ascii_lowercase().replace([' ', '-'], "_");
    match normalized.as_str() {
        "damage" | "shortage" | "loss" | "lost_freight" | "refusal" | "concealed_damage"
        | "overage" => Ok(if normalized == "lost_freight" {
            "loss".to_string()
        } else {
            normalized
        }),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_claim_source_invalid",
        )),
    }
}

fn ltl_normalize_claim_status(value: &str) -> Result<String, Response> {
    let normalized = value.trim().to_ascii_lowercase().replace([' ', '-'], "_");
    match normalized.as_str() {
        "evidence_pending" | "draft" | "open" => Ok("draft".to_string()),
        "filed" | "submitted" => Ok("submitted".to_string()),
        "carrier_review" | "in_review" => Ok("in_review".to_string()),
        "resolved" | "approved" => Ok("approved".to_string()),
        "denied" => Ok("denied".to_string()),
        "closed" => Ok("closed".to_string()),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_claim_status_invalid",
        )),
    }
}

fn ltl_normalize_exception_type(value: &str) -> Result<String, Response> {
    let normalized = value.trim().to_ascii_lowercase().replace([' ', '-'], "_");
    match normalized.as_str() {
        "pickup"
        | "missed_pickup"
        | "terminal"
        | "terminal_hold"
        | "delivery"
        | "appointment"
        | "appointment_missed"
        | "weather"
        | "damaged_freight"
        | "damage"
        | "refused_delivery"
        | "missing_document"
        | "reweigh"
        | "reclass"
        | "billing"
        | "billing_exception"
        | "carrier_no_response"
        | "delayed_linehaul" => Ok(normalized),
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_exception_type_invalid",
        )),
    }
}

fn ltl_normalize_bulk_action(value: &str) -> Result<String, Response> {
    let normalized = value.trim().to_ascii_lowercase().replace([' ', '-'], "_");
    match normalized.as_str() {
        "assign_owner" | "request_tracking" | "update_status" | "archive" | "export"
        | "print_packet" | "print_labels_bol" | "labels" | "documents" | "review_only" => {
            Ok(normalized)
        }
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_bulk_action_invalid",
        )),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlWorkflowContract {
    route_scope: &'static str,
    routes: &'static [&'static str],
    states: &'static [&'static str],
    evidence_fields: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlLinkedWorkflowContract {
    route_scope: &'static str,
    routes: &'static [&'static str],
    linked_context: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlCarrierServiceSelectionContract {
    service_options: &'static [&'static str],
    eligibility_blockers: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlFreightClassificationContract {
    fields: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlAccessorialWorkflowContract {
    codes: &'static [&'static str],
    states: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlReferenceGovernanceContract {
    required_reference_types: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlTrackingSyncContract {
    routes: &'static [&'static str],
    synced_fields: &'static [&'static str],
    sync_states: &'static [&'static str],
    evidence_sources: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlDocumentGenerationContract {
    routes: &'static [&'static str],
    document_types: &'static [&'static str],
    source_data: &'static [&'static str],
    lifecycle: &'static [&'static str],
    redacted_fields: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlBillingReadinessContract {
    routes: &'static [&'static str],
    comparisons: &'static [&'static str],
    blockers: &'static [&'static str],
    states: &'static [&'static str],
    redacted_fields: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlClaimsOsdContract {
    routes: &'static [&'static str],
    claim_types: &'static [&'static str],
    linked_context: &'static [&'static str],
    statuses: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlExceptionWorkflowContract {
    routes: &'static [&'static str],
    exception_types: &'static [&'static str],
    fields: &'static [&'static str],
    lifecycle: &'static [&'static str],
    customer_visible_fields: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlCustomerVisibilityPolicyContract {
    route: &'static str,
    allowlisted_fields: &'static [&'static str],
    denied_fields: &'static [&'static str],
    consumers: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlNotificationRoutingContract {
    routes: &'static [&'static str],
    events: &'static [&'static str],
    recipients: &'static [&'static str],
    controls: &'static [&'static str],
    failure_states: &'static [&'static str],
    redacted_fields: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlBulkActionsContract {
    routes: &'static [&'static str],
    actions: &'static [&'static str],
    review_states: &'static [&'static str],
    requirements: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlImportReplayContract {
    routes: &'static [&'static str],
    import_sources: &'static [&'static str],
    replay_targets: &'static [&'static str],
    rejection_states: &'static [&'static str],
    evidence_fields: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlRouteFailureMatrixContract {
    route_families: &'static [&'static str],
    failure_states: &'static [&'static str],
    ui_requirements: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlVisualContract {
    surfaces: &'static [&'static str],
    states: &'static [&'static str],
    banned_patterns: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlExportControlsContract {
    routes: &'static [&'static str],
    formats: &'static [&'static str],
    metadata_fields: &'static [&'static str],
    redacted_fields: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlAccessibilityContract {
    surfaces: &'static [&'static str],
    checks: &'static [&'static str],
    failure_modes: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlPostDeploySmokeContract {
    routes: &'static [&'static str],
    workflows: &'static [&'static str],
    evidence_fields: &'static [&'static str],
    blocker_states: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlRateQuoteAuditTrailContract {
    routes: &'static [&'static str],
    preserved_fields: &'static [&'static str],
    permitted_surfaces: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlQuoteInvoiceVarianceContract {
    routes: &'static [&'static str],
    tolerance_keys: &'static [&'static str],
    outcomes: &'static [&'static str],
    redacted_fields: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlDimensionalWeightExplanationContract {
    routes: &'static [&'static str],
    inputs: &'static [&'static str],
    outputs: &'static [&'static str],
    redacted_fields: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlTerminalEventModelContract {
    routes: &'static [&'static str],
    event_types: &'static [&'static str],
    linked_surfaces: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlAppointmentDeliveryRulesContract {
    routes: &'static [&'static str],
    states: &'static [&'static str],
    linked_surfaces: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlConsigneeContactGovernanceContract {
    routes: &'static [&'static str],
    actions: &'static [&'static str],
    surfaces: &'static [&'static str],
    redacted_fields: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlMultiPieceShipmentContract {
    routes: &'static [&'static str],
    piece_fields: &'static [&'static str],
    piece_states: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlReweighReclassDisputePacketContract {
    routes: &'static [&'static str],
    required_evidence: &'static [&'static str],
    linked_workflows: &'static [&'static str],
    redacted_fields: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlPickupConfirmationIdempotencyContract {
    routes: &'static [&'static str],
    duplicate_sources: &'static [&'static str],
    suppressed_outputs: &'static [&'static str],
    evidence_fields: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlDataQualityDashboardContract {
    routes: &'static [&'static str],
    issues: &'static [&'static str],
    remediation_actions: &'static [&'static str],
    controls: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlCustomerTariffProfileRulesContract {
    routes: &'static [&'static str],
    rule_fields: &'static [&'static str],
    enforcement_surfaces: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlCloseoutChecklistContract {
    routes: &'static [&'static str],
    required_evidence: &'static [&'static str],
    blocker_states: &'static [&'static str],
    override_fields: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LtlFinalProductionAcceptanceGateContract {
    routes: &'static [&'static str],
    required_evidence: &'static [&'static str],
    blocker_states: &'static [&'static str],
    report_fields: &'static [&'static str],
    stable_errors: &'static [&'static str],
}

fn ltl_quote_workflow_contract() -> LtlWorkflowContract {
    LtlWorkflowContract {
        route_scope: "ltl_quote_workflow",
        routes: &[
            "POST /api/ltl/orders/:order_id/quotes/request",
            "GET /api/ltl/orders/:order_id/quotes/compare",
            "POST /api/ltl/orders/:order_id/quotes/:quote_id/select",
            "POST /api/ltl/orders/:order_id/quotes/:quote_id/expire",
            "POST /api/ltl/orders/:order_id/quotes/:quote_id/reject",
            "POST /api/ltl/orders/:order_id/quotes/:quote_id/requote",
            "GET /api/ltl/orders/:order_id/quotes/audit",
            "POST /api/ltl/orders/quotes/:quote_id/convert",
        ],
        states: &[
            "requested",
            "compared",
            "selected",
            "expired",
            "rejected",
            "requote",
            "converted",
        ],
        evidence_fields: &[
            "carrier",
            "service_level",
            "transit_estimate",
            "accessorials",
            "quote_expiration",
            "customer_rules",
            "rate_visibility",
            "audit_evidence",
        ],
    }
}

fn ltl_quote_workflow_permission(action: &str) -> &'static str {
    match action {
        "request" | "compare" | "select" | "expire" | "reject" | "requote" => LTL_ORDERS_RATE,
        "audit" => LTL_ORDERS_AUDIT,
        "convert" => LTL_ORDERS_CREATE,
        _ => LTL_ORDERS_ADMIN,
    }
}

fn ltl_quote_workflow_audit_event(action: &str) -> &'static str {
    match action {
        "request" => "ltl_quote_requested",
        "compare" => "ltl_quote_compared",
        "select" => "ltl_quote_selected",
        "expire" => "ltl_quote_expired",
        "reject" => "ltl_quote_rejected",
        "requote" => "ltl_quote_requote_requested",
        "convert" => "ltl_quote_converted_to_order",
        _ => "ltl_quote_workflow_reviewed",
    }
}

fn ltl_pickup_workflow_contract() -> LtlLinkedWorkflowContract {
    LtlLinkedWorkflowContract {
        route_scope: "ltl_pickup_workflow",
        routes: &[
            "POST /api/ltl/orders/:order_id/pickup/request",
            "POST /api/ltl/orders/:order_id/pickup/confirm",
            "POST /api/ltl/orders/:order_id/pickup/dock-ready",
            "POST /api/ltl/orders/:order_id/pickup/missed",
            "POST /api/ltl/orders/:order_id/pickup/reschedule",
            "GET /api/ltl/orders/:order_id/pickup/documents",
            "POST /api/ltl/orders/:order_id/pickup/documents",
            "POST /api/ltl/orders/:order_id/pickup/exceptions",
            "GET /api/ltl/orders/:order_id/pickup/manifests",
            "POST /api/ltl/orders/:order_id/pickup/manifests",
            "GET /api/ltl/orders/:order_id/pickup/signoffs",
            "POST /api/ltl/orders/:order_id/pickup/signoffs",
            "GET /api/ltl/orders/:order_id/pickup/dock-events",
            "POST /api/ltl/orders/:order_id/pickup/dock-events",
            "POST /api/ltl/orders/:order_id/pickup/appointments/:appointment_id/link",
        ],
        linked_context: &[
            "shipper",
            "facility_rules",
            "carrier",
            "documents",
            "tracking",
            "notifications",
            "audit_history",
        ],
    }
}

fn ltl_pickup_workflow_permission(action: &str) -> &'static str {
    match action {
        "request" | "confirm" | "dock_ready" | "missed" | "reschedule" => LTL_ORDERS_APPOINTMENTS,
        "manifest" | "signoff" | "appointment_link" => LTL_ORDERS_APPOINTMENTS,
        "documents" => LTL_ORDERS_DOCUMENTS,
        "exceptions" | "dock_event" => LTL_ORDERS_TRACKING,
        _ => LTL_ORDERS_ADMIN,
    }
}

fn ltl_pickup_workflow_audit_event(action: &str) -> &'static str {
    match action {
        "request" => "ltl_pickup_requested",
        "confirm" => "ltl_pickup_confirmed",
        "dock_ready" => "ltl_pickup_dock_ready_recorded",
        "missed" => "ltl_pickup_missed_recorded",
        "reschedule" => "ltl_pickup_rescheduled",
        "documents" => "ltl_pickup_documents_linked",
        "exceptions" => "ltl_pickup_exception_recorded",
        "manifest" => "ltl_pickup_manifest_recorded",
        "signoff" => "ltl_pickup_signoff_recorded",
        "dock_event" => "ltl_pickup_dock_event_recorded",
        "appointment_link" => "ltl_pickup_appointment_linked",
        _ => "ltl_pickup_workflow_reviewed",
    }
}

fn ltl_carrier_service_selection_contract() -> LtlCarrierServiceSelectionContract {
    LtlCarrierServiceSelectionContract {
        service_options: &[
            "guaranteed_service",
            "liftgate",
            "inside_delivery",
            "residential",
            "limited_access",
            "appointment",
        ],
        eligibility_blockers: &[
            "customer",
            "commodity",
            "lane",
            "equipment",
            "compliance",
            "facility",
        ],
    }
}

fn ltl_carrier_service_selection_decision(
    eligible: bool,
    _reason: &str,
) -> Result<&'static str, &'static str> {
    if eligible {
        Ok("ltl_carrier_service_selected")
    } else {
        Err("ltl_carrier_service_selection_denied")
    }
}

fn ltl_freight_classification_contract() -> LtlFreightClassificationContract {
    LtlFreightClassificationContract {
        fields: &[
            "NMFC",
            "freight_class",
            "density",
            "dimensions",
            "weight",
            "pallet_count",
            "stackable_state",
            "hazmat",
            "temperature",
            "fragile",
            "high_value",
            "special_handling",
        ],
    }
}

fn ltl_density_lbs_per_cubic_foot(
    weight_lbs: f64,
    length_in: f64,
    width_in: f64,
    height_in: f64,
) -> Option<f64> {
    if weight_lbs <= 0.0 || length_in <= 0.0 || width_in <= 0.0 || height_in <= 0.0 {
        return None;
    }
    let cubic_feet = (length_in * width_in * height_in) / 1728.0;
    Some(((weight_lbs / cubic_feet) * 10.0).round() / 10.0)
}

fn ltl_freight_classification_validate(
    nmfc: &str,
    freight_class: f64,
) -> Result<&'static str, &'static str> {
    if nmfc.trim().is_empty() {
        return Err("ltl_freight_nmfc_required");
    }
    if !(50.0..=500.0).contains(&freight_class) {
        return Err("ltl_freight_class_invalid");
    }
    Ok("ltl_freight_classification_valid")
}

fn ltl_accessorial_workflow_contract() -> LtlAccessorialWorkflowContract {
    LtlAccessorialWorkflowContract {
        codes: &[
            "liftgate",
            "residential",
            "inside_pickup",
            "inside_delivery",
            "limited_access",
            "appointment",
            "sort_seg",
            "detention",
            "reweigh",
            "reclass",
            "redelivery",
            "storage",
            "notification",
        ],
        states: &[
            "requested",
            "approved",
            "rejected",
            "disputed",
            "billed",
            "customer_visible",
        ],
    }
}

fn ltl_accessorial_transition(current: &str, next: &str) -> Result<&'static str, &'static str> {
    if matches!(current, "billed") && next != "customer_visible" {
        return Err("ltl_accessorial_terminal_state");
    }
    match next {
        "requested" => Ok("requested"),
        "approved" => Ok("approved"),
        "rejected" => Ok("rejected"),
        "disputed" => Ok("disputed"),
        "billed" => Ok("billed"),
        "customer_visible" => Ok("customer_visible"),
        _ => Err("ltl_accessorial_state_invalid"),
    }
}

fn ltl_reference_governance_contract() -> LtlReferenceGovernanceContract {
    LtlReferenceGovernanceContract {
        required_reference_types: &[
            "PRO", "BOL", "PO", "pickup", "delivery", "quote", "invoice", "customer", "carrier",
            "external",
        ],
    }
}

fn ltl_reference_governance_validate(
    references: &[&str],
    required_types: &[&str],
) -> Result<&'static str, &'static str> {
    let mut seen = std::collections::BTreeSet::new();
    for reference in references {
        let normalized = reference.trim().to_ascii_lowercase();
        if !seen.insert(normalized) {
            return Err("ltl_reference_duplicate");
        }
    }

    for required in required_types {
        let required_prefix = format!("{}:", required.trim().to_ascii_lowercase());
        if !references.iter().any(|reference| {
            reference
                .trim()
                .to_ascii_lowercase()
                .starts_with(&required_prefix)
        }) {
            return Err("ltl_reference_required");
        }
    }
    Ok("ltl_reference_governance_valid")
}

fn ltl_tracking_sync_contract() -> LtlTrackingSyncContract {
    LtlTrackingSyncContract {
        routes: &[
            "GET /api/ltl/orders/:order_id/tracking-events",
            "POST /api/ltl/orders/:order_id/tracking-events",
            "POST /api/ltl/orders/:order_id/tracking-sync",
            "GET /api/ltl/orders/:order_id/terminal-history",
        ],
        synced_fields: &[
            "carrier_tracking",
            "pro_events",
            "pickup_eta",
            "delivery_eta",
            "terminal_events",
            "stale_events",
            "delivered_unverified",
            "exceptions",
        ],
        sync_states: &[
            "synced",
            "stale_event",
            "duplicate_event",
            "delivered_unverified",
            "provider_gap",
        ],
        evidence_sources: &["carrier", "PRO", "provider", "manual", "terminal", "audit"],
        stable_errors: &[
            "ltl_tracking_event_not_permitted",
            "ltl_tracking_event_idempotency_conflict",
            "ltl_tracking_sync_duplicate",
            "ltl_tracking_provider_gap",
            "ltl_tracking_cross_company_forbidden",
            "ltl_tracking_event_audit_failed",
        ],
    }
}

fn ltl_tracking_sync_decision(
    event_type: &str,
    provider_event_id: Option<&str>,
    seen_provider_event_ids: &[&str],
    has_pod: bool,
    stale: bool,
    provider_gap: bool,
) -> Result<&'static str, &'static str> {
    if provider_gap {
        return Err("ltl_tracking_provider_gap");
    }
    if let Some(provider_event_id) = provider_event_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if seen_provider_event_ids
            .iter()
            .any(|seen| seen.trim() == provider_event_id)
        {
            return Err("ltl_tracking_sync_duplicate");
        }
    }
    if event_type == "delivered" && !has_pod {
        return Ok("delivered_unverified");
    }
    if stale {
        return Ok("stale_event");
    }
    Ok("synced")
}

fn ltl_document_generation_contract() -> LtlDocumentGenerationContract {
    LtlDocumentGenerationContract {
        routes: &[
            "GET /api/ltl/orders/:order_id/documents",
            "POST /api/ltl/orders/:order_id/documents",
            "POST /api/ltl/orders/:order_id/documents/generate",
            "GET /api/ltl/orders/:order_id/documents/:document_id/export",
            "GET /api/ltl/orders/:order_id/labels",
            "POST /api/ltl/orders/:order_id/labels",
        ],
        document_types: &[
            "bol",
            "shipping_label",
            "rate_confirmation",
            "pod",
            "invoice_packet",
            "claim_packet",
            "pickup_document",
        ],
        source_data: &[
            "order",
            "shipper",
            "consignee",
            "carrier",
            "classification",
            "accessorials",
            "audit_references",
        ],
        lifecycle: &["generate", "preview", "store", "export", "link"],
        redacted_fields: &[
            "document_contents",
            "unsafe_scan_payload",
            "private_notes",
            "provider_payload",
            "margin",
        ],
        stable_errors: &[
            "ltl_document_not_permitted",
            "ltl_document_type_invalid",
            "ltl_document_missing_data",
            "ltl_document_export_not_permitted",
            "ltl_document_audit_failed",
        ],
    }
}

fn ltl_document_generation_decision(
    document_type: &str,
    has_required_data: bool,
    permissions: &[&str],
) -> Result<&'static str, &'static str> {
    let contract = ltl_document_generation_contract();
    if !permissions
        .iter()
        .any(|permission| matches!(*permission, LTL_ORDERS_DOCUMENTS | LTL_ORDERS_ADMIN))
    {
        return Err("ltl_document_not_permitted");
    }
    if !contract
        .document_types
        .iter()
        .any(|candidate| candidate == &document_type.trim())
    {
        return Err("ltl_document_type_invalid");
    }
    if !has_required_data {
        return Err("ltl_document_missing_data");
    }
    Ok("generated")
}

fn ltl_billing_readiness_contract() -> LtlBillingReadinessContract {
    LtlBillingReadinessContract {
        routes: &[
            "GET /api/ltl/orders/:order_id/billing-readiness",
            "POST /api/ltl/orders/:order_id/billing-handoff",
        ],
        comparisons: &[
            "quote_vs_actual",
            "accessorial_approval",
            "reweigh",
            "reclass",
            "dispute_state",
            "invoice_hold",
            "margin_visibility",
            "customer_billing_state",
            "carrier_pay_state",
        ],
        blockers: &[
            "missing POD",
            "missing carrier invoice",
            "missing selected quote or rate",
            "unapproved accessorial",
            "unresolved exception",
            "open claim blocker",
            "missing required document",
        ],
        states: &[
            "billing_ready",
            "billing_hold",
            "invoice_hold",
            "carrier_pay_hold",
        ],
        redacted_fields: &[
            "margin",
            "cost",
            "private_notes",
            "provider_payloads",
            "customer_billing_rules",
        ],
    }
}

fn ltl_claims_osd_contract() -> LtlClaimsOsdContract {
    LtlClaimsOsdContract {
        routes: &[
            "GET /api/ltl/orders/:order_id/claims",
            "POST /api/ltl/orders/:order_id/claims",
            "PATCH /api/ltl/orders/:order_id/claims/:claim_id",
            "POST /api/ltl/orders/:order_id/claims/:claim_id/documents",
        ],
        claim_types: &[
            "shortage",
            "damage",
            "concealed_damage",
            "refusal",
            "lost_freight",
            "overage",
            "misdelivery",
        ],
        linked_context: &[
            "documents",
            "photos",
            "POD",
            "carrier",
            "customer",
            "invoice_hold",
            "tasks",
            "notifications",
            "audit_history",
        ],
        statuses: &[
            "evidence_pending",
            "filed",
            "carrier_review",
            "resolved",
            "denied",
            "closed",
        ],
        stable_errors: &[
            "ltl_claim_not_permitted",
            "ltl_claim_source_invalid",
            "ltl_claim_document_required",
            "ltl_claim_deadline_required",
            "ltl_claim_status_invalid",
            "ltl_claim_audit_failed",
        ],
    }
}

fn ltl_claim_transition(current: &str, next: &str) -> Result<&'static str, &'static str> {
    let valid = ltl_claims_osd_contract().statuses.contains(&next);
    if !valid {
        return Err("ltl_claim_status_invalid");
    }
    if current == "closed" && next != "closed" {
        return Err("ltl_claim_terminal_state");
    }
    Ok("ltl_claim_status_updated")
}

fn ltl_exception_workflow_contract() -> LtlExceptionWorkflowContract {
    LtlExceptionWorkflowContract {
        routes: &[
            "GET /api/ltl/orders/:order_id/exceptions",
            "POST /api/ltl/orders/:order_id/exceptions",
            "POST /api/ltl/orders/:order_id/exceptions/:exception_id/escalations",
            "POST /api/ltl/orders/:order_id/exceptions/:exception_id/resolution",
        ],
        exception_types: &[
            "missed_pickup",
            "delayed_linehaul",
            "appointment_missed",
            "terminal_hold",
            "damage",
            "lost_freight",
            "address_correction",
            "reweigh",
            "reclass",
            "billing_hold",
            "carrier_no_response",
        ],
        fields: &[
            "owner",
            "severity",
            "reason",
            "due_time",
            "next_action",
            "customer_visibility",
            "resolution",
            "audit_history",
        ],
        lifecycle: &["open", "escalated", "customer_visible", "resolved"],
        customer_visible_fields: &[
            "exception_id",
            "type",
            "severity",
            "next_action",
            "due_time",
            "customer_summary",
        ],
        stable_errors: &[
            "ltl_exception_not_permitted",
            "ltl_exception_owner_required",
            "ltl_exception_reason_required",
            "ltl_exception_idempotency_conflict",
            "ltl_exception_audit_failed",
        ],
    }
}

fn ltl_exception_transition(current: &str, next: &str) -> Result<&'static str, &'static str> {
    if !ltl_exception_workflow_contract().lifecycle.contains(&next) {
        return Err("ltl_exception_state_invalid");
    }
    if current == "resolved" && next != "resolved" {
        return Err("ltl_exception_terminal_state");
    }
    Ok("ltl_exception_state_updated")
}

fn ltl_customer_visibility_policy_contract() -> LtlCustomerVisibilityPolicyContract {
    LtlCustomerVisibilityPolicyContract {
        route: "GET /api/ltl/orders/:order_id/customer-visibility",
        allowlisted_fields: &[
            "status",
            "tracking",
            "pickup",
            "delivery_eta",
            "documents",
            "claims",
            "exceptions",
            "charges",
            "accessorials",
        ],
        denied_fields: &[
            "internal_notes",
            "margin",
            "provider_payloads",
            "restricted_contact_data",
            "audit_internals",
            "override_details",
            "cross_company_data",
        ],
        consumers: &["customer_portal", "export", "notification"],
    }
}

fn ltl_customer_visibility_field_decision(field: &str) -> Result<&'static str, &'static str> {
    let contract = ltl_customer_visibility_policy_contract();
    let field = field.trim();
    if contract.denied_fields.contains(&field) {
        return Err("ltl_customer_visibility_field_denied");
    }
    if contract.allowlisted_fields.contains(&field) {
        return Ok("customer_visible");
    }
    Err("ltl_customer_visibility_field_unknown")
}

fn ltl_notification_routing_contract() -> LtlNotificationRoutingContract {
    LtlNotificationRoutingContract {
        routes: &[
            "GET /api/ltl/orders/:order_id/notifications",
            "POST /api/ltl/orders/:order_id/notifications",
            "POST /api/ltl/orders/:order_id/customer-notifications",
            "POST /api/ltl/orders/:order_id/customer-notifications/preview",
        ],
        events: &[
            "pickup_scheduled",
            "missed_pickup",
            "in_transit",
            "delayed",
            "delivered",
            "pod_received",
            "exception",
            "billing_hold",
            "claim",
        ],
        recipients: &[
            "carrier",
            "customer_team",
            "shipper",
            "consignee",
            "dispatcher",
            "billing",
            "documents",
            "manager",
            "support",
        ],
        controls: &[
            "notification_preferences",
            "customer_visibility_rules",
            "quiet_hours",
            "redaction_contract",
            "retry_policy",
        ],
        failure_states: &[
            "suppressed",
            "deferred",
            "retry_required",
            "failed_delivery",
        ],
        redacted_fields: &[
            "internal_notes",
            "margin",
            "cost",
            "provider_payloads",
            "restricted_contacts",
            "audit_internals",
        ],
    }
}

fn ltl_notification_route_decision(
    event: &str,
    preferences_enabled: bool,
    quiet_hours: bool,
    delivery_failed: bool,
) -> Result<&'static str, &'static str> {
    if !ltl_notification_routing_contract()
        .events
        .contains(&event.trim())
    {
        return Err("ltl_notification_event_invalid");
    }
    if !preferences_enabled {
        return Ok("suppressed");
    }
    if quiet_hours {
        return Ok("deferred");
    }
    if delivery_failed {
        return Ok("retry_required");
    }
    Ok("routed")
}

fn ltl_bulk_actions_contract() -> LtlBulkActionsContract {
    LtlBulkActionsContract {
        routes: &[
            "POST /api/ltl/orders/bulk",
            "POST /api/ltl/orders/bulk/export",
            "POST /api/ltl/orders/bulk/print",
            "POST /api/dashboard/actions/create-task",
        ],
        actions: &[
            "assign_owner",
            "request_tracking",
            "update_status",
            "print_labels",
            "print_bol",
            "export",
            "archive",
            "create_task",
            "request_pod",
            "send_notifications",
        ],
        review_states: &[
            "affected",
            "skipped",
            "blocked",
            "stale",
            "restricted",
            "unsafe",
            "permission_denied",
        ],
        requirements: &[
            "bulk_preview",
            "partial_success",
            "idempotency",
            "permissions",
            "exports",
            "audit_logging",
        ],
        stable_errors: &[
            "ltl_bulk_action_invalid",
            "ltl_bulk_order_required",
            "ltl_bulk_permission_denied",
            "ltl_bulk_review_required",
            "ltl_bulk_partial_failure",
        ],
    }
}

fn ltl_bulk_review_decision(
    action: &str,
    has_permission: bool,
    selected_count: usize,
    blocked_or_stale_count: usize,
) -> Result<&'static str, &'static str> {
    if !ltl_bulk_actions_contract().actions.contains(&action.trim()) {
        return Err("ltl_bulk_action_invalid");
    }
    if !has_permission {
        return Err("ltl_bulk_permission_denied");
    }
    if selected_count == 0 {
        return Err("ltl_bulk_order_required");
    }
    if blocked_or_stale_count > 0 {
        return Ok("review_required");
    }
    Ok("ready_to_apply")
}

fn ltl_import_replay_contract() -> LtlImportReplayContract {
    LtlImportReplayContract {
        routes: &[
            "GET /api/ltl/orders/imports",
            "POST /api/ltl/orders/imports",
            "POST /api/ltl/orders/imports/validate",
            "POST /api/ltl/orders/imports/:import_id/review",
            "POST /api/ltl/orders/:order_id/replay-runs",
        ],
        import_sources: &[
            "csv",
            "api",
            "customer_portal",
            "carrier_event",
            "quote_import",
        ],
        replay_targets: &[
            "carrier_event_replay",
            "quote_import",
            "tracking_event_replay",
            "duplicate_event_dedupe",
            "rollback",
        ],
        rejection_states: &[
            "incomplete",
            "unsafe",
            "unsupported",
            "duplicate",
            "cross_company",
        ],
        evidence_fields: &[
            "source_lineage",
            "rollback",
            "tenant_isolation",
            "audit_events",
            "plain_english_errors",
        ],
    }
}

fn ltl_import_replay_decision(
    source: &str,
    cross_company: bool,
    duplicate: bool,
    safe: bool,
) -> Result<&'static str, &'static str> {
    if !ltl_import_replay_contract()
        .import_sources
        .contains(&source.trim())
    {
        return Err("unsupported");
    }
    if cross_company {
        return Err("cross_company");
    }
    if duplicate {
        return Err("duplicate");
    }
    if !safe {
        return Err("unsafe");
    }
    Ok("accepted")
}

fn ltl_route_failure_matrix_contract() -> LtlRouteFailureMatrixContract {
    LtlRouteFailureMatrixContract {
        route_families: &[
            "list",
            "detail",
            "quote",
            "pickup",
            "tracking",
            "documents",
            "billing",
            "claims",
            "exceptions",
            "bulk",
            "notifications",
            "import",
            "replay",
            "export",
            "settings",
        ],
        failure_states: &[
            "empty",
            "loading",
            "degraded",
            "unauthorized",
            "forbidden",
            "validation_failure",
            "conflict",
            "rate_limited",
            "server_failure",
            "unavailable",
            "provider_failure",
            "stale_source",
        ],
        ui_requirements: &[
            "route_level_failure_rendering",
            "retry_behavior",
            "disabled_unsafe_actions",
            "permission_denial",
            "no_blank_screen",
        ],
    }
}

fn ltl_route_failure_recovery_action(state: &str) -> Result<&'static str, &'static str> {
    match state.trim() {
        "empty" | "loading" => Ok("preserve_context"),
        "unauthorized" | "forbidden" => Ok("permission_denial"),
        "validation_failure" | "conflict" => Ok("operator_fix_required"),
        "rate_limited" | "server_failure" | "unavailable" | "provider_failure" | "stale_source"
        | "degraded" => Ok("retry_available"),
        _ => Err("ltl_failure_state_invalid"),
    }
}

fn ltl_visual_contract() -> LtlVisualContract {
    LtlVisualContract {
        surfaces: &[
            "tabs",
            "filter_chips",
            "tables",
            "action_bars",
            "inspector",
            "empty_states",
            "detail_sections",
            "document_panels",
            "exception_panels",
        ],
        states: &[
            "desktop",
            "tablet",
            "keyboard_focus",
            "hover",
            "disabled",
            "loading",
            "selected",
            "error",
            "no_raw_api_text",
        ],
        banned_patterns: &[
            "raw_api_labels",
            "weak_outlines",
            "giant_empty_panels",
            "clipped_columns",
            "overlapping_labels",
            "inconsistent_buttons",
            "html_looking_links",
        ],
    }
}

fn ltl_visual_pattern_allowed(pattern: &str) -> bool {
    !ltl_visual_contract()
        .banned_patterns
        .contains(&pattern.trim())
}

fn ltl_export_controls_contract() -> LtlExportControlsContract {
    LtlExportControlsContract {
        routes: &[
            "GET /api/ltl/orders/export",
            "GET /api/ltl/orders/:order_id/audit/export",
            "POST /api/ltl/orders/bulk/export",
            "GET /api/ltl/orders/:order_id/documents/:document_id/export",
        ],
        formats: &["csv", "excel", "pdf"],
        metadata_fields: &[
            "applied_filters",
            "generated_timestamp",
            "export_actor",
            "company",
            "visible_columns",
            "route_references",
            "audit_references",
        ],
        redacted_fields: &[
            "restricted_rates",
            "margin",
            "contacts",
            "customer_details",
            "provider_payloads",
            "claim_internals",
            "cross_company_records",
        ],
        stable_errors: &[
            "ltl_permission_export_required",
            "ltl_export_format_invalid",
            "ltl_export_redaction_required",
            "ltl_export_audit_failed",
        ],
    }
}

fn ltl_export_decision(
    format: &str,
    has_permission: bool,
    redaction_applied: bool,
) -> Result<&'static str, &'static str> {
    if !has_permission {
        return Err("ltl_permission_export_required");
    }
    if !ltl_export_controls_contract()
        .formats
        .contains(&format.trim())
    {
        return Err("ltl_export_format_invalid");
    }
    if !redaction_applied {
        return Err("ltl_export_redaction_required");
    }
    Ok("export_ready")
}

fn ltl_accessibility_contract() -> LtlAccessibilityContract {
    LtlAccessibilityContract {
        surfaces: &[
            "keyboard_filters",
            "tabs",
            "tables",
            "detail_route",
            "quote_workflow",
            "pickup_workflow",
            "document_generation",
            "claims",
            "modals",
            "exports",
            "action_buttons",
        ],
        checks: &[
            "accessible_names",
            "focus_order",
            "focus_indicators",
            "contrast_compliance",
            "reduced_motion",
            "semantic_table_labels",
            "screen_reader_status",
            "disabled_states",
            "confirmation_dialogs",
        ],
        failure_modes: &[
            "keyboard_trap",
            "missing_label",
            "hidden_focus",
            "low_contrast",
            "inaccessible_action",
        ],
    }
}

fn ltl_accessibility_gate(
    has_label: bool,
    has_focus: bool,
    contrast_passes: bool,
    keyboard_trap: bool,
) -> Result<&'static str, &'static str> {
    if keyboard_trap {
        return Err("keyboard_trap");
    }
    if !has_label {
        return Err("missing_label");
    }
    if !has_focus {
        return Err("hidden_focus");
    }
    if !contrast_passes {
        return Err("low_contrast");
    }
    Ok("accessible")
}

fn ltl_post_deploy_smoke_contract() -> LtlPostDeploySmokeContract {
    LtlPostDeploySmokeContract {
        routes: &[
            "/ltl-orders",
            "/ltl-orders/:order_id",
            "GET /api/ltl/orders",
            "GET /api/ltl/orders/:order_id",
            "POST /api/ltl/orders/:order_id/quotes/request",
            "POST /api/ltl/orders/:order_id/pickup/request",
            "POST /api/ltl/orders/:order_id/tracking-events",
            "POST /api/ltl/orders/:order_id/documents/generate",
            "POST /api/ltl/orders/:order_id/billing-handoff",
            "POST /api/ltl/orders/:order_id/claims",
            "POST /api/ltl/orders/:order_id/exceptions",
            "GET /api/ltl/orders/:order_id/quotes/compare",
            "GET /api/ltl/orders/:order_id/pickup/manifests",
            "GET /api/ltl/orders/export",
            "POST /api/ltl/orders/bulk",
        ],
        workflows: &[
            "loading_ltl_orders",
            "filtering_views",
            "opening_detail",
            "quote_workflow",
            "pickup_workflow",
            "tracking_sync",
            "documents",
            "exports",
            "bulk_actions",
            "degraded_state",
            "no_blank_screen",
        ],
        evidence_fields: &[
            "smoke_evidence",
            "route_coverage",
            "environment",
            "image_tag",
            "tested_user",
            "unresolved_blocker_notes",
        ],
        blocker_states: &[
            "script_failure",
            "missing_evidence",
            "stale_evidence",
            "route_coverage_mismatch",
            "release_blocker",
        ],
    }
}

fn ltl_post_deploy_smoke_decision(
    script_passed: bool,
    evidence_current: bool,
    route_coverage_matches: bool,
    unresolved_blockers: usize,
) -> Result<&'static str, &'static str> {
    if !script_passed {
        return Err("script_failure");
    }
    if !evidence_current {
        return Err("stale_evidence");
    }
    if !route_coverage_matches {
        return Err("route_coverage_mismatch");
    }
    if unresolved_blockers > 0 {
        return Err("release_blocker");
    }
    Ok("smoke_passed")
}

fn clean_optional_str(value: &str) -> Option<&str> {
    let value = value.trim();
    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

fn ltl_rate_quote_audit_trail_contract() -> LtlRateQuoteAuditTrailContract {
    LtlRateQuoteAuditTrailContract {
        routes: &[
            "GET /api/ltl/orders/:order_id/manual-quotes",
            "POST /api/ltl/orders/:order_id/manual-quotes",
            "POST /api/ltl/orders/:order_id/manual-quotes/:manual_quote_id/select",
            "GET /api/ltl/orders/:order_id/quotes/audit",
            "GET /api/ltl/orders/:order_id/audit",
            "GET /api/ltl/orders/:order_id/audit/export",
        ],
        preserved_fields: &[
            "quoted_carrier",
            "rate",
            "service_option",
            "accessorial_set",
            "expiration",
            "selected_reason",
            "rejected_reason",
            "user",
            "timestamp",
            "source_request",
            "audit_immutable",
        ],
        permitted_surfaces: &[
            "order_detail",
            "billing_review",
            "customer_communication",
            "audit_view",
            "export_behavior",
            "permission_redaction",
        ],
        stable_errors: &[
            "ltl_quote_audit_reason_required",
            "ltl_quote_audit_not_permitted",
            "ltl_quote_audit_immutable",
            "ltl_quote_audit_export_redaction_required",
        ],
    }
}

fn ltl_rate_quote_audit_decision(
    action: &str,
    reason: Option<&str>,
    expired: bool,
    has_permission: bool,
    immutable: bool,
) -> Result<&'static str, &'static str> {
    if !has_permission {
        return Ok("permission_redacted");
    }
    if !immutable {
        return Err("ltl_quote_audit_immutable");
    }
    match action.trim() {
        "select" if reason.and_then(clean_optional_str).is_none() => {
            Err("ltl_quote_audit_reason_required")
        }
        "reject" if reason.and_then(clean_optional_str).is_none() => {
            Err("ltl_quote_audit_reason_required")
        }
        "select" => Ok("quote_selection_audited"),
        "reject" => Ok("quote_rejection_audited"),
        "expire" if expired => Ok("quote_expiration_audited"),
        "create" | "export" => Ok("quote_audit_recorded"),
        _ => Err("ltl_quote_audit_action_invalid"),
    }
}

fn ltl_quote_invoice_variance_contract() -> LtlQuoteInvoiceVarianceContract {
    LtlQuoteInvoiceVarianceContract {
        routes: &[
            "GET /api/ltl/orders/:order_id/billing-readiness",
            "POST /api/ltl/orders/:order_id/billing-holds",
            "POST /api/ltl/orders/:order_id/invoice-variance/review",
            "POST /api/ltl/orders/:order_id/customer-approvals",
            "POST /api/ltl/orders/:order_id/manager-reviews",
            "POST /api/ltl/orders/:order_id/claims",
        ],
        tolerance_keys: &[
            "customer_tolerance",
            "carrier_tolerance",
            "service_tolerance",
            "company_tolerance",
        ],
        outcomes: &[
            "approved_adjustment",
            "billing_hold",
            "carrier_dispute",
            "manager_review",
            "customer_approval",
        ],
        redacted_fields: &[
            "restricted_rates",
            "margin",
            "carrier_cost",
            "customer_rules",
            "cross_company_records",
        ],
        stable_errors: &[
            "ltl_variance_not_permitted",
            "ltl_variance_tolerance_invalid",
            "ltl_variance_audit_failed",
            "ltl_variance_redaction_required",
        ],
    }
}

fn ltl_quote_invoice_variance_route(
    quote_amount: f64,
    invoice_amount: f64,
    tolerance_amount: f64,
    customer_approval_required: bool,
    carrier_dispute: bool,
    manager_review_required: bool,
    has_permission: bool,
) -> Result<&'static str, &'static str> {
    if !has_permission {
        return Err("ltl_variance_not_permitted");
    }
    if quote_amount < 0.0 || invoice_amount < 0.0 || tolerance_amount < 0.0 {
        return Err("ltl_variance_tolerance_invalid");
    }
    let variance = (invoice_amount - quote_amount).abs();
    if variance <= tolerance_amount {
        return Ok("approved_adjustment");
    }
    if carrier_dispute {
        return Ok("carrier_dispute");
    }
    if customer_approval_required {
        return Ok("customer_approval");
    }
    if manager_review_required {
        return Ok("manager_review");
    }
    Ok("billing_hold")
}

fn ltl_dimensional_weight_explanation_contract() -> LtlDimensionalWeightExplanationContract {
    LtlDimensionalWeightExplanationContract {
        routes: &[
            "GET /api/ltl/orders/:order_id/dimensional-explanation",
            "GET /api/ltl/orders/:order_id/quotes/compare",
            "GET /api/ltl/orders/:order_id/billing-readiness",
            "POST /api/ltl/orders/:order_id/claims",
            "GET /api/ltl/orders/export",
        ],
        inputs: &[
            "length",
            "width",
            "height",
            "weight",
            "pallet_count",
            "NMFC",
            "customer_rules",
            "carrier_rules",
        ],
        outputs: &[
            "density",
            "dimensional_weight",
            "freight_class",
            "rate_impact",
            "missing_data",
            "redacted_explanation",
            "export_behavior",
        ],
        redacted_fields: &[
            "restricted_pricing_internals",
            "margin",
            "carrier_cost",
            "customer_markup",
        ],
        stable_errors: &[
            "ltl_dimension_data_missing",
            "ltl_dimension_invalid",
            "ltl_dimension_redaction_required",
            "ltl_dimension_export_not_permitted",
        ],
    }
}

fn ltl_dimensional_weight_lbs(
    length_in: f64,
    width_in: f64,
    height_in: f64,
    pallet_count: i32,
    divisor: f64,
) -> Option<f64> {
    if length_in <= 0.0
        || width_in <= 0.0
        || height_in <= 0.0
        || pallet_count <= 0
        || divisor <= 0.0
    {
        return None;
    }
    Some(((length_in * width_in * height_in * f64::from(pallet_count)) / divisor).ceil())
}

fn ltl_dimensional_explanation_decision(
    has_required_data: bool,
    restricted_pricing_visible: bool,
    export_requested: bool,
) -> Result<&'static str, &'static str> {
    if !has_required_data {
        return Err("ltl_dimension_data_missing");
    }
    if restricted_pricing_visible {
        return Err("ltl_dimension_redaction_required");
    }
    if export_requested {
        return Ok("export_behavior");
    }
    Ok("rate_impact")
}

fn ltl_terminal_event_model_contract() -> LtlTerminalEventModelContract {
    LtlTerminalEventModelContract {
        routes: &[
            "GET /api/ltl/orders/:order_id/tracking-events",
            "POST /api/ltl/orders/:order_id/tracking-events",
            "GET /api/ltl/orders/:order_id/terminal-history",
            "POST /api/ltl/orders/:order_id/terminal-history",
            "GET /api/ltl/orders/:order_id/customer-visibility",
        ],
        event_types: &[
            "pickup_terminal",
            "linehaul_terminal",
            "destination_terminal",
            "out_for_delivery",
            "terminal_hold",
            "transfer",
            "delayed_terminal",
            "terminal_exception",
        ],
        linked_surfaces: &[
            "tracking_timeline",
            "ETA",
            "exceptions",
            "customer_visibility",
            "carrier_performance",
        ],
        stable_errors: &[
            "ltl_terminal_event_invalid",
            "ltl_terminal_duplicate_event",
            "ltl_terminal_stale_event",
            "ltl_terminal_audit_failed",
        ],
    }
}

fn ltl_terminal_event_ingestion_decision(
    event_type: &str,
    provider_event_id: Option<&str>,
    seen_provider_event_ids: &[&str],
    stale: bool,
) -> Result<&'static str, &'static str> {
    if !ltl_terminal_event_model_contract()
        .event_types
        .contains(&event_type.trim())
    {
        return Err("ltl_terminal_event_invalid");
    }
    if let Some(provider_event_id) = provider_event_id.and_then(clean_optional_str) {
        if seen_provider_event_ids
            .iter()
            .any(|seen| seen.trim() == provider_event_id)
        {
            return Err("ltl_terminal_duplicate_event");
        }
    }
    if stale {
        return Ok("stale_event_recorded");
    }
    match event_type.trim() {
        "out_for_delivery" | "delayed_terminal" | "terminal_exception" => Ok("eta_updated"),
        _ => Ok("terminal_event_recorded"),
    }
}

fn ltl_appointment_delivery_rules_contract() -> LtlAppointmentDeliveryRulesContract {
    LtlAppointmentDeliveryRulesContract {
        routes: &[
            "GET /api/ltl/orders/:order_id/appointments",
            "POST /api/ltl/orders/:order_id/appointments",
            "PATCH /api/ltl/orders/:order_id/appointments/:appointment_id",
            "POST /api/ltl/orders/:order_id/appointments/:appointment_id/confirm",
            "POST /api/ltl/orders/:order_id/appointments/:appointment_id/cancel",
            "POST /api/ltl/orders/:order_id/customer-notifications/preview",
        ],
        states: &[
            "appointment_required",
            "consignee_scheduling",
            "missed_delivery_appointment",
            "reschedule",
            "appointment_confirmation",
            "appointment_exception",
        ],
        linked_surfaces: &[
            "carrier_selection",
            "tracking_ETA",
            "customer_notifications",
            "exception_workflow",
            "billing_accessorial_eligibility",
        ],
        stable_errors: &[
            "ltl_appointment_required",
            "ltl_appointment_schedule_required",
            "ltl_appointment_missed",
            "ltl_appointment_reschedule_required",
            "ltl_appointment_audit_failed",
        ],
    }
}

fn ltl_delivery_appointment_rule_decision(
    appointment_required: bool,
    scheduled: bool,
    missed: bool,
    rescheduled: bool,
    accessorial_linked: bool,
) -> Result<&'static str, &'static str> {
    if appointment_required && !scheduled {
        return Err("ltl_appointment_schedule_required");
    }
    if missed && !rescheduled {
        return Ok("appointment_exception");
    }
    if missed && rescheduled {
        return Ok("reschedule");
    }
    if scheduled && accessorial_linked {
        return Ok("appointment_confirmation");
    }
    Ok("consignee_scheduling")
}

fn ltl_consignee_contact_governance_contract() -> LtlConsigneeContactGovernanceContract {
    LtlConsigneeContactGovernanceContract {
        routes: &[
            "GET /api/ltl/orders/:order_id/customer-visibility",
            "PATCH /api/ltl/orders/:order_id",
            "POST /api/ltl/orders/:order_id/documents/generate",
            "POST /api/ltl/orders/:order_id/labels",
            "POST /api/ltl/orders/:order_id/customer-notifications/preview",
            "GET /api/ltl/orders/export",
        ],
        actions: &["view", "edit", "mask", "export", "print"],
        surfaces: &[
            "BOLs",
            "labels",
            "pickup_documents",
            "notifications",
            "customer_facing_views",
            "contact_edit_history",
        ],
        redacted_fields: &[
            "private_contact_name",
            "private_phone",
            "private_email",
            "after_hours_contact",
            "restricted_contact_notes",
        ],
        stable_errors: &[
            "ltl_consignee_contact_not_permitted",
            "ltl_consignee_contact_edit_not_permitted",
            "ltl_consignee_contact_redaction_required",
            "ltl_consignee_contact_audit_failed",
        ],
    }
}

fn ltl_consignee_contact_access_decision(
    action: &str,
    has_permission: bool,
    external_surface: bool,
    private_contact: bool,
) -> Result<&'static str, &'static str> {
    if !ltl_consignee_contact_governance_contract()
        .actions
        .contains(&action.trim())
    {
        return Err("ltl_consignee_contact_action_invalid");
    }
    if !has_permission && action.trim() == "edit" {
        return Err("ltl_consignee_contact_edit_not_permitted");
    }
    if !has_permission || (external_surface && private_contact) {
        return Ok("masked");
    }
    Ok("visible")
}

fn ltl_multi_piece_shipment_contract() -> LtlMultiPieceShipmentContract {
    LtlMultiPieceShipmentContract {
        routes: &[
            "GET /api/ltl/orders/:order_id/pieces",
            "POST /api/ltl/orders/:order_id/pieces",
            "PATCH /api/ltl/orders/:order_id/pieces/:piece_id",
            "POST /api/ltl/orders/:order_id/labels",
            "POST /api/ltl/orders/:order_id/tracking-events",
            "POST /api/ltl/orders/:order_id/documents/generate",
        ],
        piece_fields: &[
            "piece_count",
            "dimensions",
            "weight",
            "labels",
            "status",
            "terminal_events",
            "piece_level_POD",
            "audit_events",
        ],
        piece_states: &[
            "created",
            "label_generated",
            "in_transit",
            "partial_delivery",
            "partial_shortage",
            "partial_damage",
            "delivered",
        ],
        stable_errors: &[
            "ltl_piece_count_required",
            "ltl_piece_dimension_required",
            "ltl_piece_permission_denied",
            "ltl_piece_status_invalid",
            "ltl_piece_audit_failed",
        ],
    }
}

fn ltl_multi_piece_status_rollup(piece_states: &[&str]) -> Result<&'static str, &'static str> {
    if piece_states.is_empty() {
        return Err("ltl_piece_count_required");
    }
    let contract = ltl_multi_piece_shipment_contract();
    for state in piece_states {
        if !contract.piece_states.contains(&state.trim()) {
            return Err("ltl_piece_status_invalid");
        }
    }
    if piece_states
        .iter()
        .any(|state| state.trim() == "partial_damage")
    {
        return Ok("partial_damage");
    }
    if piece_states
        .iter()
        .any(|state| state.trim() == "partial_shortage")
    {
        return Ok("partial_shortage");
    }
    let delivered_count = piece_states
        .iter()
        .filter(|state| state.trim() == "delivered")
        .count();
    if delivered_count == piece_states.len() {
        return Ok("delivered");
    }
    if delivered_count > 0 {
        return Ok("partial_delivery");
    }
    Ok("in_transit")
}

fn ltl_reweigh_reclass_dispute_packet_contract() -> LtlReweighReclassDisputePacketContract {
    LtlReweighReclassDisputePacketContract {
        routes: &[
            "POST /api/ltl/orders/:order_id/reweigh-reclass/packets",
            "GET /api/ltl/orders/:order_id/reweigh-reclass/packets/:packet_id/export",
            "POST /api/ltl/orders/:order_id/documents/generate",
            "GET /api/ltl/orders/:order_id/billing-readiness",
            "POST /api/ltl/orders/:order_id/claims",
        ],
        required_evidence: &[
            "original_class",
            "revised_class",
            "original_weight",
            "revised_weight",
            "dimensions",
            "density",
            "photos",
            "carrier_notice",
            "operator_notes",
            "audit_references",
        ],
        linked_workflows: &[
            "billing_hold",
            "customer_approval",
            "carrier_dispute",
            "claim_workflow",
            "documents",
        ],
        redacted_fields: &[
            "restricted_rates",
            "margin",
            "private_notes",
            "provider_payloads",
            "cross_company_records",
        ],
        stable_errors: &[
            "ltl_dispute_packet_evidence_required",
            "ltl_dispute_packet_not_permitted",
            "ltl_dispute_packet_redaction_required",
            "ltl_dispute_packet_audit_failed",
        ],
    }
}

fn ltl_reweigh_reclass_packet_decision(
    supplied_evidence: &[&str],
    has_permission: bool,
    redaction_applied: bool,
) -> Result<&'static str, &'static str> {
    if !has_permission {
        return Err("ltl_dispute_packet_not_permitted");
    }
    if !redaction_applied {
        return Err("ltl_dispute_packet_redaction_required");
    }
    for required in ltl_reweigh_reclass_dispute_packet_contract().required_evidence {
        if !supplied_evidence
            .iter()
            .any(|evidence| evidence.trim() == *required)
        {
            return Err("ltl_dispute_packet_evidence_required");
        }
    }
    Ok("dispute_packet_ready")
}

fn ltl_pickup_confirmation_idempotency_contract() -> LtlPickupConfirmationIdempotencyContract {
    LtlPickupConfirmationIdempotencyContract {
        routes: &[
            "POST /api/ltl/orders/:order_id/pickup/confirm",
            "POST /api/ltl/orders/:order_id/replay-runs",
            "POST /api/ltl/orders/imports",
            "POST /api/ltl/orders/:order_id/tracking-events",
            "POST /api/ltl/orders/:order_id/notifications",
        ],
        duplicate_sources: &[
            "carrier_event_replay",
            "provider_retry",
            "csv_import",
            "api_import",
            "browser_retry",
            "manual_double_submit",
        ],
        suppressed_outputs: &[
            "tracking_events",
            "notifications",
            "tasks",
            "audit_outcomes",
        ],
        evidence_fields: &[
            "duplicate_evidence",
            "idempotency_key",
            "provider_event_id",
            "source",
            "stale_pickup",
            "audit_evidence",
        ],
        stable_errors: &[
            "ltl_pickup_confirmation_duplicate",
            "ltl_pickup_confirmation_idempotency_required",
            "ltl_pickup_confirmation_stale",
            "ltl_pickup_confirmation_audit_failed",
        ],
    }
}

fn ltl_pickup_confirmation_idempotency_decision(
    source: &str,
    idempotency_key: Option<&str>,
    provider_event_id: Option<&str>,
    seen_idempotency_keys: &[&str],
    seen_provider_event_ids: &[&str],
    stale_pickup: bool,
) -> Result<&'static str, &'static str> {
    let contract = ltl_pickup_confirmation_idempotency_contract();
    if !contract.duplicate_sources.contains(&source.trim()) {
        return Err("ltl_pickup_confirmation_source_invalid");
    }
    let Some(idempotency_key) = idempotency_key.and_then(clean_optional_str) else {
        return Err("ltl_pickup_confirmation_idempotency_required");
    };
    if seen_idempotency_keys
        .iter()
        .any(|seen| seen.trim() == idempotency_key)
    {
        return Err("ltl_pickup_confirmation_duplicate");
    }
    if let Some(provider_event_id) = provider_event_id.and_then(clean_optional_str) {
        if seen_provider_event_ids
            .iter()
            .any(|seen| seen.trim() == provider_event_id)
        {
            return Err("ltl_pickup_confirmation_duplicate");
        }
    }
    if stale_pickup {
        return Err("ltl_pickup_confirmation_stale");
    }
    Ok("pickup_confirmation_recorded")
}

fn ltl_data_quality_dashboard_contract() -> LtlDataQualityDashboardContract {
    LtlDataQualityDashboardContract {
        routes: &[
            "GET /api/ltl/orders/data-quality",
            "POST /api/ltl/orders/data-quality/bulk-review",
            "POST /api/ltl/orders/:order_id/data-quality/remediate",
            "GET /api/ltl/orders/:order_id/tracking-events",
            "GET /api/ltl/orders/:order_id/billing-readiness",
        ],
        issues: &[
            "missing_pro",
            "missing_bol",
            "impossible_weight_class",
            "missing_consignee",
            "missing_carrier",
            "stale_terminal_event",
            "missing_pod",
            "quote_invoice_variance",
            "duplicate_reference",
            "orphaned_tracking_event",
        ],
        remediation_actions: &[
            "request_pro",
            "request_bol",
            "review_weight_class",
            "update_consignee",
            "assign_carrier",
            "refresh_terminal_event",
            "request_pod",
            "review_invoice_variance",
            "merge_duplicate_reference",
            "link_tracking_event",
            "bulk_review",
        ],
        controls: &[
            "safe_remediation_actions",
            "false_positive_suppression",
            "permissions",
            "tenant_isolation",
            "audit_events",
        ],
        stable_errors: &[
            "ltl_data_quality_issue_invalid",
            "ltl_data_quality_remediation_not_permitted",
            "ltl_data_quality_cross_company_forbidden",
            "ltl_data_quality_audit_failed",
        ],
    }
}

fn ltl_data_quality_dashboard_decision(
    issue: &str,
    false_positive: bool,
    has_permission: bool,
    company_scoped: bool,
    audit_ready: bool,
) -> Result<&'static str, &'static str> {
    if !ltl_data_quality_dashboard_contract()
        .issues
        .contains(&issue.trim())
    {
        return Err("ltl_data_quality_issue_invalid");
    }
    if !company_scoped {
        return Err("ltl_data_quality_cross_company_forbidden");
    }
    if false_positive {
        return Ok("false_positive_suppressed");
    }
    if !has_permission {
        return Err("ltl_data_quality_remediation_not_permitted");
    }
    if !audit_ready {
        return Err("ltl_data_quality_audit_failed");
    }
    Ok("safe_remediation_ready")
}

fn ltl_customer_tariff_profile_rules_contract() -> LtlCustomerTariffProfileRulesContract {
    LtlCustomerTariffProfileRulesContract {
        routes: &[
            "GET /api/ltl/orders/:order_id/customer-tariff-profile",
            "PUT /api/ltl/orders/:order_id/customer-tariff-profile",
            "GET /api/ltl/orders/:order_id/quotes/compare",
            "POST /api/ltl/orders/:order_id/carrier-selection",
            "GET /api/ltl/orders/:order_id/billing-readiness",
            "GET /api/ltl/orders/export",
            "GET /api/ltl/orders/:order_id/customer-visibility",
        ],
        rule_fields: &[
            "allowed_carriers",
            "excluded_carriers",
            "accessorial_rules",
            "markup",
            "minimum_charge",
            "service_exclusions",
            "quote_tolerance",
            "document_requirements",
            "billing_rules",
        ],
        enforcement_surfaces: &[
            "quote",
            "order_create",
            "carrier_selection",
            "documents",
            "billing_readiness",
            "exports",
            "customer_visible_responses",
        ],
        stable_errors: &[
            "ltl_tariff_profile_not_permitted",
            "ltl_tariff_profile_carrier_blocked",
            "ltl_tariff_profile_service_excluded",
            "ltl_tariff_profile_missing",
            "ltl_tariff_profile_audit_failed",
        ],
    }
}

fn ltl_tariff_profile_match_decision(
    has_customer_profile: bool,
    has_fallback_rules: bool,
) -> Result<&'static str, &'static str> {
    if has_customer_profile {
        Ok("profile_matched")
    } else if has_fallback_rules {
        Ok("fallback_rules_applied")
    } else {
        Err("ltl_tariff_profile_missing")
    }
}

fn ltl_tariff_profile_charge_amount(
    base_rate: f64,
    markup_percent: f64,
    minimum_charge: f64,
) -> Result<f64, &'static str> {
    if base_rate < 0.0 || markup_percent < 0.0 || minimum_charge < 0.0 {
        return Err("ltl_tariff_profile_rate_invalid");
    }
    let marked_up = base_rate * (1.0 + (markup_percent / 100.0));
    let charge = marked_up.max(minimum_charge);
    Ok((charge * 100.0).round() / 100.0)
}

fn ltl_tariff_profile_enforcement_decision(
    carrier: &str,
    allowed_carriers: &[&str],
    excluded_carriers: &[&str],
    service_excluded: bool,
    has_permission: bool,
) -> Result<&'static str, &'static str> {
    if !has_permission {
        return Err("ltl_tariff_profile_not_permitted");
    }
    let carrier = carrier.trim();
    if excluded_carriers
        .iter()
        .any(|excluded| excluded.trim() == carrier)
        || (!allowed_carriers.is_empty()
            && !allowed_carriers
                .iter()
                .any(|allowed| allowed.trim() == carrier))
    {
        return Err("ltl_tariff_profile_carrier_blocked");
    }
    if service_excluded {
        return Err("ltl_tariff_profile_service_excluded");
    }
    Ok("profile_rules_enforced")
}

fn ltl_closeout_checklist_contract() -> LtlCloseoutChecklistContract {
    LtlCloseoutChecklistContract {
        routes: &[
            "GET /api/ltl/orders/:order_id/closeout-checklist",
            "POST /api/ltl/orders/:order_id/closeout",
            "POST /api/ltl/orders/:order_id/closeout/manager-override",
            "GET /api/ltl/orders/:order_id/billing-readiness",
            "GET /api/ltl/orders/:order_id/audit",
        ],
        required_evidence: &[
            "delivered_status",
            "pod_received",
            "claim_cleared_or_approved",
            "accessorials_resolved",
            "invoice_variance_cleared",
            "documents_complete",
            "tracking_closed",
            "audit_complete",
        ],
        blocker_states: &[
            "missing_pod_blocker",
            "open_claim_blocker",
            "invoice_variance_blocker",
            "documents_incomplete_blocker",
            "tracking_open_blocker",
            "audit_incomplete_blocker",
        ],
        override_fields: &[
            "manager_override",
            "override_reason",
            "override_evidence",
            "override_permission",
            "override_audit_history",
        ],
        stable_errors: &[
            "ltl_closeout_not_ready",
            "ltl_closeout_override_reason_required",
            "ltl_closeout_override_not_permitted",
            "ltl_closeout_audit_failed",
        ],
    }
}

fn ltl_closeout_checklist_decision(
    evidence_complete: bool,
    missing_pod: bool,
    open_claim: bool,
    invoice_variance_open: bool,
    manager_override: bool,
    override_reason: Option<&str>,
    override_permission: bool,
) -> Result<&'static str, &'static str> {
    if evidence_complete && !missing_pod && !open_claim && !invoice_variance_open {
        return Ok("closeout_ready");
    }
    if manager_override {
        if !override_permission {
            return Err("ltl_closeout_override_not_permitted");
        }
        if override_reason.and_then(clean_optional_str).is_none() {
            return Err("ltl_closeout_override_reason_required");
        }
        return Ok("manager_override_ready");
    }
    if missing_pod {
        return Ok("missing_pod_blocker");
    }
    if open_claim {
        return Ok("open_claim_blocker");
    }
    if invoice_variance_open {
        return Ok("invoice_variance_blocker");
    }
    Err("ltl_closeout_not_ready")
}

fn ltl_final_production_acceptance_gate_contract() -> LtlFinalProductionAcceptanceGateContract {
    LtlFinalProductionAcceptanceGateContract {
        routes: &[
            "GET /api/ltl/orders/production-acceptance",
            "POST /api/ltl/orders/production-acceptance/signoff",
            "GET /api/ltl/orders/data-quality",
            "GET /api/ltl/orders/export",
            "GET /api/ltl/orders/:order_id/documents",
            "GET /api/ltl/orders/:order_id/billing-readiness",
            "GET /api/ltl/orders/:order_id/tracking-events",
            "GET /api/ltl/orders/:order_id/claims",
        ],
        required_evidence: &[
            "route_documentation",
            "permission_tests",
            "smoke_coverage",
            "export_verification",
            "document_generation",
            "billing_readiness",
            "tracking_sync",
            "claims",
            "visual_checks",
            "accessibility",
            "synthetic_data_absent",
            "no_raw_api_labels",
            "rollback",
            "owner_approval",
        ],
        blocker_states: &[
            "missing_evidence",
            "stale_evidence",
            "route_mismatch",
            "release_blocker",
            "owner_approval_missing",
        ],
        report_fields: &[
            "gate_status",
            "missing_items",
            "stale_items",
            "route_mismatches",
            "release_blocker_reporting",
        ],
        stable_errors: &[
            "ltl_acceptance_evidence_missing",
            "ltl_acceptance_evidence_stale",
            "ltl_acceptance_route_docs_missing",
            "ltl_acceptance_release_blocker",
            "ltl_acceptance_owner_approval_missing",
        ],
    }
}

fn ltl_final_production_acceptance_gate_decision(
    evidence_complete: bool,
    evidence_current: bool,
    route_docs_complete: bool,
    release_blockers: usize,
    owner_approved: bool,
) -> Result<&'static str, &'static str> {
    if !route_docs_complete {
        return Err("ltl_acceptance_route_docs_missing");
    }
    if !evidence_complete {
        return Err("ltl_acceptance_evidence_missing");
    }
    if !evidence_current {
        return Err("ltl_acceptance_evidence_stale");
    }
    if release_blockers > 0 {
        return Err("ltl_acceptance_release_blocker");
    }
    if !owner_approved {
        return Err("ltl_acceptance_owner_approval_missing");
    }
    Ok("acceptance_gate_passed")
}

fn ltl_require_csrf(headers: &HeaderMap) -> Result<(), Response> {
    headers
        .get(LTL_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| *value == LTL_CSRF_TOKEN)
        .map(|_| ())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "ltl_csrf_required"))
}

fn ltl_idempotency_key(headers: &HeaderMap) -> Result<String, Response> {
    let key = headers
        .get(LTL_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ltl_idempotency_required"))?;

    let valid = (8..=128).contains(&key.len())
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'));
    if !valid {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ltl_idempotency_required",
        ));
    }

    Ok(key.to_string())
}

fn ltl_request_hash<T: Serialize>(route: &str, payload: &T) -> String {
    let mut hasher = Sha256::new();
    hasher.update(route.as_bytes());
    hasher.update(b"\n");
    let payload = serde_json::to_vec(payload).unwrap_or_default();
    hasher.update(payload);
    hex::encode(hasher.finalize())
}

async fn ltl_idempotency_claim<T: Serialize>(
    db: &sqlx::PgPool,
    user: &AuthUser,
    headers: &HeaderMap,
    route: &'static str,
    payload: &T,
) -> Result<LtlIdempotencyClaim, Response> {
    let key = ltl_idempotency_key(headers)?;
    let request_hash = ltl_request_hash(route, payload);

    if let Some(existing) = sqlx::query_as::<_, LtlIdempotencyStoredResponse>(
        r#"
        select request_hash, response_body, http_status
        from dashboard_idempotency_keys
        where user_id = $1
          and route = $2
          and idempotency_key = $3
          and expires_at > now()
        "#,
    )
    .bind(user.id)
    .bind(route)
    .bind(&key)
    .fetch_optional(db)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_idempotency_failed"))?
    {
        if existing.request_hash != request_hash {
            return Err(api_error(StatusCode::CONFLICT, "ltl_idempotency_conflict"));
        }
        if let Some(response) = ltl_idempotency_replay_response(existing) {
            return Ok(LtlIdempotencyClaim::Replay(response));
        }
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_idempotency_in_progress",
        ));
    }

    let Some(company_name) = normalized_company_name(user) else {
        return Err(api_error(StatusCode::FORBIDDEN, "missing_company_scope"));
    };
    let id = Uuid::new_v4();
    let inserted = sqlx::query(
        r#"
        insert into dashboard_idempotency_keys (
            id, user_id, company_name, route, idempotency_key, request_hash, expires_at
        )
        values ($1, $2, $3, $4, $5, $6, now() + ($7::int * interval '1 hour'))
        on conflict (user_id, route, idempotency_key) do update
        set id = excluded.id,
            company_name = excluded.company_name,
            request_hash = excluded.request_hash,
            response_body = null,
            response_text = null,
            response_filename = null,
            response_content_type = null,
            http_status = null,
            completed_at = null,
            expires_at = excluded.expires_at,
            created_at = now()
        where dashboard_idempotency_keys.expires_at <= now()
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(company_name)
    .bind(route)
    .bind(&key)
    .bind(request_hash)
    .bind(LTL_IDEMPOTENCY_TTL_HOURS)
    .execute(db)
    .await
    .map_err(|_| api_error(StatusCode::INTERNAL_SERVER_ERROR, "ltl_idempotency_failed"))?;

    if inserted.rows_affected() == 0 {
        return Err(api_error(
            StatusCode::CONFLICT,
            "ltl_idempotency_in_progress",
        ));
    }

    Ok(LtlIdempotencyClaim::Reserved(LtlIdempotencyReservation {
        id,
    }))
}

fn ltl_idempotency_replay_response(existing: LtlIdempotencyStoredResponse) -> Option<Response> {
    let status = existing
        .http_status
        .and_then(|status| u16::try_from(status).ok())
        .and_then(|status| StatusCode::from_u16(status).ok())
        .unwrap_or(StatusCode::OK);
    let body = existing.response_body?;
    let mut response = (status, Json(body)).into_response();
    response.headers_mut().insert(
        LTL_IDEMPOTENCY_REPLAY_HEADER,
        HeaderValue::from_static("true"),
    );
    Some(response)
}

async fn ltl_store_idempotency_json<T: Serialize>(
    db: &sqlx::PgPool,
    reservation: &LtlIdempotencyReservation,
    status: StatusCode,
    body: &T,
) -> Result<(), sqlx::Error> {
    let body = serde_json::to_value(body).unwrap_or(Value::Null);
    sqlx::query(
        r#"
        update dashboard_idempotency_keys
        set response_body = $2,
            response_text = null,
            response_filename = null,
            response_content_type = 'application/json',
            http_status = $3,
            completed_at = now()
        where dashboard_idempotency_keys.id = $1
        "#,
    )
    .bind(reservation.id)
    .bind(body)
    .bind(i32::from(status.as_u16()))
    .execute(db)
    .await?;
    Ok(())
}

impl NormalizedLtlOrderListQuery {
    fn applied_filters(&self) -> LtlOrderListAppliedFilters {
        LtlOrderListAppliedFilters {
            q: self.q.clone(),
            order: self.order.clone(),
            load: self.load.clone(),
            customer: self.customer.clone(),
            shipper: self.shipper.clone(),
            consignee: self.consignee.clone(),
            carrier: self.carrier.clone(),
            pro: self.pro.clone(),
            bol: self.bol.clone(),
            po: self.po.clone(),
            date: self.date,
            status: self.status.clone(),
            exception: self.exception.clone(),
            billing_state: self.billing_state.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(permissions: &[&str]) -> AuthUser {
        AuthUser {
            id: Uuid::nil(),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: permissions.iter().map(|value| value.to_string()).collect(),
        }
    }

    #[test]
    fn ltl_order_list_normalizes_filters_sort_and_pagination() {
        let normalized = normalize_ltl_order_list_query(LtlOrderListQuery {
            q: Some("  pro-123  ".to_string()),
            order: Some("LTL-1".to_string()),
            load: Some("LD-1".to_string()),
            customer: Some("Customer".to_string()),
            shipper: Some("Shipper".to_string()),
            consignee: Some("Consignee".to_string()),
            carrier: Some("Carrier".to_string()),
            pro: Some("PRO".to_string()),
            bol: Some("BOL".to_string()),
            po: Some("PO".to_string()),
            date: NaiveDate::from_ymd_opt(2026, 6, 7),
            status: Some(" IN_TRANSIT ".to_string()),
            exception: Some(" BLOCKED ".to_string()),
            billing_state: Some(" READY ".to_string()),
            sort: Some("delivery_eta_asc".to_string()),
            limit: Some(500),
            cursor: Some(-25),
        });

        assert_eq!(normalized.q.as_deref(), Some("pro-123"));
        assert_eq!(normalized.status.as_deref(), Some("in_transit"));
        assert_eq!(normalized.exception.as_deref(), Some("blocked"));
        assert_eq!(normalized.billing_state.as_deref(), Some("ready"));
        assert_eq!(normalized.sort, "delivery_eta_asc");
        assert_eq!(normalized.order_by, "delivery_eta_at asc nulls last");
        assert_eq!(normalized.limit, 100);
        assert_eq!(normalized.fetch_limit, 101);
        assert_eq!(normalized.cursor, 0);
    }

    #[test]
    fn ltl_order_list_sort_tokens_are_whitelisted_and_stable() {
        assert_eq!(
            ltl_order_sort_sql(Some("bad desc; drop table ltl_orders")),
            ("updated_desc", "updated_at desc")
        );
        assert_eq!(
            ltl_order_sort_sql(Some("status_desc")),
            ("status_desc", "status desc, pickup_at desc nulls last")
        );
        assert_eq!(
            ltl_order_sort_sql(Some("billing_asc")),
            ("billing_asc", "billing_state asc, updated_at desc")
        );
    }

    #[test]
    fn ltl_order_list_permission_requires_view_or_admin_and_company_scope() {
        assert!(can_view_ltl_orders(&user(&["ltl.orders.view"])));
        assert!(can_view_ltl_orders(&user(&["ltl.orders.admin"])));
        assert!(can_view_ltl_orders(&user(&["search.admin"])));
        assert!(!can_view_ltl_orders(&user(&["search.read"])));

        let mut scoped = user(&["ltl.orders.view"]);
        scoped.company_name = Some(" Saber ".to_string());
        assert_eq!(normalized_company_name(&scoped).as_deref(), Some("Saber"));
        scoped.company_name = Some(" ".to_string());
        assert_eq!(normalized_company_name(&scoped), None);
    }

    #[test]
    fn ltl_orders_v1_production_surface_views_filters_empty_permissions_and_docs_are_backed() {
        let source = include_str!("ltl_orders.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            ".route(\"/orders\", get(list_ltl_orders).post(create_ltl_order))",
            "where company_name = $1",
            "can_view_ltl_orders(&user)",
            "missing_company_scope",
            "rows: Vec<LtlOrderListRow>",
            "next_cursor",
            "normalize_ltl_order_list_query",
            "q: clean_ltl_filter(query.q)",
            "status: clean_ltl_filter(query.status)",
            "billing_state: clean_ltl_filter(query.billing_state)",
        ] {
            assert!(
                source.contains(required),
                "missing LTL list production source {required}"
            );
        }

        for view in [
            "Orders",
            "Quotes",
            "Pickup",
            "In Transit",
            "Exceptions",
            "Missing POD",
            "Billing Hold",
            "Claims",
            "Completed",
        ] {
            assert!(
                route_docs.contains(view),
                "missing LTL production view doc {view}"
            );
        }

        for required in [
            "LTL Orders v1 production surface",
            "GET /api/ltl/orders",
            "company-scoped",
            "permission-aware",
            "empty-state safe",
            "no demo rows",
            "tenant isolation",
        ] {
            assert!(
                route_docs.contains(required),
                "missing LTL v1 production route doc {required}"
            );
        }
    }

    #[test]
    fn ltl_order_detail_route_direct_reload_sections_states_and_docs_are_backed() {
        let source = include_str!("ltl_orders.rs");
        let frontend_app = include_str!("../../../frontend/src/app.rs");
        let frontend = include_str!("../../../frontend/src/pages/ltl_orders.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "\"/orders/:order_id\"",
            "get(get_ltl_order_detail).patch(update_ltl_order)",
            "struct LtlOrderDetailResponse",
            "struct LtlOrderDetailSections",
            "ltl_order_detail_sections",
            "ltl_order_detail_states",
            "ltl_order_detail_not_permitted",
            "ltl_order_detail_not_found",
            "provider_gaps",
            "archived",
            "deleted_source_record",
            "GET /api/ltl/orders/:order_id",
            "tracking-events",
            "documents",
            "billing-readiness",
            "claims",
            "exceptions",
            "audit",
        ] {
            assert!(
                source.contains(required),
                "missing LTL detail backend source {required}"
            );
        }

        assert!(frontend_app.contains(
            "<Route path=\"/ltl-orders/:order_id\" view=ltl_orders::LtlOrderDetailPage/>"
        ));
        for required in [
            "pub fn LtlOrderDetailPage",
            "use_params_map",
            "fetch_ltl_order_detail",
            "ltl_order_detail_api_route",
            "ltl_order_detail_browser_route",
            "This LTL order was not found or may have been removed.",
            "You do not have permission to view this LTL order.",
            "LTL order details are temporarily unavailable.",
        ] {
            assert!(
                frontend.contains(required),
                "missing LTL detail frontend source {required}"
            );
        }

        for required in [
            "LTL Orders detail route",
            "GET /api/ltl/orders/:order_id",
            "/ltl-orders/:order_id",
            "reload-safe",
            "shipper",
            "consignee",
            "carrier",
            "PRO",
            "BOL",
            "references",
            "pallets",
            "freight class",
            "tracking",
            "documents",
            "billing",
            "claims",
            "exceptions",
            "audit",
            "missing orders",
            "restricted orders",
            "archived orders",
            "deleted source records",
            "provider gaps",
            "permission denial",
        ] {
            assert!(
                route_docs.contains(required),
                "missing LTL detail route doc {required}"
            );
        }
    }

    #[test]
    fn ltl_quote_workflow_contract_covers_lifecycle_rules_permissions_and_audit() {
        let workflow = ltl_quote_workflow_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        assert_eq!(workflow.route_scope, "ltl_quote_workflow");
        for route in [
            "POST /api/ltl/orders/:order_id/quotes/request",
            "GET /api/ltl/orders/:order_id/quotes/compare",
            "POST /api/ltl/orders/:order_id/quotes/:quote_id/select",
            "POST /api/ltl/orders/:order_id/quotes/:quote_id/expire",
            "POST /api/ltl/orders/:order_id/quotes/:quote_id/reject",
            "POST /api/ltl/orders/:order_id/quotes/:quote_id/requote",
            "GET /api/ltl/orders/:order_id/quotes/audit",
            "POST /api/ltl/orders/quotes/:quote_id/convert",
        ] {
            assert!(workflow.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing quote route doc {route}"
            );
        }
        for state in [
            "requested",
            "compared",
            "selected",
            "expired",
            "rejected",
            "requote",
            "converted",
        ] {
            assert!(workflow.states.contains(&state));
        }
        for evidence in [
            "carrier",
            "service_level",
            "transit_estimate",
            "accessorials",
            "quote_expiration",
            "customer_rules",
            "rate_visibility",
            "audit_evidence",
        ] {
            assert!(workflow.evidence_fields.contains(&evidence));
            assert!(
                route_docs.contains(evidence),
                "missing quote evidence doc {evidence}"
            );
        }
        assert_eq!(ltl_quote_workflow_permission("select"), "ltl.orders.rate");
        assert_eq!(
            ltl_quote_workflow_audit_event("convert"),
            "ltl_quote_converted_to_order"
        );
    }

    #[test]
    fn ltl_pickup_workflow_contract_covers_lifecycle_links_permissions_and_audit() {
        let workflow = ltl_pickup_workflow_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        assert_eq!(workflow.route_scope, "ltl_pickup_workflow");
        for route in [
            "POST /api/ltl/orders/:order_id/pickup/request",
            "POST /api/ltl/orders/:order_id/pickup/confirm",
            "POST /api/ltl/orders/:order_id/pickup/dock-ready",
            "POST /api/ltl/orders/:order_id/pickup/missed",
            "POST /api/ltl/orders/:order_id/pickup/reschedule",
            "GET /api/ltl/orders/:order_id/pickup/documents",
            "POST /api/ltl/orders/:order_id/pickup/documents",
            "POST /api/ltl/orders/:order_id/pickup/exceptions",
            "GET /api/ltl/orders/:order_id/pickup/manifests",
            "POST /api/ltl/orders/:order_id/pickup/manifests",
            "GET /api/ltl/orders/:order_id/pickup/signoffs",
            "POST /api/ltl/orders/:order_id/pickup/signoffs",
            "GET /api/ltl/orders/:order_id/pickup/dock-events",
            "POST /api/ltl/orders/:order_id/pickup/dock-events",
            "POST /api/ltl/orders/:order_id/pickup/appointments/:appointment_id/link",
        ] {
            assert!(workflow.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing pickup route doc {route}"
            );
        }
        for link in [
            "shipper",
            "facility_rules",
            "carrier",
            "documents",
            "tracking",
            "notifications",
            "audit_history",
        ] {
            assert!(workflow.linked_context.contains(&link));
            assert!(route_docs.contains(link), "missing pickup link doc {link}");
        }
        assert_eq!(
            ltl_pickup_workflow_permission("reschedule"),
            "ltl.orders.appointments"
        );
        assert_eq!(
            ltl_pickup_workflow_audit_event("missed"),
            "ltl_pickup_missed_recorded"
        );
    }

    #[test]
    fn ltl_carrier_service_selection_contract_blocks_ineligible_choices() {
        let policy = ltl_carrier_service_selection_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for accessorial in [
            "guaranteed_service",
            "liftgate",
            "inside_delivery",
            "residential",
            "limited_access",
            "appointment",
        ] {
            assert!(policy.service_options.contains(&accessorial));
        }
        for blocker in [
            "customer",
            "commodity",
            "lane",
            "equipment",
            "compliance",
            "facility",
        ] {
            assert!(policy.eligibility_blockers.contains(&blocker));
            assert!(
                route_docs.contains(blocker),
                "missing carrier blocker doc {blocker}"
            );
        }
        assert_eq!(
            ltl_carrier_service_selection_decision(false, "lane"),
            Err("ltl_carrier_service_selection_denied")
        );
        assert_eq!(
            ltl_carrier_service_selection_decision(true, "clear"),
            Ok("ltl_carrier_service_selected")
        );
    }

    #[test]
    fn ltl_freight_classification_contract_validates_density_nmfc_and_risk() {
        let policy = ltl_freight_classification_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for field in [
            "NMFC",
            "freight_class",
            "density",
            "dimensions",
            "weight",
            "pallet_count",
            "stackable_state",
            "hazmat",
            "temperature",
            "fragile",
            "high_value",
            "special_handling",
        ] {
            assert!(policy.fields.contains(&field));
            assert!(
                route_docs.contains(field),
                "missing freight field doc {field}"
            );
        }
        assert_eq!(
            ltl_density_lbs_per_cubic_foot(1200.0, 48.0, 40.0, 60.0),
            Some(18.0)
        );
        assert_eq!(
            ltl_freight_classification_validate("", 70.0),
            Err("ltl_freight_nmfc_required")
        );
        assert_eq!(
            ltl_freight_classification_validate("123456", 70.0),
            Ok("ltl_freight_classification_valid")
        );
    }

    #[test]
    fn ltl_accessorial_workflow_contract_covers_lifecycle_customer_visibility_and_billing() {
        let workflow = ltl_accessorial_workflow_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for code in [
            "liftgate",
            "residential",
            "inside_pickup",
            "inside_delivery",
            "limited_access",
            "appointment",
            "sort_seg",
            "detention",
            "reweigh",
            "reclass",
            "redelivery",
            "storage",
            "notification",
        ] {
            assert!(workflow.codes.contains(&code));
        }
        for state in [
            "requested",
            "approved",
            "rejected",
            "disputed",
            "billed",
            "customer_visible",
        ] {
            assert!(workflow.states.contains(&state));
            assert!(
                route_docs.contains(state),
                "missing accessorial state doc {state}"
            );
        }
        assert_eq!(
            ltl_accessorial_transition("requested", "approved"),
            Ok("approved")
        );
        assert_eq!(
            ltl_accessorial_transition("billed", "rejected"),
            Err("ltl_accessorial_terminal_state")
        );
    }

    #[test]
    fn ltl_reference_governance_contract_enforces_required_and_duplicate_rules() {
        let policy = ltl_reference_governance_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for reference in [
            "PRO", "BOL", "PO", "pickup", "delivery", "quote", "invoice", "customer", "carrier",
            "external",
        ] {
            assert!(policy.required_reference_types.contains(&reference));
            assert!(
                route_docs.contains(reference),
                "missing reference doc {reference}"
            );
        }
        assert_eq!(
            ltl_reference_governance_validate(&["PRO:123", "BOL:444"], &["PRO", "BOL"]),
            Ok("ltl_reference_governance_valid")
        );
        assert_eq!(
            ltl_reference_governance_validate(&["PRO:123", "PRO:123"], &["PRO"]),
            Err("ltl_reference_duplicate")
        );
        assert_eq!(
            ltl_reference_governance_validate(&["PRO:123"], &["PRO", "BOL"]),
            Err("ltl_reference_required")
        );
    }

    #[test]
    fn ltl_tracking_sync_contract_preserves_provider_manual_evidence_and_blocks_bad_states() {
        let contract = ltl_tracking_sync_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/:order_id/tracking-events",
            "POST /api/ltl/orders/:order_id/tracking-events",
            "POST /api/ltl/orders/:order_id/tracking-sync",
            "GET /api/ltl/orders/:order_id/terminal-history",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing tracking sync route doc {route}"
            );
        }
        for field in [
            "carrier_tracking",
            "pro_events",
            "pickup_eta",
            "delivery_eta",
            "terminal_events",
            "stale_events",
            "delivered_unverified",
            "exceptions",
        ] {
            assert!(contract.synced_fields.contains(&field));
            assert!(
                route_docs.contains(field),
                "missing tracking sync field doc {field}"
            );
        }
        for source in ["provider", "manual", "terminal", "audit"] {
            assert!(contract.evidence_sources.contains(&source));
        }
        assert_eq!(
            ltl_tracking_sync_decision("delivered", Some("carrier-1"), &[], false, false, false),
            Ok("delivered_unverified")
        );
        assert_eq!(
            ltl_tracking_sync_decision(
                "in_transit",
                Some("carrier-1"),
                &["carrier-1"],
                true,
                false,
                false
            ),
            Err("ltl_tracking_sync_duplicate")
        );
        assert_eq!(
            ltl_tracking_sync_decision("terminal_arrival", None, &[], true, true, false),
            Ok("stale_event")
        );
        assert_eq!(
            ltl_tracking_sync_decision("pickup_eta", None, &[], true, false, true),
            Err("ltl_tracking_provider_gap")
        );
        assert_eq!(LTL_ORDERS_TRACKING, "ltl.orders.tracking");
    }

    #[test]
    fn ltl_pod_and_document_generation_contract_covers_all_required_documents() {
        let contract = ltl_document_generation_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/:order_id/documents",
            "POST /api/ltl/orders/:order_id/documents",
            "POST /api/ltl/orders/:order_id/documents/generate",
            "GET /api/ltl/orders/:order_id/documents/:document_id/export",
            "GET /api/ltl/orders/:order_id/labels",
            "POST /api/ltl/orders/:order_id/labels",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing document route doc {route}"
            );
        }
        for document_type in [
            "bol",
            "shipping_label",
            "rate_confirmation",
            "pod",
            "invoice_packet",
            "claim_packet",
            "pickup_document",
        ] {
            assert!(contract.document_types.contains(&document_type));
            assert!(
                route_docs.contains(document_type),
                "missing document type route doc {document_type}"
            );
        }
        for source in [
            "order",
            "shipper",
            "consignee",
            "carrier",
            "classification",
            "accessorials",
            "audit_references",
        ] {
            assert!(contract.source_data.contains(&source));
        }
        assert_eq!(
            ltl_document_generation_decision("pod", true, &[LTL_ORDERS_DOCUMENTS]),
            Ok("generated")
        );
        assert_eq!(
            ltl_document_generation_decision("invoice_packet", false, &[LTL_ORDERS_DOCUMENTS]),
            Err("ltl_document_missing_data")
        );
        assert_eq!(
            ltl_document_generation_decision("pod", true, &[LTL_ORDERS_VIEW]),
            Err("ltl_document_not_permitted")
        );
    }

    #[test]
    fn ltl_billing_readiness_contract_blocks_handoff_until_closeout_evidence_is_ready() {
        let contract = ltl_billing_readiness_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/:order_id/billing-readiness",
            "POST /api/ltl/orders/:order_id/billing-handoff",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing billing route doc {route}"
            );
        }
        for comparison in [
            "quote_vs_actual",
            "accessorial_approval",
            "reweigh",
            "reclass",
            "dispute_state",
            "invoice_hold",
            "margin_visibility",
            "customer_billing_state",
            "carrier_pay_state",
        ] {
            assert!(contract.comparisons.contains(&comparison));
            assert!(
                route_docs.contains(comparison),
                "missing billing comparison doc {comparison}"
            );
        }

        let mut snapshot = execution_snapshot("delivered");
        snapshot.pod_document_count = 0;
        snapshot.carrier_invoice_count = 0;
        snapshot.rate_state = None;
        snapshot.unapproved_accessorial_count = 1;
        snapshot.unresolved_exception_count = 1;
        snapshot.open_claim_blocker_count = 1;
        snapshot.required_document_missing_count = 1;
        let blockers = ltl_billing_readiness_blockers(&snapshot);
        for blocker in contract.blockers {
            assert!(
                blockers.contains(&blocker.to_string()),
                "missing blocker {blocker}"
            );
        }
        snapshot.pod_document_count = 1;
        snapshot.carrier_invoice_count = 1;
        snapshot.rate_state = Some("rated".to_string());
        snapshot.unapproved_accessorial_count = 0;
        snapshot.unresolved_exception_count = 0;
        snapshot.open_claim_blocker_count = 0;
        snapshot.required_document_missing_count = 0;
        assert!(ltl_billing_readiness_blockers(&snapshot).is_empty());
        assert!(contract.redacted_fields.contains(&"margin"));
        assert_eq!(LTL_ORDERS_BILLING, "ltl.orders.billing");
    }

    #[test]
    fn ltl_claims_osd_contract_links_evidence_deadlines_packets_and_resolution() {
        let contract = ltl_claims_osd_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/:order_id/claims",
            "POST /api/ltl/orders/:order_id/claims",
            "PATCH /api/ltl/orders/:order_id/claims/:claim_id",
            "POST /api/ltl/orders/:order_id/claims/:claim_id/documents",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing claims route doc {route}"
            );
        }
        for claim_type in [
            "shortage",
            "damage",
            "concealed_damage",
            "refusal",
            "lost_freight",
            "overage",
            "misdelivery",
        ] {
            assert!(contract.claim_types.contains(&claim_type));
            assert!(
                route_docs.contains(claim_type),
                "missing claim type doc {claim_type}"
            );
        }
        for link in [
            "documents",
            "photos",
            "POD",
            "carrier",
            "customer",
            "invoice_hold",
            "tasks",
            "notifications",
            "audit_history",
        ] {
            assert!(contract.linked_context.contains(&link));
        }
        assert_eq!(
            ltl_claim_transition("evidence_pending", "carrier_review"),
            Ok("ltl_claim_status_updated")
        );
        assert_eq!(
            ltl_claim_transition("closed", "filed"),
            Err("ltl_claim_terminal_state")
        );
        assert_eq!(LTL_ORDERS_CLAIMS, "ltl.orders.claims");
    }

    #[test]
    fn ltl_exception_workflow_contract_tracks_owner_severity_resolution_and_customer_visibility() {
        let contract = ltl_exception_workflow_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/:order_id/exceptions",
            "POST /api/ltl/orders/:order_id/exceptions",
            "POST /api/ltl/orders/:order_id/exceptions/:exception_id/escalations",
            "POST /api/ltl/orders/:order_id/exceptions/:exception_id/resolution",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing exception route doc {route}"
            );
        }
        for exception_type in [
            "missed_pickup",
            "delayed_linehaul",
            "appointment_missed",
            "terminal_hold",
            "damage",
            "lost_freight",
            "address_correction",
            "reweigh",
            "reclass",
            "billing_hold",
            "carrier_no_response",
        ] {
            assert!(contract.exception_types.contains(&exception_type));
            assert!(
                route_docs.contains(exception_type),
                "missing exception type doc {exception_type}"
            );
        }
        for field in [
            "owner",
            "severity",
            "reason",
            "due_time",
            "next_action",
            "customer_visibility",
            "resolution",
            "audit_history",
        ] {
            assert!(contract.fields.contains(&field));
        }
        assert_eq!(
            ltl_exception_transition("open", "escalated"),
            Ok("ltl_exception_state_updated")
        );
        assert_eq!(
            ltl_exception_transition("resolved", "open"),
            Err("ltl_exception_terminal_state")
        );
        assert_eq!(LTL_ORDERS_EXCEPTIONS, "ltl.orders.exceptions");
    }

    #[test]
    fn ltl_customer_visibility_contract_allowlists_safe_payloads_and_denies_internal_fields() {
        let contract = ltl_customer_visibility_policy_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        assert_eq!(
            contract.route,
            "GET /api/ltl/orders/:order_id/customer-visibility"
        );
        assert!(route_docs.contains(contract.route));
        for field in [
            "status",
            "tracking",
            "pickup",
            "delivery_eta",
            "documents",
            "claims",
            "exceptions",
            "charges",
            "accessorials",
        ] {
            assert!(contract.allowlisted_fields.contains(&field));
            assert_eq!(
                ltl_customer_visibility_field_decision(field),
                Ok("customer_visible")
            );
            assert!(
                route_docs.contains(field),
                "missing visibility field doc {field}"
            );
        }
        for denied in [
            "internal_notes",
            "margin",
            "provider_payloads",
            "restricted_contact_data",
            "audit_internals",
            "override_details",
            "cross_company_data",
        ] {
            assert!(contract.denied_fields.contains(&denied));
            assert_eq!(
                ltl_customer_visibility_field_decision(denied),
                Err("ltl_customer_visibility_field_denied")
            );
            assert!(
                route_docs.contains(denied),
                "missing visibility deny doc {denied}"
            );
        }
        for consumer in ["customer_portal", "export", "notification"] {
            assert!(contract.consumers.contains(&consumer));
        }
        assert_eq!(
            LTL_ORDERS_CUSTOMER_VISIBILITY,
            "ltl.orders.customer_visibility"
        );
    }

    #[test]
    fn ltl_notification_routing_contract_respects_preferences_quiet_hours_retries_and_redaction() {
        let contract = ltl_notification_routing_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/:order_id/notifications",
            "POST /api/ltl/orders/:order_id/notifications",
            "POST /api/ltl/orders/:order_id/customer-notifications",
            "POST /api/ltl/orders/:order_id/customer-notifications/preview",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing notification route doc {route}"
            );
        }
        for event in [
            "pickup_scheduled",
            "missed_pickup",
            "in_transit",
            "delayed",
            "delivered",
            "pod_received",
            "exception",
            "billing_hold",
            "claim",
        ] {
            assert!(contract.events.contains(&event));
            assert!(
                route_docs.contains(event),
                "missing notification event doc {event}"
            );
        }
        for recipient in [
            "carrier",
            "customer_team",
            "shipper",
            "consignee",
            "dispatcher",
            "billing",
            "documents",
            "manager",
            "support",
        ] {
            assert!(contract.recipients.contains(&recipient));
        }
        assert_eq!(
            ltl_notification_route_decision("delivered", true, false, false),
            Ok("routed")
        );
        assert_eq!(
            ltl_notification_route_decision("exception", false, false, false),
            Ok("suppressed")
        );
        assert_eq!(
            ltl_notification_route_decision("claim", true, true, false),
            Ok("deferred")
        );
        assert_eq!(
            ltl_notification_route_decision("billing_hold", true, false, true),
            Ok("retry_required")
        );
        assert_eq!(
            ltl_notification_route_decision("unknown", true, false, false),
            Err("ltl_notification_event_invalid")
        );
        assert_eq!(LTL_ORDERS_NOTIFICATIONS, "ltl.orders.notifications");
    }

    #[test]
    fn ltl_bulk_actions_contract_requires_preview_permissions_idempotency_and_audit() {
        let contract = ltl_bulk_actions_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "POST /api/ltl/orders/bulk",
            "POST /api/ltl/orders/bulk/export",
            "POST /api/ltl/orders/bulk/print",
            "POST /api/dashboard/actions/create-task",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(route_docs.contains(route), "missing bulk route doc {route}");
        }
        for action in [
            "assign_owner",
            "request_tracking",
            "update_status",
            "print_labels",
            "print_bol",
            "export",
            "archive",
            "create_task",
            "request_pod",
            "send_notifications",
        ] {
            assert!(contract.actions.contains(&action));
            assert!(
                route_docs.contains(action),
                "missing bulk action doc {action}"
            );
        }
        for state in [
            "affected",
            "skipped",
            "blocked",
            "stale",
            "restricted",
            "unsafe",
            "permission_denied",
        ] {
            assert!(contract.review_states.contains(&state));
        }
        assert_eq!(
            ltl_bulk_review_decision("assign_owner", true, 3, 0),
            Ok("ready_to_apply")
        );
        assert_eq!(
            ltl_bulk_review_decision("export", true, 3, 1),
            Ok("review_required")
        );
        assert_eq!(
            ltl_bulk_review_decision("export", false, 3, 0),
            Err("ltl_bulk_permission_denied")
        );
        assert_eq!(
            ltl_bulk_review_decision("not_real", true, 1, 0),
            Err("ltl_bulk_action_invalid")
        );
    }

    #[test]
    fn ltl_import_replay_contract_rejects_unsafe_duplicate_cross_company_and_tracks_lineage() {
        let contract = ltl_import_replay_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/imports",
            "POST /api/ltl/orders/imports",
            "POST /api/ltl/orders/imports/validate",
            "POST /api/ltl/orders/imports/:import_id/review",
            "POST /api/ltl/orders/:order_id/replay-runs",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing import route doc {route}"
            );
        }
        for source in [
            "csv",
            "api",
            "customer_portal",
            "carrier_event",
            "quote_import",
        ] {
            assert!(contract.import_sources.contains(&source));
            assert!(
                route_docs.contains(source),
                "missing import source doc {source}"
            );
        }
        for target in [
            "carrier_event_replay",
            "quote_import",
            "tracking_event_replay",
            "duplicate_event_dedupe",
            "rollback",
        ] {
            assert!(contract.replay_targets.contains(&target));
        }
        assert_eq!(
            ltl_import_replay_decision("csv", false, false, true),
            Ok("accepted")
        );
        assert_eq!(
            ltl_import_replay_decision("csv", true, false, true),
            Err("cross_company")
        );
        assert_eq!(
            ltl_import_replay_decision("api", false, true, true),
            Err("duplicate")
        );
        assert_eq!(
            ltl_import_replay_decision("carrier_event", false, false, false),
            Err("unsafe")
        );
        assert_eq!(LTL_ORDERS_IMPORT, "ltl.orders.import");
        assert_eq!(LTL_ORDERS_REPLAY, "ltl.orders.replay");
    }

    #[test]
    fn ltl_route_failure_matrix_contract_covers_all_surfaces_without_blank_screen() {
        let contract = ltl_route_failure_matrix_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for family in [
            "list",
            "detail",
            "quote",
            "pickup",
            "tracking",
            "documents",
            "billing",
            "claims",
            "exceptions",
            "bulk",
            "notifications",
            "import",
            "replay",
            "export",
            "settings",
        ] {
            assert!(contract.route_families.contains(&family));
            assert!(
                route_docs.contains(family),
                "missing failure family doc {family}"
            );
        }
        for state in [
            "empty",
            "loading",
            "degraded",
            "unauthorized",
            "forbidden",
            "validation_failure",
            "conflict",
            "rate_limited",
            "server_failure",
            "unavailable",
            "provider_failure",
            "stale_source",
        ] {
            assert!(contract.failure_states.contains(&state));
            assert!(
                route_docs.contains(state),
                "missing failure state doc {state}"
            );
        }
        assert_eq!(
            ltl_route_failure_recovery_action("unauthorized"),
            Ok("permission_denial")
        );
        assert_eq!(
            ltl_route_failure_recovery_action("provider_failure"),
            Ok("retry_available")
        );
        assert_eq!(
            ltl_route_failure_recovery_action("unknown"),
            Err("ltl_failure_state_invalid")
        );
    }

    #[test]
    fn ltl_visual_contract_cleans_operator_surfaces_and_blocks_raw_api_copy() {
        let contract = ltl_visual_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for surface in [
            "tabs",
            "filter_chips",
            "tables",
            "action_bars",
            "inspector",
            "empty_states",
            "detail_sections",
            "document_panels",
            "exception_panels",
        ] {
            assert!(contract.surfaces.contains(&surface));
            assert!(
                route_docs.contains(surface),
                "missing visual surface doc {surface}"
            );
        }
        for state in [
            "desktop",
            "tablet",
            "keyboard_focus",
            "hover",
            "disabled",
            "loading",
            "selected",
            "error",
            "no_raw_api_text",
        ] {
            assert!(contract.states.contains(&state));
        }
        for banned in [
            "raw_api_labels",
            "weak_outlines",
            "giant_empty_panels",
            "clipped_columns",
            "overlapping_labels",
            "inconsistent_buttons",
            "html_looking_links",
        ] {
            assert!(contract.banned_patterns.contains(&banned));
            assert!(!ltl_visual_pattern_allowed(banned));
            assert!(
                route_docs.contains(banned),
                "missing visual banned doc {banned}"
            );
        }
        assert!(ltl_visual_pattern_allowed("compact_operator_table"));
    }

    #[test]
    fn ltl_export_controls_contract_covers_formats_redaction_permissions_empty_and_audit() {
        let contract = ltl_export_controls_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/export",
            "GET /api/ltl/orders/:order_id/audit/export",
            "POST /api/ltl/orders/bulk/export",
            "GET /api/ltl/orders/:order_id/documents/:document_id/export",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing export route doc {route}"
            );
        }
        for format in ["csv", "excel", "pdf"] {
            assert!(contract.formats.contains(&format));
            assert!(
                route_docs.contains(format),
                "missing export format doc {format}"
            );
        }
        for field in [
            "applied_filters",
            "generated_timestamp",
            "export_actor",
            "company",
            "visible_columns",
            "route_references",
            "audit_references",
        ] {
            assert!(contract.metadata_fields.contains(&field));
        }
        for redacted in [
            "restricted_rates",
            "margin",
            "contacts",
            "customer_details",
            "provider_payloads",
            "claim_internals",
            "cross_company_records",
        ] {
            assert!(contract.redacted_fields.contains(&redacted));
            assert!(
                route_docs.contains(redacted),
                "missing export redaction doc {redacted}"
            );
        }
        assert_eq!(ltl_export_decision("csv", true, true), Ok("export_ready"));
        assert_eq!(
            ltl_export_decision("xlsx", true, true),
            Err("ltl_export_format_invalid")
        );
        assert_eq!(
            ltl_export_decision("pdf", false, true),
            Err("ltl_permission_export_required")
        );
        assert_eq!(LTL_ORDERS_EXPORT, "ltl.orders.export");
    }

    #[test]
    fn ltl_accessibility_contract_covers_keyboard_focus_labels_contrast_and_disabled_states() {
        let contract = ltl_accessibility_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for surface in [
            "keyboard_filters",
            "tabs",
            "tables",
            "detail_route",
            "quote_workflow",
            "pickup_workflow",
            "document_generation",
            "claims",
            "modals",
            "exports",
            "action_buttons",
        ] {
            assert!(contract.surfaces.contains(&surface));
            assert!(
                route_docs.contains(surface),
                "missing accessibility surface doc {surface}"
            );
        }
        for check in [
            "accessible_names",
            "focus_order",
            "focus_indicators",
            "contrast_compliance",
            "reduced_motion",
            "semantic_table_labels",
            "screen_reader_status",
            "disabled_states",
            "confirmation_dialogs",
        ] {
            assert!(contract.checks.contains(&check));
        }
        assert_eq!(
            ltl_accessibility_gate(true, true, true, false),
            Ok("accessible")
        );
        assert_eq!(
            ltl_accessibility_gate(false, true, true, false),
            Err("missing_label")
        );
        assert_eq!(
            ltl_accessibility_gate(true, true, true, true),
            Err("keyboard_trap")
        );
    }

    #[test]
    fn ltl_post_deploy_smoke_contract_covers_routes_evidence_staleness_and_blockers() {
        let contract = ltl_post_deploy_smoke_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "/ltl-orders",
            "/ltl-orders/:order_id",
            "GET /api/ltl/orders",
            "GET /api/ltl/orders/:order_id",
            "POST /api/ltl/orders/:order_id/quotes/request",
            "POST /api/ltl/orders/:order_id/pickup/request",
            "POST /api/ltl/orders/:order_id/tracking-events",
            "POST /api/ltl/orders/:order_id/documents/generate",
            "POST /api/ltl/orders/:order_id/billing-handoff",
            "POST /api/ltl/orders/:order_id/claims",
            "POST /api/ltl/orders/:order_id/exceptions",
            "GET /api/ltl/orders/:order_id/quotes/compare",
            "GET /api/ltl/orders/:order_id/pickup/manifests",
            "GET /api/ltl/orders/export",
            "POST /api/ltl/orders/bulk",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing smoke route doc {route}"
            );
        }
        for workflow in [
            "loading_ltl_orders",
            "filtering_views",
            "opening_detail",
            "quote_workflow",
            "pickup_workflow",
            "tracking_sync",
            "documents",
            "exports",
            "bulk_actions",
            "degraded_state",
            "no_blank_screen",
        ] {
            assert!(contract.workflows.contains(&workflow));
            assert!(
                route_docs.contains(workflow),
                "missing smoke workflow doc {workflow}"
            );
        }
        for evidence in [
            "smoke_evidence",
            "route_coverage",
            "environment",
            "image_tag",
            "tested_user",
            "unresolved_blocker_notes",
        ] {
            assert!(contract.evidence_fields.contains(&evidence));
        }
        assert_eq!(
            ltl_post_deploy_smoke_decision(true, true, true, 0),
            Ok("smoke_passed")
        );
        assert_eq!(
            ltl_post_deploy_smoke_decision(false, true, true, 0),
            Err("script_failure")
        );
        assert_eq!(
            ltl_post_deploy_smoke_decision(true, false, true, 0),
            Err("stale_evidence")
        );
        assert_eq!(
            ltl_post_deploy_smoke_decision(true, true, false, 0),
            Err("route_coverage_mismatch")
        );
        assert_eq!(
            ltl_post_deploy_smoke_decision(true, true, true, 1),
            Err("release_blocker")
        );
    }

    #[test]
    fn ltl_rate_quote_audit_trail_contract_preserves_quotes_reasons_expiration_redaction_export_and_immutability(
    ) {
        let contract = ltl_rate_quote_audit_trail_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/:order_id/manual-quotes",
            "POST /api/ltl/orders/:order_id/manual-quotes",
            "POST /api/ltl/orders/:order_id/manual-quotes/:manual_quote_id/select",
            "GET /api/ltl/orders/:order_id/quotes/audit",
            "GET /api/ltl/orders/:order_id/audit/export",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing quote audit route doc {route}"
            );
        }
        for field in [
            "quoted_carrier",
            "rate",
            "service_option",
            "accessorial_set",
            "expiration",
            "selected_reason",
            "rejected_reason",
            "user",
            "timestamp",
            "source_request",
            "audit_immutable",
        ] {
            assert!(contract.preserved_fields.contains(&field));
            assert!(
                route_docs.contains(field),
                "missing quote audit field doc {field}"
            );
        }
        for surface in [
            "order_detail",
            "billing_review",
            "customer_communication",
            "audit_view",
            "export_behavior",
            "permission_redaction",
        ] {
            assert!(contract.permitted_surfaces.contains(&surface));
            assert!(
                route_docs.contains(surface),
                "missing quote audit surface doc {surface}"
            );
        }
        assert_eq!(
            ltl_rate_quote_audit_decision("select", Some("best service"), false, true, true),
            Ok("quote_selection_audited")
        );
        assert_eq!(
            ltl_rate_quote_audit_decision("reject", Some("expired"), false, true, true),
            Ok("quote_rejection_audited")
        );
        assert_eq!(
            ltl_rate_quote_audit_decision("expire", None, true, true, true),
            Ok("quote_expiration_audited")
        );
        assert_eq!(
            ltl_rate_quote_audit_decision("select", None, false, true, true),
            Err("ltl_quote_audit_reason_required")
        );
        assert_eq!(
            ltl_rate_quote_audit_decision("create", None, false, false, true),
            Ok("permission_redacted")
        );
        assert_eq!(
            ltl_rate_quote_audit_decision("create", None, false, true, false),
            Err("ltl_quote_audit_immutable")
        );
    }

    #[test]
    fn ltl_quote_invoice_variance_contract_routes_holds_approvals_redaction_and_audit() {
        let contract = ltl_quote_invoice_variance_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/:order_id/billing-readiness",
            "POST /api/ltl/orders/:order_id/billing-holds",
            "POST /api/ltl/orders/:order_id/invoice-variance/review",
            "POST /api/ltl/orders/:order_id/customer-approvals",
            "POST /api/ltl/orders/:order_id/manager-reviews",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing variance route doc {route}"
            );
        }
        for tolerance in [
            "customer_tolerance",
            "carrier_tolerance",
            "service_tolerance",
            "company_tolerance",
        ] {
            assert!(contract.tolerance_keys.contains(&tolerance));
            assert!(
                route_docs.contains(tolerance),
                "missing variance tolerance doc {tolerance}"
            );
        }
        for outcome in [
            "approved_adjustment",
            "billing_hold",
            "carrier_dispute",
            "manager_review",
            "customer_approval",
        ] {
            assert!(contract.outcomes.contains(&outcome));
            assert!(
                route_docs.contains(outcome),
                "missing variance outcome doc {outcome}"
            );
        }
        assert_eq!(
            ltl_quote_invoice_variance_route(1000.0, 1008.0, 10.0, false, false, false, true),
            Ok("approved_adjustment")
        );
        assert_eq!(
            ltl_quote_invoice_variance_route(1000.0, 1200.0, 10.0, false, true, false, true),
            Ok("carrier_dispute")
        );
        assert_eq!(
            ltl_quote_invoice_variance_route(1000.0, 1200.0, 10.0, true, false, false, true),
            Ok("customer_approval")
        );
        assert_eq!(
            ltl_quote_invoice_variance_route(1000.0, 1200.0, 10.0, false, false, true, true),
            Ok("manager_review")
        );
        assert_eq!(
            ltl_quote_invoice_variance_route(1000.0, 1200.0, 10.0, false, false, false, true),
            Ok("billing_hold")
        );
        assert_eq!(
            ltl_quote_invoice_variance_route(1000.0, 1200.0, 10.0, false, false, false, false),
            Err("ltl_variance_not_permitted")
        );
    }

    #[test]
    fn ltl_dimensional_weight_explanation_contract_calculates_density_class_redaction_and_exports()
    {
        let contract = ltl_dimensional_weight_explanation_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/:order_id/dimensional-explanation",
            "GET /api/ltl/orders/:order_id/quotes/compare",
            "GET /api/ltl/orders/:order_id/billing-readiness",
            "POST /api/ltl/orders/:order_id/claims",
            "GET /api/ltl/orders/export",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing dimensional route doc {route}"
            );
        }
        for input in [
            "length",
            "width",
            "height",
            "weight",
            "pallet_count",
            "NMFC",
            "customer_rules",
            "carrier_rules",
        ] {
            assert!(contract.inputs.contains(&input));
            assert!(
                route_docs.contains(input),
                "missing dimensional input doc {input}"
            );
        }
        for output in [
            "density",
            "dimensional_weight",
            "freight_class",
            "rate_impact",
            "missing_data",
            "redacted_explanation",
            "export_behavior",
        ] {
            assert!(contract.outputs.contains(&output));
            assert!(
                route_docs.contains(output),
                "missing dimensional output doc {output}"
            );
        }
        assert_eq!(
            ltl_density_lbs_per_cubic_foot(1200.0, 48.0, 40.0, 60.0),
            Some(18.0)
        );
        assert_eq!(
            ltl_dimensional_weight_lbs(48.0, 40.0, 60.0, 2, 139.0),
            Some(1658.0)
        );
        assert_eq!(
            ltl_freight_classification_validate("123456", 70.0),
            Ok("ltl_freight_classification_valid")
        );
        assert_eq!(
            ltl_dimensional_explanation_decision(false, false, false),
            Err("ltl_dimension_data_missing")
        );
        assert_eq!(
            ltl_dimensional_explanation_decision(true, true, false),
            Err("ltl_dimension_redaction_required")
        );
        assert_eq!(
            ltl_dimensional_explanation_decision(true, false, true),
            Ok("export_behavior")
        );
    }

    #[test]
    fn ltl_terminal_event_model_contract_ingests_duplicate_stale_eta_visibility_and_audit() {
        let contract = ltl_terminal_event_model_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/:order_id/tracking-events",
            "POST /api/ltl/orders/:order_id/tracking-events",
            "GET /api/ltl/orders/:order_id/terminal-history",
            "POST /api/ltl/orders/:order_id/terminal-history",
            "GET /api/ltl/orders/:order_id/customer-visibility",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing terminal event route doc {route}"
            );
        }
        for event_type in [
            "pickup_terminal",
            "linehaul_terminal",
            "destination_terminal",
            "out_for_delivery",
            "terminal_hold",
            "transfer",
            "delayed_terminal",
            "terminal_exception",
        ] {
            assert!(contract.event_types.contains(&event_type));
            assert!(
                route_docs.contains(event_type),
                "missing terminal event type doc {event_type}"
            );
        }
        for surface in [
            "tracking_timeline",
            "ETA",
            "exceptions",
            "customer_visibility",
            "carrier_performance",
        ] {
            assert!(contract.linked_surfaces.contains(&surface));
        }
        assert_eq!(
            ltl_terminal_event_ingestion_decision("out_for_delivery", Some("ev-1"), &[], false),
            Ok("eta_updated")
        );
        assert_eq!(
            ltl_terminal_event_ingestion_decision("transfer", Some("ev-1"), &["ev-1"], false),
            Err("ltl_terminal_duplicate_event")
        );
        assert_eq!(
            ltl_terminal_event_ingestion_decision("terminal_hold", None, &[], true),
            Ok("stale_event_recorded")
        );
        assert_eq!(
            ltl_terminal_event_ingestion_decision("not_real", None, &[], false),
            Err("ltl_terminal_event_invalid")
        );
    }

    #[test]
    fn ltl_appointment_delivery_rules_contract_covers_scheduling_reschedule_notifications_accessorials_and_audit(
    ) {
        let contract = ltl_appointment_delivery_rules_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/:order_id/appointments",
            "POST /api/ltl/orders/:order_id/appointments",
            "PATCH /api/ltl/orders/:order_id/appointments/:appointment_id",
            "POST /api/ltl/orders/:order_id/appointments/:appointment_id/confirm",
            "POST /api/ltl/orders/:order_id/appointments/:appointment_id/cancel",
            "POST /api/ltl/orders/:order_id/customer-notifications/preview",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing appointment rule route doc {route}"
            );
        }
        for state in [
            "appointment_required",
            "consignee_scheduling",
            "missed_delivery_appointment",
            "reschedule",
            "appointment_confirmation",
            "appointment_exception",
        ] {
            assert!(contract.states.contains(&state));
            assert!(
                route_docs.contains(state),
                "missing appointment state doc {state}"
            );
        }
        for surface in [
            "carrier_selection",
            "tracking_ETA",
            "customer_notifications",
            "exception_workflow",
            "billing_accessorial_eligibility",
        ] {
            assert!(contract.linked_surfaces.contains(&surface));
        }
        assert_eq!(
            ltl_delivery_appointment_rule_decision(true, false, false, false, false),
            Err("ltl_appointment_schedule_required")
        );
        assert_eq!(
            ltl_delivery_appointment_rule_decision(true, true, true, false, true),
            Ok("appointment_exception")
        );
        assert_eq!(
            ltl_delivery_appointment_rule_decision(true, true, true, true, true),
            Ok("reschedule")
        );
        assert_eq!(
            ltl_delivery_appointment_rule_decision(true, true, false, false, true),
            Ok("appointment_confirmation")
        );
    }

    #[test]
    fn ltl_consignee_contact_governance_contract_masks_documents_exports_notifications_and_audit() {
        let contract = ltl_consignee_contact_governance_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/:order_id/customer-visibility",
            "PATCH /api/ltl/orders/:order_id",
            "POST /api/ltl/orders/:order_id/documents/generate",
            "POST /api/ltl/orders/:order_id/labels",
            "POST /api/ltl/orders/:order_id/customer-notifications/preview",
            "GET /api/ltl/orders/export",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing consignee contact route doc {route}"
            );
        }
        for action in ["view", "edit", "mask", "export", "print"] {
            assert!(contract.actions.contains(&action));
            assert!(
                route_docs.contains(action),
                "missing consignee contact action doc {action}"
            );
        }
        for surface in [
            "BOLs",
            "labels",
            "pickup_documents",
            "notifications",
            "customer_facing_views",
            "contact_edit_history",
        ] {
            assert!(contract.surfaces.contains(&surface));
            assert!(
                route_docs.contains(surface),
                "missing consignee contact surface doc {surface}"
            );
        }
        for redacted in [
            "private_contact_name",
            "private_phone",
            "private_email",
            "after_hours_contact",
            "restricted_contact_notes",
        ] {
            assert!(contract.redacted_fields.contains(&redacted));
        }
        assert_eq!(
            ltl_consignee_contact_access_decision("view", true, false, true),
            Ok("visible")
        );
        assert_eq!(
            ltl_consignee_contact_access_decision("view", true, true, true),
            Ok("masked")
        );
        assert_eq!(
            ltl_consignee_contact_access_decision("edit", false, false, false),
            Err("ltl_consignee_contact_edit_not_permitted")
        );
        assert_eq!(
            ltl_consignee_contact_access_decision("not_real", true, false, false),
            Err("ltl_consignee_contact_action_invalid")
        );
    }

    #[test]
    fn ltl_multi_piece_shipment_contract_rolls_up_piece_labels_partial_exceptions_and_audit() {
        let contract = ltl_multi_piece_shipment_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/:order_id/pieces",
            "POST /api/ltl/orders/:order_id/pieces",
            "PATCH /api/ltl/orders/:order_id/pieces/:piece_id",
            "POST /api/ltl/orders/:order_id/labels",
            "POST /api/ltl/orders/:order_id/tracking-events",
            "POST /api/ltl/orders/:order_id/documents/generate",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing multi-piece route doc {route}"
            );
        }
        for field in [
            "piece_count",
            "dimensions",
            "weight",
            "labels",
            "status",
            "terminal_events",
            "piece_level_POD",
            "audit_events",
        ] {
            assert!(contract.piece_fields.contains(&field));
            assert!(
                route_docs.contains(field),
                "missing piece field doc {field}"
            );
        }
        for state in [
            "created",
            "label_generated",
            "in_transit",
            "partial_delivery",
            "partial_shortage",
            "partial_damage",
            "delivered",
        ] {
            assert!(contract.piece_states.contains(&state));
        }
        assert_eq!(
            ltl_multi_piece_status_rollup(&["delivered", "in_transit"]),
            Ok("partial_delivery")
        );
        assert_eq!(
            ltl_multi_piece_status_rollup(&["delivered", "partial_shortage"]),
            Ok("partial_shortage")
        );
        assert_eq!(
            ltl_multi_piece_status_rollup(&["delivered", "partial_damage"]),
            Ok("partial_damage")
        );
        assert_eq!(
            ltl_multi_piece_status_rollup(&["delivered", "delivered"]),
            Ok("delivered")
        );
        assert_eq!(
            ltl_multi_piece_status_rollup(&["missing"]),
            Err("ltl_piece_status_invalid")
        );
    }

    #[test]
    fn ltl_reweigh_reclass_dispute_packet_contract_requires_evidence_links_redaction_export_and_audit(
    ) {
        let contract = ltl_reweigh_reclass_dispute_packet_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "POST /api/ltl/orders/:order_id/reweigh-reclass/packets",
            "GET /api/ltl/orders/:order_id/reweigh-reclass/packets/:packet_id/export",
            "POST /api/ltl/orders/:order_id/documents/generate",
            "GET /api/ltl/orders/:order_id/billing-readiness",
            "POST /api/ltl/orders/:order_id/claims",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing dispute packet route doc {route}"
            );
        }
        for evidence in [
            "original_class",
            "revised_class",
            "original_weight",
            "revised_weight",
            "dimensions",
            "density",
            "photos",
            "carrier_notice",
            "operator_notes",
            "audit_references",
        ] {
            assert!(contract.required_evidence.contains(&evidence));
            assert!(
                route_docs.contains(evidence),
                "missing dispute evidence doc {evidence}"
            );
        }
        for workflow in [
            "billing_hold",
            "customer_approval",
            "carrier_dispute",
            "claim_workflow",
            "documents",
        ] {
            assert!(contract.linked_workflows.contains(&workflow));
        }
        let complete = [
            "original_class",
            "revised_class",
            "original_weight",
            "revised_weight",
            "dimensions",
            "density",
            "photos",
            "carrier_notice",
            "operator_notes",
            "audit_references",
        ];
        assert_eq!(
            ltl_reweigh_reclass_packet_decision(&complete, true, true),
            Ok("dispute_packet_ready")
        );
        assert_eq!(
            ltl_reweigh_reclass_packet_decision(&complete[..8], true, true),
            Err("ltl_dispute_packet_evidence_required")
        );
        assert_eq!(
            ltl_reweigh_reclass_packet_decision(&complete, false, true),
            Err("ltl_dispute_packet_not_permitted")
        );
        assert_eq!(
            ltl_reweigh_reclass_packet_decision(&complete, true, false),
            Err("ltl_dispute_packet_redaction_required")
        );
    }

    #[test]
    fn ltl_pickup_confirmation_idempotency_contract_blocks_duplicate_provider_import_manual_and_stale_pickup(
    ) {
        let contract = ltl_pickup_confirmation_idempotency_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "POST /api/ltl/orders/:order_id/pickup/confirm",
            "POST /api/ltl/orders/:order_id/replay-runs",
            "POST /api/ltl/orders/imports",
            "POST /api/ltl/orders/:order_id/tracking-events",
            "POST /api/ltl/orders/:order_id/notifications",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing pickup idempotency route doc {route}"
            );
        }
        for source in [
            "carrier_event_replay",
            "provider_retry",
            "csv_import",
            "api_import",
            "browser_retry",
            "manual_double_submit",
        ] {
            assert!(contract.duplicate_sources.contains(&source));
            assert!(
                route_docs.contains(source),
                "missing pickup duplicate source doc {source}"
            );
        }
        for output in [
            "tracking_events",
            "notifications",
            "tasks",
            "audit_outcomes",
        ] {
            assert!(contract.suppressed_outputs.contains(&output));
        }
        assert_eq!(
            ltl_pickup_confirmation_idempotency_decision(
                "provider_retry",
                Some("idem-1"),
                Some("ev-1"),
                &[],
                &[],
                false
            ),
            Ok("pickup_confirmation_recorded")
        );
        assert_eq!(
            ltl_pickup_confirmation_idempotency_decision(
                "provider_retry",
                Some("idem-1"),
                Some("ev-1"),
                &["idem-1"],
                &[],
                false
            ),
            Err("ltl_pickup_confirmation_duplicate")
        );
        assert_eq!(
            ltl_pickup_confirmation_idempotency_decision(
                "csv_import",
                Some("idem-2"),
                Some("ev-1"),
                &[],
                &["ev-1"],
                false
            ),
            Err("ltl_pickup_confirmation_duplicate")
        );
        assert_eq!(
            ltl_pickup_confirmation_idempotency_decision(
                "manual_double_submit",
                None,
                None,
                &[],
                &[],
                false
            ),
            Err("ltl_pickup_confirmation_idempotency_required")
        );
        assert_eq!(
            ltl_pickup_confirmation_idempotency_decision(
                "browser_retry",
                Some("idem-3"),
                None,
                &[],
                &[],
                true
            ),
            Err("ltl_pickup_confirmation_stale")
        );
    }

    #[test]
    fn ltl_data_quality_dashboard_contract_surfaces_issues_remediation_suppression_permissions_tenant_and_audit(
    ) {
        let contract = ltl_data_quality_dashboard_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/data-quality",
            "POST /api/ltl/orders/data-quality/bulk-review",
            "POST /api/ltl/orders/:order_id/data-quality/remediate",
            "GET /api/ltl/orders/:order_id/tracking-events",
            "GET /api/ltl/orders/:order_id/billing-readiness",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing data quality route doc {route}"
            );
        }
        for issue in [
            "missing_pro",
            "missing_bol",
            "impossible_weight_class",
            "missing_consignee",
            "missing_carrier",
            "stale_terminal_event",
            "missing_pod",
            "quote_invoice_variance",
            "duplicate_reference",
            "orphaned_tracking_event",
        ] {
            assert!(contract.issues.contains(&issue));
            assert!(
                route_docs.contains(issue),
                "missing data quality issue doc {issue}"
            );
        }
        for action in [
            "request_pro",
            "request_bol",
            "review_weight_class",
            "update_consignee",
            "assign_carrier",
            "refresh_terminal_event",
            "request_pod",
            "review_invoice_variance",
            "merge_duplicate_reference",
            "link_tracking_event",
            "bulk_review",
        ] {
            assert!(contract.remediation_actions.contains(&action));
            assert!(
                route_docs.contains(action),
                "missing remediation action doc {action}"
            );
        }
        for control in [
            "safe_remediation_actions",
            "false_positive_suppression",
            "permissions",
            "tenant_isolation",
            "audit_events",
        ] {
            assert!(contract.controls.contains(&control));
        }
        assert_eq!(
            ltl_data_quality_dashboard_decision("missing_pro", false, true, true, true),
            Ok("safe_remediation_ready")
        );
        assert_eq!(
            ltl_data_quality_dashboard_decision("duplicate_reference", true, true, true, true),
            Ok("false_positive_suppressed")
        );
        assert_eq!(
            ltl_data_quality_dashboard_decision("missing_pod", false, false, true, true),
            Err("ltl_data_quality_remediation_not_permitted")
        );
        assert_eq!(
            ltl_data_quality_dashboard_decision("missing_bol", false, true, false, true),
            Err("ltl_data_quality_cross_company_forbidden")
        );
        assert_eq!(
            ltl_data_quality_dashboard_decision("missing_carrier", false, true, true, false),
            Err("ltl_data_quality_audit_failed")
        );
    }

    #[test]
    fn ltl_customer_tariff_profile_rules_contract_enforces_profiles_fallback_blockers_minimums_permissions_and_audit(
    ) {
        let contract = ltl_customer_tariff_profile_rules_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/:order_id/customer-tariff-profile",
            "PUT /api/ltl/orders/:order_id/customer-tariff-profile",
            "GET /api/ltl/orders/:order_id/quotes/compare",
            "POST /api/ltl/orders/:order_id/carrier-selection",
            "GET /api/ltl/orders/:order_id/billing-readiness",
            "GET /api/ltl/orders/export",
            "GET /api/ltl/orders/:order_id/customer-visibility",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing tariff profile route doc {route}"
            );
        }
        for field in [
            "allowed_carriers",
            "excluded_carriers",
            "accessorial_rules",
            "markup",
            "minimum_charge",
            "service_exclusions",
            "quote_tolerance",
            "document_requirements",
            "billing_rules",
        ] {
            assert!(contract.rule_fields.contains(&field));
            assert!(
                route_docs.contains(field),
                "missing tariff rule field doc {field}"
            );
        }
        for surface in [
            "quote",
            "order_create",
            "carrier_selection",
            "documents",
            "billing_readiness",
            "exports",
            "customer_visible_responses",
        ] {
            assert!(contract.enforcement_surfaces.contains(&surface));
            assert!(
                route_docs.contains(surface),
                "missing tariff enforcement surface doc {surface}"
            );
        }
        assert_eq!(
            ltl_tariff_profile_match_decision(true, false),
            Ok("profile_matched")
        );
        assert_eq!(
            ltl_tariff_profile_match_decision(false, true),
            Ok("fallback_rules_applied")
        );
        assert_eq!(
            ltl_tariff_profile_match_decision(false, false),
            Err("ltl_tariff_profile_missing")
        );
        assert_eq!(
            ltl_tariff_profile_charge_amount(100.0, 15.0, 150.0),
            Ok(150.0)
        );
        assert_eq!(
            ltl_tariff_profile_charge_amount(200.0, 15.0, 150.0),
            Ok(230.0)
        );
        assert_eq!(
            ltl_tariff_profile_enforcement_decision(
                "Carrier A",
                &["Carrier A", "Carrier B"],
                &[],
                false,
                true
            ),
            Ok("profile_rules_enforced")
        );
        assert_eq!(
            ltl_tariff_profile_enforcement_decision("Carrier C", &["Carrier A"], &[], false, true),
            Err("ltl_tariff_profile_carrier_blocked")
        );
        assert_eq!(
            ltl_tariff_profile_enforcement_decision("Carrier A", &["Carrier A"], &[], true, true),
            Err("ltl_tariff_profile_service_excluded")
        );
        assert_eq!(
            ltl_tariff_profile_enforcement_decision("Carrier A", &[], &[], false, false),
            Err("ltl_tariff_profile_not_permitted")
        );
    }

    #[test]
    fn ltl_closeout_checklist_contract_blocks_missing_pod_open_claim_variance_and_requires_override_evidence(
    ) {
        let contract = ltl_closeout_checklist_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/:order_id/closeout-checklist",
            "POST /api/ltl/orders/:order_id/closeout",
            "POST /api/ltl/orders/:order_id/closeout/manager-override",
            "GET /api/ltl/orders/:order_id/billing-readiness",
            "GET /api/ltl/orders/:order_id/audit",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing closeout route doc {route}"
            );
        }
        for evidence in [
            "delivered_status",
            "pod_received",
            "claim_cleared_or_approved",
            "accessorials_resolved",
            "invoice_variance_cleared",
            "documents_complete",
            "tracking_closed",
            "audit_complete",
        ] {
            assert!(contract.required_evidence.contains(&evidence));
            assert!(
                route_docs.contains(evidence),
                "missing closeout evidence doc {evidence}"
            );
        }
        for blocker in [
            "missing_pod_blocker",
            "open_claim_blocker",
            "invoice_variance_blocker",
            "documents_incomplete_blocker",
            "tracking_open_blocker",
            "audit_incomplete_blocker",
        ] {
            assert!(contract.blocker_states.contains(&blocker));
        }
        for field in [
            "manager_override",
            "override_reason",
            "override_evidence",
            "override_permission",
            "override_audit_history",
        ] {
            assert!(contract.override_fields.contains(&field));
            assert!(
                route_docs.contains(field),
                "missing closeout override doc {field}"
            );
        }
        assert_eq!(
            ltl_closeout_checklist_decision(true, false, false, false, false, None, false),
            Ok("closeout_ready")
        );
        assert_eq!(
            ltl_closeout_checklist_decision(false, true, false, false, false, None, false),
            Ok("missing_pod_blocker")
        );
        assert_eq!(
            ltl_closeout_checklist_decision(false, false, true, false, false, None, false),
            Ok("open_claim_blocker")
        );
        assert_eq!(
            ltl_closeout_checklist_decision(false, false, false, true, false, None, false),
            Ok("invoice_variance_blocker")
        );
        assert_eq!(
            ltl_closeout_checklist_decision(
                false,
                false,
                true,
                true,
                true,
                Some("approved exception"),
                true
            ),
            Ok("manager_override_ready")
        );
        assert_eq!(
            ltl_closeout_checklist_decision(false, false, true, false, true, None, true),
            Err("ltl_closeout_override_reason_required")
        );
        assert_eq!(
            ltl_closeout_checklist_decision(false, false, true, false, true, Some("reason"), false),
            Err("ltl_closeout_override_not_permitted")
        );
    }

    #[test]
    fn ltl_final_production_acceptance_gate_contract_blocks_missing_stale_route_and_release_evidence(
    ) {
        let contract = ltl_final_production_acceptance_gate_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/ltl/orders/production-acceptance",
            "POST /api/ltl/orders/production-acceptance/signoff",
            "GET /api/ltl/orders/data-quality",
            "GET /api/ltl/orders/export",
            "GET /api/ltl/orders/:order_id/documents",
            "GET /api/ltl/orders/:order_id/billing-readiness",
            "GET /api/ltl/orders/:order_id/tracking-events",
            "GET /api/ltl/orders/:order_id/claims",
        ] {
            assert!(contract.routes.contains(&route));
            assert!(
                route_docs.contains(route),
                "missing final acceptance route doc {route}"
            );
        }
        for evidence in [
            "route_documentation",
            "permission_tests",
            "smoke_coverage",
            "export_verification",
            "document_generation",
            "billing_readiness",
            "tracking_sync",
            "claims",
            "visual_checks",
            "accessibility",
            "no demo data",
            "no_raw_api_labels",
            "rollback",
            "owner_approval",
        ] {
            assert!(
                route_docs.contains(evidence),
                "missing final acceptance evidence doc {evidence}"
            );
        }
        for evidence in [
            "route_documentation",
            "permission_tests",
            "smoke_coverage",
            "export_verification",
            "document_generation",
            "billing_readiness",
            "tracking_sync",
            "claims",
            "visual_checks",
            "accessibility",
            "synthetic_data_absent",
            "no_raw_api_labels",
            "rollback",
            "owner_approval",
        ] {
            assert!(contract.required_evidence.contains(&evidence));
        }
        for report_field in [
            "gate_status",
            "missing_items",
            "stale_items",
            "route_mismatches",
            "release_blocker_reporting",
        ] {
            assert!(contract.report_fields.contains(&report_field));
            assert!(
                route_docs.contains(report_field),
                "missing acceptance report field doc {report_field}"
            );
        }
        assert_eq!(
            ltl_final_production_acceptance_gate_decision(true, true, true, 0, true),
            Ok("acceptance_gate_passed")
        );
        assert_eq!(
            ltl_final_production_acceptance_gate_decision(true, true, false, 0, true),
            Err("ltl_acceptance_route_docs_missing")
        );
        assert_eq!(
            ltl_final_production_acceptance_gate_decision(false, true, true, 0, true),
            Err("ltl_acceptance_evidence_missing")
        );
        assert_eq!(
            ltl_final_production_acceptance_gate_decision(true, false, true, 0, true),
            Err("ltl_acceptance_evidence_stale")
        );
        assert_eq!(
            ltl_final_production_acceptance_gate_decision(true, true, true, 1, true),
            Err("ltl_acceptance_release_blocker")
        );
        assert_eq!(
            ltl_final_production_acceptance_gate_decision(true, true, true, 0, false),
            Err("ltl_acceptance_owner_approval_missing")
        );
    }

    #[test]
    fn ltl_order_list_sql_is_company_scoped_filtered_paginated_and_not_synthetic() {
        let source = include_str!("ltl_orders.rs");

        for required in [
            "where company_name = $1",
            "order_number ilike '%' || $3 || '%'",
            "coalesce(load_number, '') ilike '%' || $4 || '%'",
            "customer_name ilike '%' || $5 || '%'",
            "shipper_name ilike '%' || $6 || '%'",
            "consignee_name ilike '%' || $7 || '%'",
            "coalesce(carrier_name, '') ilike '%' || $8 || '%'",
            "coalesce(pro_number, '') ilike '%' || $9 || '%'",
            "coalesce(bol_number, '') ilike '%' || $10 || '%'",
            "coalesce(po_number, '') ilike '%' || $11 || '%'",
            "pickup_at::date = $12 or delivery_eta_at::date = $12",
            "status = $13",
            "exception_state = $14",
            "billing_state = $15",
            "limit $16",
            "offset $17",
            "Vec<LtlOrderListRow>",
        ] {
            assert!(source.contains(required), "missing LTL list SQL {required}");
        }

        let implementation = source
            .split("#[cfg(test)]")
            .next()
            .expect("implementation section exists")
            .to_ascii_lowercase();
        for forbidden in ["demo", "placeholder", "sample"] {
            assert!(
                !implementation.contains(forbidden),
                "LTL list API must not synthesize {forbidden} rows"
            );
        }
    }

    fn valid_create_request() -> LtlOrderCreateRequest {
        LtlOrderCreateRequest {
            company_name: None,
            order_number: Some(" LTL-1001 ".to_string()),
            load_number: Some(" LOAD-1001 ".to_string()),
            customer: LtlPartyInput {
                id: None,
                name: "Atlas Foods".to_string(),
            },
            shipper: LtlPartyInput {
                id: None,
                name: "Dallas Cold Storage".to_string(),
            },
            consignee: LtlPartyInput {
                id: None,
                name: "Atlanta Grocery DC".to_string(),
            },
            pickup_date: NaiveDate::from_ymd_opt(2026, 6, 8),
            delivery_date: NaiveDate::from_ymd_opt(2026, 6, 10),
            origin: LtlLocationInput {
                name: "Dallas Cold Storage".to_string(),
                city: Some("Dallas".to_string()),
                state: Some("TX".to_string()),
                postal_code: Some("75201".to_string()),
            },
            destination: LtlLocationInput {
                name: "Atlanta Grocery DC".to_string(),
                city: Some("Atlanta".to_string()),
                state: Some("GA".to_string()),
                postal_code: Some("30301".to_string()),
            },
            freight_lines: vec![LtlFreightLineInput {
                pieces: 4,
                package_type: "pallet".to_string(),
                weight_lbs: 2400.0,
                length_in: Some(48.0),
                width_in: Some(40.0),
                height_in: Some(54.0),
                nmfc: Some("123456".to_string()),
                freight_class: "70".to_string(),
                commodity: "Frozen food".to_string(),
                stackable: false,
                hazardous: false,
                temperature_controlled: true,
            }],
            accessorials: vec![LtlAccessorialInput {
                code: "LFT".to_string(),
                label: Some("Liftgate".to_string()),
            }],
            references: vec![LtlReferenceInput {
                reference_type: "PO".to_string(),
                value: "PO-77".to_string(),
            }],
            billing_terms: Some("prepaid".to_string()),
            special_instructions: Some("Call before pickup".to_string()),
        }
    }

    #[test]
    fn ltl_order_create_normalizes_and_validates_required_payload() {
        let request = valid_create_request();
        let normalized =
            normalize_ltl_create_order_request(request, "Saber Logistics").expect("valid create");

        assert_eq!(normalized.company_name, "Saber Logistics");
        assert_eq!(normalized.order_number.as_deref(), Some("LTL-1001"));
        assert_eq!(normalized.customer.name, "Atlas Foods");
        assert_eq!(normalized.total_pieces, 4);
        assert_eq!(normalized.total_pallets, 4);
        assert_eq!(normalized.total_weight_lbs, 2400.0);
        assert_eq!(normalized.billing_terms, "prepaid");
        assert_eq!(normalized.references[0].reference_type, "PO");

        let mut missing_customer = valid_create_request();
        missing_customer.customer.name = " ".to_string();
        assert_eq!(
            normalize_ltl_create_order_request(missing_customer, "Saber").unwrap_err(),
            "ltl_customer_required"
        );

        let mut missing_reference = valid_create_request();
        missing_reference.references.clear();
        assert_eq!(
            normalize_ltl_create_order_request(missing_reference, "Saber").unwrap_err(),
            "ltl_reference_required"
        );

        let mut invalid_class = valid_create_request();
        invalid_class.freight_lines[0].freight_class = "999".to_string();
        assert_eq!(
            normalize_ltl_create_order_request(invalid_class, "Saber").unwrap_err(),
            "ltl_invalid_freight_class"
        );
    }

    #[test]
    fn ltl_order_create_requires_permission_csrf_idempotency_and_company_scope() {
        assert!(can_create_ltl_orders(&user(&["ltl.orders.create"])));
        assert!(can_create_ltl_orders(&user(&["ltl.orders.admin"])));
        assert!(can_create_ltl_orders(&user(&["search.admin"])));
        assert!(!can_create_ltl_orders(&user(&["ltl.orders.view"])));

        let mut headers = HeaderMap::new();
        assert!(ltl_require_csrf(&headers).is_err());
        headers.insert(LTL_CSRF_HEADER, "ltl-orders.v1".parse().unwrap());
        assert!(ltl_require_csrf(&headers).is_ok());
        assert!(ltl_idempotency_key(&headers).is_err());
        headers.insert(LTL_IDEMPOTENCY_HEADER, "ltl-create-1001".parse().unwrap());
        assert_eq!(
            ltl_idempotency_key(&headers).unwrap().as_str(),
            "ltl-create-1001"
        );

        let mut cross_company = valid_create_request();
        cross_company.company_name = Some("Other Company".to_string());
        assert_eq!(
            normalize_ltl_create_order_request(cross_company, "Saber").unwrap_err(),
            "ltl_cross_company_forbidden"
        );
    }

    #[test]
    fn ltl_order_create_sql_persists_order_children_idempotency_and_audit() {
        let source = include_str!("ltl_orders.rs");

        for required in [
            ".route(\"/orders\", get(list_ltl_orders).post(create_ltl_order))",
            "ltl_idempotency_claim(db, &user, &headers, \"POST /api/ltl/orders\", &normalized)",
            "insert into ltl_orders",
            "insert into ltl_order_freight_lines",
            "insert into ltl_order_references",
            "insert into ltl_order_accessorials",
            "insert into ltl_order_lifecycle_state",
            "insert into ltl_order_rating_state",
            "insert into ltl_order_tender_state",
            "insert into ltl_order_document_links",
            "insert into ltl_order_tracking_state",
            "insert into ltl_order_billing_state",
            "insert into ltl_order_audit_events",
            "ltl_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response_body)",
            "\"created\"",
            "\"document_count\"",
            "\"freight_line_count\"",
            "\"redacted_fields\"",
        ] {
            assert!(
                source.contains(required),
                "missing LTL create implementation fragment {required}"
            );
        }

        let csrf_index = source
            .find("ltl_require_csrf(&headers)")
            .expect("CSRF guard");
        let idempotency_index = source
            .find("ltl_idempotency_claim(")
            .expect("idempotency guard");
        let insert_index = source.find("insert into ltl_orders").expect("order insert");
        assert!(
            csrf_index < idempotency_index && idempotency_index < insert_index,
            "CSRF and idempotency must happen before LTL create side effects"
        );
    }

    fn valid_update_request() -> LtlOrderUpdateRequest {
        LtlOrderUpdateRequest {
            expected_updated_at: Utc.with_ymd_and_hms(2026, 6, 7, 12, 0, 0).unwrap(),
            reason: "Customer corrected delivery appointment".to_string(),
            load_number: Some(Some(" LOAD-2002 ".to_string())),
            customer: Some(LtlPartyInput {
                id: None,
                name: "Atlas Foods East".to_string(),
            }),
            shipper: Some(LtlPartyInput {
                id: None,
                name: "Dallas Cold Storage".to_string(),
            }),
            consignee: Some(LtlPartyInput {
                id: None,
                name: "Atlanta Grocery DC".to_string(),
            }),
            pickup_date: Some(NaiveDate::from_ymd_opt(2026, 6, 9).unwrap()),
            delivery_date: Some(NaiveDate::from_ymd_opt(2026, 6, 11).unwrap()),
            origin: Some(LtlLocationInput {
                name: "Dallas Cold Storage".to_string(),
                city: Some("Dallas".to_string()),
                state: Some("TX".to_string()),
                postal_code: Some("75201".to_string()),
            }),
            destination: Some(LtlLocationInput {
                name: "Atlanta Grocery DC".to_string(),
                city: Some("Atlanta".to_string()),
                state: Some("GA".to_string()),
                postal_code: Some("30301".to_string()),
            }),
            freight_lines: Some(vec![LtlFreightLineInput {
                pieces: 5,
                package_type: "pallet".to_string(),
                weight_lbs: 3000.0,
                length_in: Some(48.0),
                width_in: Some(40.0),
                height_in: Some(54.0),
                nmfc: Some("123456".to_string()),
                freight_class: "70".to_string(),
                commodity: "Frozen food".to_string(),
                stackable: false,
                hazardous: false,
                temperature_controlled: true,
            }]),
            accessorials: Some(vec![LtlAccessorialInput {
                code: "APPT".to_string(),
                label: Some("Appointment".to_string()),
            }]),
            references: Some(vec![LtlReferenceInput {
                reference_type: "PO".to_string(),
                value: "PO-88".to_string(),
            }]),
            billing_terms: Some("prepaid".to_string()),
            special_instructions: Some(Some(
                "Do not expose this appointment contact in audit".to_string(),
            )),
        }
    }

    fn valid_replay_request(operation: &str, provider_reference: &str) -> LtlReplayRequest {
        LtlReplayRequest {
            company_name: None,
            operation: operation.to_string(),
            provider_reference: Some(provider_reference.to_string()),
            failed_correlation_id: Some("failed-corr-1001".to_string()),
            reason: "Provider outage recovery".to_string(),
            requester: Some("Ops lead".to_string()),
            approval_id: Some("APPROVAL-1".to_string()),
            dry_run: false,
        }
    }

    #[test]
    fn ltl_order_update_normalizes_allowed_fields_and_detects_changes() {
        let request = valid_update_request();
        let normalized = normalize_ltl_update_order_request(request).expect("valid update");

        assert_eq!(normalized.load_number.as_deref(), Some("LOAD-2002"));
        assert_eq!(
            normalized.customer.as_ref().unwrap().name,
            "Atlas Foods East"
        );
        assert_eq!(normalized.total_pieces, Some(5));
        assert_eq!(normalized.total_weight_lbs, Some(3000.0));
        assert_eq!(normalized.billing_terms.as_deref(), Some("prepaid"));
        assert_eq!(
            normalized.redacted_fields,
            vec!["special_instructions".to_string()]
        );
        assert!(normalized.has_changes());

        let mut missing_reason = valid_update_request();
        missing_reason.reason = " ".to_string();
        assert_eq!(
            normalize_ltl_update_order_request(missing_reason).unwrap_err(),
            "ltl_update_reason_required"
        );

        let mut invalid_update = valid_update_request();
        invalid_update.delivery_date = Some(NaiveDate::from_ymd_opt(2026, 6, 1).unwrap());
        assert_eq!(
            normalize_ltl_update_order_request(invalid_update).unwrap_err(),
            "ltl_delivery_date_invalid"
        );
    }

    #[test]
    fn ltl_order_update_requires_permission_csrf_idempotency_and_blocks_unsafe_states() {
        assert!(can_edit_ltl_orders(&user(&["ltl.orders.edit"])));
        assert!(can_edit_ltl_orders(&user(&["ltl.orders.admin"])));
        assert!(can_edit_ltl_orders(&user(&["search.admin"])));
        assert!(!can_edit_ltl_orders(&user(&["ltl.orders.create"])));

        for status in ["closed", "canceled"] {
            assert_eq!(
                ltl_update_status_blocker(
                    status,
                    "not_tendered",
                    "not_ready",
                    "none",
                    false,
                    "rated"
                ),
                Some("ltl_update_terminal_state")
            );
        }
        assert_eq!(
            ltl_update_status_blocker("draft", "accepted", "not_ready", "none", false, "rated"),
            Some("ltl_update_active_tender")
        );
        assert_eq!(
            ltl_update_status_blocker(
                "draft",
                "not_tendered",
                "handed_off",
                "none",
                false,
                "rated"
            ),
            Some("ltl_update_billing_handoff")
        );
        assert_eq!(
            ltl_update_status_blocker(
                "draft",
                "not_tendered",
                "not_ready",
                "submitted",
                false,
                "rated"
            ),
            Some("ltl_update_claim_open")
        );
        assert_eq!(
            ltl_update_status_blocker("draft", "not_tendered", "not_ready", "none", true, "rated"),
            Some("ltl_update_documents_locked")
        );
        assert_eq!(
            ltl_update_status_blocker(
                "draft",
                "not_tendered",
                "not_ready",
                "none",
                false,
                "expired"
            ),
            Some("ltl_update_expired_rate")
        );
    }

    #[test]
    fn ltl_order_update_sql_guards_stale_writes_blockers_children_and_audit_redaction() {
        let source = include_str!("ltl_orders.rs");

        for required in [
            ".route(\"/orders/:order_id\", patch(update_ltl_order))",
            "PATCH /api/ltl/orders/:order_id",
            "ltl_require_csrf(&headers)",
            "ltl_idempotency_claim(",
            "\"PATCH /api/ltl/orders/:order_id\"",
            "&idempotency_payload",
            "select id, company_name, status, billing_state, updated_at",
            "ltl_order_tender_state",
            "ltl_order_rating_state",
            "ltl_order_document_links",
            "ltl_order_claims_state",
            "updated_at = $24",
            "delete from ltl_order_freight_lines",
            "insert into ltl_order_freight_lines",
            "delete from ltl_order_references",
            "insert into ltl_order_references",
            "delete from ltl_order_accessorials",
            "insert into ltl_order_accessorials",
            "insert into ltl_order_audit_events",
            "\"old_value\"",
            "\"new_value\"",
            "\"reason\"",
            "\"redacted_fields\"",
            "ltl_store_idempotency_json(db, &idempotency, StatusCode::OK, &response_body)",
        ] {
            assert!(
                source.contains(required),
                "missing LTL update implementation fragment {required}"
            );
        }

        let stale_guard = source
            .find("ltl_update_stale")
            .expect("stale update guard exists");
        let audit_index = source
            .find("insert into ltl_order_audit_events")
            .expect("audit insert exists");
        assert!(
            stale_guard < audit_index,
            "stale writes must stop before audit side effects"
        );
    }

    #[test]
    fn ltl_replay_request_normalizes_operations_and_blocks_unsafe_inputs() {
        let request = valid_replay_request("tender", "PROVIDER-123");
        let normalized =
            normalize_ltl_replay_request(request, "Saber Logistics").expect("valid replay");

        assert_eq!(normalized.company_name, "Saber Logistics");
        assert_eq!(normalized.operation, "tender");
        assert_eq!(
            normalized.provider_reference.as_deref(),
            Some("PROVIDER-123")
        );
        assert_eq!(normalized.reason, "Provider outage recovery");
        assert!(!normalized.dry_run);
        assert_eq!(
            normalized.replay_targets,
            vec![
                "provider_reference".to_string(),
                "failed_correlation_id".to_string()
            ]
        );

        for operation in [
            "provider_callback",
            "tracking_update",
            "document_generation",
            "billing_handoff",
            "edi_acknowledgement",
            "export",
            "notification",
            "audit_write",
        ] {
            assert_eq!(
                normalize_ltl_replay_request(valid_replay_request(operation, "REF-1"), "Saber")
                    .expect("operation supported")
                    .operation,
                operation
            );
        }

        let mut cross_company = valid_replay_request("tender", "PROVIDER-123");
        cross_company.company_name = Some("Other Company".to_string());
        assert_eq!(
            normalize_ltl_replay_request(cross_company, "Saber").unwrap_err(),
            "ltl_replay_cross_company_forbidden"
        );

        let mut missing_reference = valid_replay_request("tender", " ");
        missing_reference.failed_correlation_id = None;
        assert_eq!(
            normalize_ltl_replay_request(missing_reference, "Saber").unwrap_err(),
            "ltl_replay_reference_required"
        );

        let mut invalid_operation = valid_replay_request("rate_replay", "PROVIDER-123");
        invalid_operation.reason = "Unsupported replay".to_string();
        assert_eq!(
            normalize_ltl_replay_request(invalid_operation, "Saber").unwrap_err(),
            "ltl_replay_operation_invalid"
        );
    }

    #[test]
    fn ltl_replay_requires_permission_csrf_idempotency_and_duplicate_keys() {
        assert!(can_replay_ltl_orders(&user(&["ltl.orders.replay"])));
        assert!(can_replay_ltl_orders(&user(&["ltl.orders.admin"])));
        assert!(can_replay_ltl_orders(&user(&["search.admin"])));
        assert!(!can_replay_ltl_orders(&user(&["ltl.orders.view"])));

        let mut headers = HeaderMap::new();
        assert!(ltl_require_csrf(&headers).is_err());
        headers.insert(LTL_CSRF_HEADER, "ltl-orders.v1".parse().unwrap());
        assert!(ltl_require_csrf(&headers).is_ok());
        assert!(ltl_idempotency_key(&headers).is_err());
        headers.insert(LTL_IDEMPOTENCY_HEADER, "ltl-replay-1001".parse().unwrap());
        assert_eq!(
            ltl_idempotency_key(&headers).unwrap().as_str(),
            "ltl-replay-1001"
        );

        let request = normalize_ltl_replay_request(
            valid_replay_request("billing_handoff", "HANDOFF-99"),
            "Saber",
        )
        .expect("valid replay");
        assert_eq!(
            ltl_replay_duplicate_key(Uuid::nil(), &request),
            "billing_handoff:HANDOFF-99"
        );

        let dry_run = NormalizedLtlReplayRequest {
            dry_run: true,
            ..request
        };
        assert_eq!(ltl_replay_result_state(&dry_run), "dry_run");
    }

    #[test]
    fn ltl_replay_sql_logs_attempts_prevents_duplicates_and_audits_evidence() {
        let source = include_str!("ltl_orders.rs");
        let migration = include_str!("../../migrations/0287_ltl_order_replay_log.sql");

        for required in [
            ".route(\"/orders/:order_id/replay-runs\", post(create_ltl_replay_run))",
            "POST /api/ltl/orders/:order_id/replay-runs",
            "ltl_require_csrf(&headers)",
            "ltl_idempotency_claim(",
            "\"POST /api/ltl/orders/:order_id/replay-runs\"",
            "ltl_order_replay_log",
            "ltl_replay_duplicate_key",
            "provider_reference",
            "failed_correlation_id",
            "replay_correlation_id",
            "duplicate_prevented",
            "partial_failure_recovery",
            "insert_ltl_replay_audit",
            "insert into ltl_order_audit_events",
            "ltl_store_idempotency_json(db, &idempotency, StatusCode::CREATED, &response_body)",
        ] {
            assert!(
                source.contains(required),
                "missing LTL replay source contract {required}"
            );
        }

        for required in [
            "create table if not exists ltl_order_replay_log",
            "company_name text not null",
            "order_id uuid not null",
            "operation text not null",
            "provider_reference text",
            "failed_correlation_id text",
            "replay_correlation_id text not null",
            "duplicate_key text not null",
            "result_state text not null",
            "partial_failure_recovery boolean not null default false",
            "ltl_replay_company_order_duplicate_uidx",
        ] {
            assert!(
                migration.contains(required),
                "missing LTL replay migration contract {required}"
            );
        }

        let route_docs = include_str!("../../../apiroutes.md");
        for required in [
            "POST /api/ltl/orders/:order_id/replay-runs",
            "LTL disaster recovery replay API",
            "ltl_order_replay_log",
            "ltl_replay_duplicate_prevented",
            "partial failure recovery",
            "manual recovery steps",
        ] {
            assert!(
                route_docs.contains(required),
                "missing LTL replay route doc {required}"
            );
        }
    }

    fn execution_snapshot(status: &str) -> LtlOrderExecutionSnapshot {
        LtlOrderExecutionSnapshot {
            id: Uuid::nil(),
            company_name: "Saber Logistics".to_string(),
            order_number: "LTL-1001".to_string(),
            status: status.to_string(),
            billing_state: "not_ready".to_string(),
            updated_at: Utc::now(),
            rate_state: None,
            selected_quote_id: None,
            selected_carrier: None,
            tender_state: None,
            confirmed_pickup_count: 0,
            delivered_event_count: 0,
            pod_document_count: 0,
            carrier_invoice_count: 0,
            required_document_missing_count: 0,
            unresolved_exception_count: 0,
            open_claim_blocker_count: 0,
            unapproved_accessorial_count: 0,
        }
    }

    #[test]
    fn ltl_execution_v1_permissions_and_state_machine_are_stable() {
        assert!(can_rate_ltl_orders(&user(&["ltl.orders.rate"])));
        assert!(can_select_ltl_carrier(&user(&[
            "ltl.orders.select_carrier"
        ])));
        assert!(can_tender_ltl_orders(&user(&["ltl.orders.tender"])));
        assert!(can_manage_ltl_appointments(&user(&[
            "ltl.orders.appointments"
        ])));
        assert!(can_manage_ltl_documents(&user(&["ltl.orders.documents"])));
        assert!(can_manage_ltl_tracking(&user(&["ltl.orders.tracking"])));
        assert!(can_view_ltl_billing(&user(&["ltl.orders.billing"])));
        assert!(can_view_ltl_audit(&user(&["ltl.orders.audit"])));
        assert!(can_admin_ltl_orders(&user(&["ltl.orders.admin"])));
        assert!(!can_rate_ltl_orders(&user(&["ltl.orders.view"])));

        assert!(ltl_transition_allowed("draft", "rated"));
        assert!(ltl_transition_allowed("rated", "carrier_selected"));
        assert!(ltl_transition_allowed("carrier_selected", "tendered"));
        assert!(ltl_transition_allowed("tendered", "pickup_scheduled"));
        assert!(ltl_transition_allowed("pickup_scheduled", "picked_up"));
        assert!(ltl_transition_allowed("picked_up", "in_transit"));
        assert!(ltl_transition_allowed("in_transit", "delivered"));
        assert!(ltl_transition_allowed("delivered", "billing_ready"));
        assert!(!ltl_transition_allowed("draft", "delivered"));

        let mut snapshot = execution_snapshot("draft");
        assert_eq!(
            ltl_transition_prerequisite_missing(&snapshot, "rated"),
            Some("ltl_transition_prerequisite_missing")
        );
        snapshot.selected_quote_id = Some(Uuid::nil());
        snapshot.rate_state = Some("rated".to_string());
        assert_eq!(
            ltl_transition_prerequisite_missing(&snapshot, "rated"),
            None
        );
        assert_eq!(
            ltl_transition_prerequisite_missing(&snapshot, "carrier_selected"),
            Some("ltl_transition_prerequisite_missing")
        );
        snapshot.selected_carrier = Some("Carrier One".to_string());
        assert_eq!(
            ltl_transition_prerequisite_missing(&snapshot, "carrier_selected"),
            None
        );
        assert_eq!(
            ltl_transition_prerequisite_missing(&snapshot, "tendered"),
            Some("ltl_transition_prerequisite_missing")
        );
        snapshot.tender_state = Some("accepted".to_string());
        assert_eq!(
            ltl_transition_prerequisite_missing(&snapshot, "tendered"),
            None
        );
        assert_eq!(
            ltl_transition_prerequisite_missing(&snapshot, "pickup_scheduled"),
            Some("ltl_transition_prerequisite_missing")
        );
        snapshot.confirmed_pickup_count = 1;
        assert_eq!(
            ltl_transition_prerequisite_missing(&snapshot, "pickup_scheduled"),
            None
        );
    }

    #[test]
    fn ltl_billing_readiness_and_audit_redaction_are_operator_safe() {
        let mut snapshot = execution_snapshot("delivered");
        let blockers = ltl_billing_readiness_blockers(&snapshot);
        assert!(blockers.contains(&"missing POD".to_string()));
        assert!(blockers.contains(&"missing carrier invoice".to_string()));
        assert!(blockers.contains(&"missing selected quote or rate".to_string()));

        snapshot.delivered_event_count = 1;
        snapshot.pod_document_count = 1;
        snapshot.carrier_invoice_count = 1;
        snapshot.rate_state = Some("rated".to_string());
        assert!(ltl_billing_readiness_blockers(&snapshot).is_empty());

        let redacted = redact_ltl_value(json!({
            "public": "visible",
            "tokens": "secret",
            "restricted_margin": 17,
            "nested": {
                "credentials": "hidden",
                "note": "kept"
            }
        }));
        assert_eq!(redacted["public"], "visible");
        assert_eq!(redacted["tokens"], "redacted");
        assert_eq!(redacted["restricted_margin"], "redacted");
        assert_eq!(redacted["nested"]["credentials"], "redacted");
        assert_eq!(redacted["nested"]["note"], "kept");
    }

    #[test]
    fn ltl_execution_v1_routes_migration_and_docs_are_backed() {
        let source = include_str!("ltl_orders.rs");
        let migration = include_str!("../../migrations/0322_ltl_execution_v1.sql");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "\"/orders/:order_id/lifecycle-transitions\"",
            "post(create_ltl_lifecycle_transition)",
            "\"/orders/:order_id/manual-quotes\"",
            "get(list_ltl_manual_quotes).post(create_ltl_manual_quote)",
            "\"/orders/:order_id/manual-quotes/:manual_quote_id/select\"",
            "post(select_ltl_manual_quote)",
            "\"/orders/:order_id/carrier-selection\"",
            "post(select_ltl_order_carrier)",
            ".route(\"/orders/:order_id/tenders\", post(create_ltl_tender))",
            "\"/orders/:order_id/tenders/:tender_id/retry\"",
            "post(retry_ltl_tender)",
            "\"/orders/:order_id/appointments\"",
            "get(list_ltl_appointments).post(create_ltl_appointment)",
            "\"/orders/:order_id/documents\"",
            "get(list_ltl_documents).post(link_ltl_document)",
            "\"/orders/:order_id/documents/generate\"",
            "post(generate_ltl_document)",
            "\"/orders/:order_id/labels\"",
            "get(list_ltl_labels).post(record_ltl_label)",
            "\"/orders/:order_id/tracking-events\"",
            "get(list_ltl_tracking_events).post(create_ltl_tracking_event)",
            "\"/orders/:order_id/billing-readiness\"",
            "get(get_ltl_billing_readiness)",
            ".route(\"/orders/:order_id/audit\", get(list_ltl_audit_events))",
            "ltl_require_csrf(&headers)",
            "ltl_idempotency_claim(",
            "insert_ltl_audit_event(",
        ] {
            assert!(
                source.contains(required),
                "missing LTL execution source contract {required}"
            );
        }

        for required in [
            "create table if not exists ltl_order_manual_quotes",
            "create table if not exists ltl_order_tenders",
            "create table if not exists ltl_order_tracking_events",
            "ltl_orders_status_check",
            "billing_hold",
            "ltl_manual_quotes_company_order_idx",
            "ltl_tenders_company_order_idx",
            "ltl_tracking_events_company_order_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing LTL execution migration contract {required}"
            );
        }

        for required in [
            "POST /api/ltl/orders/:order_id/lifecycle-transitions",
            "GET/POST /api/ltl/orders/:order_id/manual-quotes",
            "POST /api/ltl/orders/:order_id/manual-quotes/:manual_quote_id/select",
            "POST /api/ltl/orders/:order_id/carrier-selection",
            "POST /api/ltl/orders/:order_id/tenders",
            "POST /api/ltl/orders/:order_id/tenders/:tender_id/retry",
            "GET/POST /api/ltl/orders/:order_id/appointments",
            "GET /api/ltl/orders/:order_id/documents",
            "POST /api/ltl/orders/:order_id/documents",
            "POST /api/ltl/orders/:order_id/documents/generate",
            "GET/POST /api/ltl/orders/:order_id/labels",
            "GET /api/ltl/orders/:order_id/tracking-events",
            "POST /api/ltl/orders/:order_id/tracking-events",
            "GET /api/ltl/orders/:order_id/billing-readiness",
            "GET /api/ltl/orders/:order_id/audit",
        ] {
            assert!(
                route_docs.contains(required),
                "missing LTL execution route doc {required}"
            );
        }
    }
}
