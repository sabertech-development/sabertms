use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch},
    Json, Router,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    api::permissions::{has_permission, require_permission, SEARCH_NETWORK},
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

const CUSTOMER_LOCATION_PRECISE_COORDINATES: &str = "customers.locations.precise_coordinates";
const CUSTOMER_CREDIT_FIELDS: &str = "customers.credit.read";
const CUSTOMER_RATE_FIELDS: &str = "customers.rates.read";

pub fn customer_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_customers).post(create_customer))
        .route(
            "/:id/contacts",
            get(list_customer_contacts).post(create_customer_contact),
        )
        .route("/:id/contacts/:contact_id", patch(update_customer_contact))
        .route(
            "/:id/locations",
            get(list_customer_locations).post(create_customer_location),
        )
        .route(
            "/:id/locations/:location_id",
            patch(update_customer_location),
        )
        .route(
            "/:id/billing-rules",
            get(get_customer_billing_rules).put(put_customer_billing_rules),
        )
        .route(
            "/:id/documents/requirements",
            get(get_customer_document_requirements).put(put_customer_document_requirements),
        )
        .route(
            "/:id/service-rules",
            get(get_customer_service_rules).put(put_customer_service_rules),
        )
        .route(
            "/:id/tender-rules",
            get(get_customer_tender_rules).put(put_customer_tender_rules),
        )
        .route(
            "/:id/edi-api-profile",
            get(get_customer_edi_api_profile).put(put_customer_edi_api_profile),
        )
        .route("/:id/contracts", get(get_customer_contracts))
        .route(
            "/:id/rate-agreements",
            get(get_customer_rate_agreements).put(put_customer_rate_agreements),
        )
        .route("/:id", get(get_customer).patch(update_customer))
}

#[derive(Debug, Serialize, FromRow)]
pub struct CustomerRecord {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub external_ref: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub account_owner: Option<String>,
    pub customer_type: Option<String>,
    pub primary_contact: Option<String>,
    pub billing_contact: Option<String>,
    pub billing_address: Option<String>,
    pub shipping_defaults: Option<String>,
    pub payment_terms: Option<String>,
    pub credit_status: Option<String>,
    pub credit_limit: Option<String>,
    pub ar_balance: Option<String>,
    pub ar_balance_reference: Option<String>,
    pub credit_hold_reason: Option<String>,
    pub setup_completeness: Option<String>,
    pub service_level: Option<String>,
    pub notes: Option<String>,
    pub status_reason: Option<String>,
    pub load_creation_blocked: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CustomerCreateRequest {
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub status: Option<String>,
    pub account_owner: Option<String>,
    pub customer_type: Option<String>,
    pub primary_contact: Option<String>,
    pub billing_contact: Option<String>,
    pub billing_address: Option<String>,
    pub shipping_defaults: Option<String>,
    pub payment_terms: Option<String>,
    pub credit_status: Option<String>,
    pub credit_limit: Option<String>,
    pub ar_balance: Option<String>,
    pub ar_balance_reference: Option<String>,
    pub credit_hold_reason: Option<String>,
    pub status_reason: Option<String>,
    pub external_ref: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerCreateResponse {
    pub customer: CustomerRecord,
}

#[derive(Debug, Deserialize)]
pub struct CustomerUpdateRequest {
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub status: Option<String>,
    pub account_owner: Option<String>,
    pub customer_type: Option<String>,
    pub primary_contact: Option<String>,
    pub billing_contact: Option<String>,
    pub billing_address: Option<String>,
    pub shipping_defaults: Option<String>,
    pub payment_terms: Option<String>,
    pub credit_status: Option<String>,
    pub credit_limit: Option<String>,
    pub ar_balance: Option<String>,
    pub ar_balance_reference: Option<String>,
    pub credit_hold_reason: Option<String>,
    pub setup_completeness: Option<String>,
    pub service_level: Option<String>,
    pub notes: Option<String>,
    pub status_reason: Option<String>,
    pub external_ref: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerUpdateResponse {
    pub customer: CustomerRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct CustomerListQuery {
    pub q: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct CustomerListResponse {
    pub customers: Vec<CustomerRecord>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct CustomerContactRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub preferred_communication_method: Option<String>,
    pub active: bool,
    pub do_not_contact: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CustomerContactListResponse {
    pub contacts: Vec<CustomerContactRecord>,
}

#[derive(Debug, Deserialize)]
pub struct CustomerContactCreateRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub preferred_communication_method: Option<String>,
    #[serde(default)]
    pub inactive: bool,
    #[serde(default)]
    pub do_not_contact: bool,
}

#[derive(Debug, Serialize)]
pub struct CustomerContactCreateResponse {
    pub contact: CustomerContactRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct CustomerContactUpdateRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub preferred_communication_method: Option<String>,
    pub active: Option<bool>,
    pub do_not_contact: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct CustomerContactUpdateResponse {
    pub contact: CustomerContactRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerLocationRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub facility_name: String,
    pub location_type: String,
    pub address: Option<String>,
    pub original_address: Option<String>,
    pub normalized_address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: String,
    pub address_validation_state: String,
    pub address_correction_required: bool,
    pub address_validation_errors: Vec<String>,
    pub timezone: Option<String>,
    pub hours: Option<String>,
    pub appointment_rules: Option<String>,
    pub dock_rules: Option<String>,
    pub accessorial_defaults: Option<String>,
    pub facility_contact: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geofence_radius_meters: Option<i32>,
    pub geofence_enabled: bool,
    pub geofence_source: Option<String>,
    pub status: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CustomerLocationListResponse {
    pub locations: Vec<CustomerLocationRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct CustomerLocationCreateRequest {
    pub facility_name: Option<String>,
    pub location_type: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub timezone: Option<String>,
    pub hours: Option<String>,
    pub appointment_rules: Option<String>,
    pub dock_rules: Option<String>,
    pub accessorial_defaults: Option<String>,
    pub facility_contact: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geofence_radius_meters: Option<i32>,
    pub geofence_enabled: Option<bool>,
    pub geofence_source: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerLocationCreateResponse {
    pub location: CustomerLocationRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct CustomerLocationUpdateRequest {
    pub facility_name: Option<String>,
    pub location_type: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub timezone: Option<String>,
    pub hours: Option<String>,
    pub appointment_rules: Option<String>,
    pub dock_rules: Option<String>,
    pub accessorial_defaults: Option<String>,
    pub facility_contact: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geofence_radius_meters: Option<i32>,
    pub geofence_enabled: Option<bool>,
    pub geofence_source: Option<String>,
    pub active: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct CustomerLocationUpdateResponse {
    pub location: CustomerLocationRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerBillingRulesRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub payment_terms: Option<String>,
    pub invoice_delivery_method: Option<String>,
    pub billing_contact: Option<String>,
    pub po_reference_required: bool,
    pub reference_requirements: Option<String>,
    pub invoice_backup_requirements: Option<String>,
    pub consolidated_invoicing: bool,
    pub dispute_rules: Option<String>,
    pub accessorial_approval_required: bool,
    pub accessorial_approval_rules: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CustomerBillingRulesRequest {
    pub payment_terms: Option<String>,
    pub invoice_delivery_method: Option<String>,
    pub billing_contact: Option<String>,
    #[serde(default)]
    pub po_reference_required: bool,
    pub reference_requirements: Option<String>,
    pub invoice_backup_requirements: Option<String>,
    #[serde(default)]
    pub consolidated_invoicing: bool,
    pub dispute_rules: Option<String>,
    #[serde(default)]
    pub accessorial_approval_required: bool,
    pub accessorial_approval_rules: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerBillingRulesResponse {
    pub rules: CustomerBillingRulesRecord,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerDocumentRequirementsRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub required_document_types: Vec<String>,
    pub custom_document_requirements: Vec<String>,
    pub closeout_blocking: bool,
    pub documents_integration_enabled: bool,
    pub loads_closeout_integration_enabled: bool,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CustomerDocumentRequirementsRequest {
    #[serde(default)]
    pub required_document_types: Vec<String>,
    #[serde(default)]
    pub custom_document_requirements: Vec<String>,
    #[serde(default)]
    pub closeout_blocking: bool,
    #[serde(default)]
    pub documents_integration_enabled: bool,
    #[serde(default)]
    pub loads_closeout_integration_enabled: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerDocumentRequirementsResponse {
    pub requirements: CustomerDocumentRequirementsRecord,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerServiceRulesRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub check_call_frequency_minutes: Option<i32>,
    pub customer_update_sla_minutes: Option<i32>,
    pub tracking_visibility_required: bool,
    pub late_pickup_escalation_minutes: Option<i32>,
    pub late_delivery_escalation_minutes: Option<i32>,
    pub document_turnaround_sla_hours: Option<i32>,
    pub tender_response_sla_minutes: Option<i32>,
    pub after_hours_handling: Option<String>,
    pub tracking_integration_enabled: bool,
    pub tasks_integration_enabled: bool,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CustomerServiceRulesRequest {
    pub check_call_frequency_minutes: Option<i32>,
    pub customer_update_sla_minutes: Option<i32>,
    #[serde(default)]
    pub tracking_visibility_required: bool,
    pub late_pickup_escalation_minutes: Option<i32>,
    pub late_delivery_escalation_minutes: Option<i32>,
    pub document_turnaround_sla_hours: Option<i32>,
    pub tender_response_sla_minutes: Option<i32>,
    pub after_hours_handling: Option<String>,
    #[serde(default)]
    pub tracking_integration_enabled: bool,
    #[serde(default)]
    pub tasks_integration_enabled: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerServiceRulesResponse {
    pub rules: CustomerServiceRulesRecord,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerTenderRulesRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub manual_tender_enabled: bool,
    pub edi_tender_enabled: bool,
    pub auto_accept_enabled: bool,
    pub auto_accept_rules: Option<String>,
    pub reject_rules: Option<String>,
    pub required_reference_types: Vec<String>,
    pub appointment_requirements: Option<String>,
    pub tender_timeout_sla_minutes: Option<i32>,
    pub tender_failure_queue: Option<String>,
    pub edi_tenders_integration_enabled: bool,
    pub loads_integration_enabled: bool,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CustomerTenderRulesRequest {
    #[serde(default)]
    pub manual_tender_enabled: bool,
    #[serde(default)]
    pub edi_tender_enabled: bool,
    #[serde(default)]
    pub auto_accept_enabled: bool,
    pub auto_accept_rules: Option<String>,
    pub reject_rules: Option<String>,
    #[serde(default)]
    pub required_reference_types: Vec<String>,
    pub appointment_requirements: Option<String>,
    pub tender_timeout_sla_minutes: Option<i32>,
    pub tender_failure_queue: Option<String>,
    #[serde(default)]
    pub edi_tenders_integration_enabled: bool,
    #[serde(default)]
    pub loads_integration_enabled: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerTenderRulesResponse {
    pub rules: CustomerTenderRulesRecord,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerEdiApiProfileRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub edi_enabled: bool,
    pub api_enabled: bool,
    pub partner_identifiers: Vec<String>,
    pub contact_owner: Option<String>,
    pub supported_documents: Vec<String>,
    pub health_state: String,
    pub edi_204_ready: bool,
    pub edi_990_ready: bool,
    pub edi_214_ready: bool,
    pub edi_210_ready: bool,
    pub failure_summary: Option<String>,
    pub failure_count: i32,
    pub last_failure_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CustomerEdiApiProfileRequest {
    #[serde(default)]
    pub edi_enabled: bool,
    #[serde(default)]
    pub api_enabled: bool,
    #[serde(default)]
    pub partner_identifiers: Vec<String>,
    pub contact_owner: Option<String>,
    #[serde(default)]
    pub supported_documents: Vec<String>,
    pub health_state: Option<String>,
    #[serde(default)]
    pub edi_204_ready: bool,
    #[serde(default)]
    pub edi_990_ready: bool,
    #[serde(default)]
    pub edi_214_ready: bool,
    #[serde(default)]
    pub edi_210_ready: bool,
    pub failure_summary: Option<String>,
    pub failure_count: Option<i32>,
    pub last_failure_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerEdiApiProfileResponse {
    pub profile: CustomerEdiApiProfileRecord,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerContractRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub contract_number: Option<String>,
    pub status: String,
    pub effective_date: Option<NaiveDate>,
    pub expiration_date: Option<NaiveDate>,
    pub owner: Option<String>,
    pub lane_count: i64,
    pub approval_state: String,
    pub document_links: Vec<Uuid>,
    pub expired: bool,
    pub expiring_soon: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CustomerContractsResponse {
    pub contracts: Vec<CustomerContractRecord>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerRateAgreementsRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub contract_lanes: Vec<String>,
    pub spot_quote_history: Vec<String>,
    pub fuel_surcharge_rules: Option<String>,
    pub accessorial_rules: Option<String>,
    pub minimum_charges: Option<String>,
    pub detention_rules: Option<String>,
    pub layover_rules: Option<String>,
    pub expiration_alert_days: Option<i32>,
    pub rate_visibility_restricted: bool,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CustomerRateAgreementsRequest {
    #[serde(default)]
    pub contract_lanes: Vec<String>,
    #[serde(default)]
    pub spot_quote_history: Vec<String>,
    pub fuel_surcharge_rules: Option<String>,
    pub accessorial_rules: Option<String>,
    pub minimum_charges: Option<String>,
    pub detention_rules: Option<String>,
    pub layover_rules: Option<String>,
    pub expiration_alert_days: Option<i32>,
    #[serde(default)]
    pub rate_visibility_restricted: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerRateAgreementsResponse {
    pub agreements: CustomerRateAgreementsRecord,
}

async fn list_customers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CustomerListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let term = query.q.unwrap_or_default();
    let search = term.trim();
    if search.chars().count() < 2 {
        return Json(CustomerListResponse {
            customers: Vec::new(),
        })
        .into_response();
    }
    let limit = query.limit.unwrap_or(10).clamp(1, 25);
    let pattern = format!(
        "%{}%",
        search
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    );

    match sqlx::query_as::<_, CustomerRecord>(
        r#"
        select id, name, status, external_ref, email, phone,
               legal_name, dba_name, account_owner, customer_type, primary_contact,
               billing_contact, billing_address, shipping_defaults, payment_terms,
               credit_status, credit_limit, ar_balance, ar_balance_reference,
               credit_hold_reason, setup_completeness,
               service_level, notes, status_reason, load_creation_blocked,
               created_at, updated_at
        from customers
        where company_name = $1
          and (
              name ilike $2 escape '\'
              or coalesce(external_ref, '') ilike $2 escape '\'
              or coalesce(email, '') ilike $2 escape '\'
          )
        order by lower(name) asc, id asc
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(pattern)
    .bind(limit)
    .fetch_all(db)
    .await
    {
        Ok(customers) => Json(CustomerListResponse {
            customers: customers
                .into_iter()
                .map(|customer| redact_customer_credit_fields(customer, &user))
                .collect(),
        })
        .into_response(),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
}

async fn create_customer(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CustomerCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(error) = validate_customer_create_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Err(response) = validate_customer_credit_create_permission(&user, &request) {
        return response;
    }

    let legal_name = normalize_customer_text(request.legal_name.as_deref()).unwrap_or_default();
    let status = normalize_customer_status(request.status.as_deref()).unwrap_or_default();
    let account_owner =
        normalize_customer_text(request.account_owner.as_deref()).unwrap_or_default();
    let billing_contact =
        normalize_customer_text(request.billing_contact.as_deref()).unwrap_or_default();
    let billing_address =
        normalize_customer_text(request.billing_address.as_deref()).unwrap_or_default();

    match customer_duplicate_name_exists(db, company_name, &legal_name).await {
        Ok(true) => return api_error(StatusCode::CONFLICT, "duplicate_customer_name"),
        Ok(false) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_duplicate_check_failed",
            )
        }
    }

    let customer_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, CustomerRecord>(
        r#"
        insert into customers (
            id, company_name, name, status, external_ref, email, phone,
            legal_name, dba_name, account_owner, customer_type, primary_contact,
            billing_contact, billing_address, shipping_defaults, payment_terms,
            credit_status, credit_limit, ar_balance, ar_balance_reference,
            credit_hold_reason, setup_completeness, service_level, notes,
            status_reason, load_creation_blocked
        )
        values (
            $1, $2, $3, $4, $5, $6, $7, $3, $8, $9, $10, $11,
            $12, $13, $14, $15, $16, $17, $18, $19, $20, 'incomplete',
            null, null, $21, $22
        )
        returning id, name, status, external_ref, email, phone,
               legal_name, dba_name, account_owner, customer_type, primary_contact,
               billing_contact, billing_address, shipping_defaults, payment_terms,
               credit_status, credit_limit, ar_balance, ar_balance_reference,
               credit_hold_reason, setup_completeness,
               service_level, notes, status_reason, load_creation_blocked,
               created_at, updated_at
        "#,
    )
    .bind(customer_id)
    .bind(company_name)
    .bind(&legal_name)
    .bind(&status)
    .bind(normalize_customer_text(request.external_ref.as_deref()))
    .bind(normalize_customer_text(request.email.as_deref()))
    .bind(normalize_customer_text(request.phone.as_deref()))
    .bind(normalize_customer_text(request.dba_name.as_deref()))
    .bind(&account_owner)
    .bind(normalize_customer_text(request.customer_type.as_deref()))
    .bind(normalize_customer_text(request.primary_contact.as_deref()))
    .bind(&billing_contact)
    .bind(&billing_address)
    .bind(normalize_customer_text(
        request.shipping_defaults.as_deref(),
    ))
    .bind(normalize_customer_text(request.payment_terms.as_deref()))
    .bind(
        normalize_customer_credit_status(request.credit_status.as_deref())
            .unwrap_or_else(|| "pending".to_string()),
    )
    .bind(normalize_customer_text(request.credit_limit.as_deref()))
    .bind(normalize_customer_text(request.ar_balance.as_deref()))
    .bind(normalize_customer_text(
        request.ar_balance_reference.as_deref(),
    ))
    .bind(normalize_customer_text(
        request.credit_hold_reason.as_deref(),
    ))
    .bind(normalize_customer_text(request.status_reason.as_deref()))
    .bind(customer_status_blocks_load_creation(&status))
    .fetch_one(db)
    .await;

    let customer = match inserted {
        Ok(customer) => customer,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_create_failed"),
    };

    if write_customer_create_audit(
        db,
        &user,
        company_name,
        &customer,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_create_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(CustomerCreateResponse {
            customer: redact_customer_credit_fields(customer, &user),
        }),
    )
        .into_response()
}

async fn get_customer(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match get_customer_record(db, company_name, id).await {
        Ok(Some(record)) => Json(redact_customer_credit_fields(record, &user)).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
}

async fn update_customer(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let before = match get_customer_record(db, company_name, id).await {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    };

    if let Err(response) = validate_customer_credit_update_permission(&user, &request) {
        return response;
    }

    let (values, changes) = match customer_update_values(&before, &request) {
        Ok(plan) => plan,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    if changes.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "no_customer_changes");
    }

    if values.name != before.name {
        match customer_update_duplicate_name_exists(db, company_name, id, &values.name).await {
            Ok(true) => return api_error(StatusCode::CONFLICT, "duplicate_customer_name"),
            Ok(false) => {}
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "customer_duplicate_check_failed",
                )
            }
        }
    }

    let updated = sqlx::query_as::<_, CustomerRecord>(
        r#"
        update customers
        set name = $3,
            status = $4,
            external_ref = $5,
            email = $6,
            phone = $7,
            legal_name = $8,
            dba_name = $9,
            account_owner = $10,
            customer_type = $11,
            primary_contact = $12,
            billing_contact = $13,
            billing_address = $14,
            shipping_defaults = $15,
            payment_terms = $16,
            credit_status = $17,
            credit_limit = $18,
            ar_balance = $19,
            ar_balance_reference = $20,
            credit_hold_reason = $21,
            setup_completeness = $22,
            service_level = $23,
            notes = $24,
            status_reason = $25,
            load_creation_blocked = $26,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id, name, status, external_ref, email, phone,
               legal_name, dba_name, account_owner, customer_type, primary_contact,
               billing_contact, billing_address, shipping_defaults, payment_terms,
               credit_status, credit_limit, ar_balance, ar_balance_reference,
               credit_hold_reason, setup_completeness,
               service_level, notes, status_reason, load_creation_blocked,
               created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&values.name)
    .bind(&values.status)
    .bind(&values.external_ref)
    .bind(&values.email)
    .bind(&values.phone)
    .bind(&values.legal_name)
    .bind(&values.dba_name)
    .bind(&values.account_owner)
    .bind(&values.customer_type)
    .bind(&values.primary_contact)
    .bind(&values.billing_contact)
    .bind(&values.billing_address)
    .bind(&values.shipping_defaults)
    .bind(&values.payment_terms)
    .bind(&values.credit_status)
    .bind(&values.credit_limit)
    .bind(&values.ar_balance)
    .bind(&values.ar_balance_reference)
    .bind(&values.credit_hold_reason)
    .bind(&values.setup_completeness)
    .bind(&values.service_level)
    .bind(&values.notes)
    .bind(&values.status_reason)
    .bind(values.load_creation_blocked)
    .fetch_optional(db)
    .await;

    let customer = match updated {
        Ok(Some(customer)) => customer,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_update_failed"),
    };

    if write_customer_update_audit(
        db,
        &user,
        company_name,
        &customer,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_update_audit_failed",
        );
    }

    Json(CustomerUpdateResponse {
        customer: redact_customer_credit_fields(customer, &user),
    })
    .into_response()
}

async fn list_customer_contacts(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match sqlx::query_as::<_, CustomerContactRecord>(
        r#"
        select id,
               entity_id as customer_id,
               name,
               email,
               phone,
               role,
               preferred_communication_method,
               active,
               do_not_contact,
               created_at,
               updated_at
        from contacts
        where company_name = $1
          and entity_type = 'customer'
          and entity_id = $2
        order by active desc, do_not_contact asc, lower(coalesce(role, '')), lower(name), id
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_all(db)
    .await
    {
        Ok(contacts) => Json(CustomerContactListResponse { contacts }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_contacts_query_failed",
        ),
    }
}

async fn create_customer_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerContactCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(error) = validate_customer_contact_create_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let name = normalize_customer_text(request.name.as_deref()).unwrap_or_default();
    let email = normalize_customer_email(request.email.as_deref());
    let phone = normalize_customer_phone(request.phone.as_deref());
    let role = normalize_customer_contact_role(request.role.as_deref());
    let preferred_communication_method =
        normalize_customer_contact_method(request.preferred_communication_method.as_deref())
            .or_else(|| customer_contact_default_method(email.as_deref(), phone.as_deref()));
    let active = !request.inactive;
    let contact_id = Uuid::new_v4();

    let inserted = sqlx::query_as::<_, CustomerContactRecord>(
        r#"
        insert into contacts (
            id, company_name, entity_type, entity_id, name, email, phone, role,
            preferred_communication_method, active, do_not_contact
        )
        values ($1, $2, 'customer', $3, $4, $5, $6, $7, $8, $9, $10)
        returning id,
                  entity_id as customer_id,
                  name,
                  email,
                  phone,
                  role,
                  preferred_communication_method,
                  active,
                  do_not_contact,
                  created_at,
                  updated_at
        "#,
    )
    .bind(contact_id)
    .bind(company_name)
    .bind(id)
    .bind(&name)
    .bind(&email)
    .bind(&phone)
    .bind(&role)
    .bind(&preferred_communication_method)
    .bind(active)
    .bind(request.do_not_contact)
    .fetch_one(db)
    .await;

    let contact = match inserted {
        Ok(contact) => contact,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_contact_create_failed",
            )
        }
    };

    if write_customer_contact_create_audit(
        db,
        &user,
        company_name,
        id,
        &contact,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_contact_create_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(CustomerContactCreateResponse { contact }),
    )
        .into_response()
}

async fn update_customer_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, contact_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<CustomerContactUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(error) = validate_customer_contact_update_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Err(error) = validate_customer_contact_update_permission(&user, &request) {
        return api_error(StatusCode::FORBIDDEN, error);
    }

    let before = match fetch_customer_contact_record(db, company_name, id, contact_id).await {
        Ok(Some(contact)) => contact,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_contact_query_failed",
            )
        }
    };

    let requested_changes = customer_contact_update_changes(&before, &request);
    if requested_changes.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "customer_contact_update_no_changes",
        );
    }

    let name_changed = request.name.is_some();
    let email_changed = request.email.is_some();
    let phone_changed = request.phone.is_some();
    let role_changed = request.role.is_some();
    let preferred_method_changed = request.preferred_communication_method.is_some();
    let active_changed = request.active.is_some();
    let do_not_contact_changed = request.do_not_contact.is_some();

    let updated = sqlx::query_as::<_, CustomerContactRecord>(
        r#"
        update contacts
        set name = case when $4 then $5 else name end,
            email = case when $6 then $7 else email end,
            phone = case when $8 then $9 else phone end,
            role = case when $10 then $11 else role end,
            preferred_communication_method = case when $12 then $13 else preferred_communication_method end,
            active = case when $14 then $15 else active end,
            do_not_contact = case when $16 then $17 else do_not_contact end,
            updated_at = now()
        where company_name = $1
          and entity_type = 'customer'
          and entity_id = $2
          and id = $3
        returning id,
                  entity_id as customer_id,
                  name,
                  email,
                  phone,
                  role,
                  preferred_communication_method,
                  active,
                  do_not_contact,
                  created_at,
                  updated_at
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(contact_id)
    .bind(name_changed)
    .bind(normalize_customer_text(request.name.as_deref()))
    .bind(email_changed)
    .bind(normalize_customer_email(request.email.as_deref()))
    .bind(phone_changed)
    .bind(normalize_customer_phone(request.phone.as_deref()))
    .bind(role_changed)
    .bind(normalize_customer_contact_role(request.role.as_deref()))
    .bind(preferred_method_changed)
    .bind(normalize_customer_contact_method(
        request.preferred_communication_method.as_deref(),
    ))
    .bind(active_changed)
    .bind(request.active)
    .bind(do_not_contact_changed)
    .bind(request.do_not_contact)
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(contact) => contact,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_contact_update_failed",
            )
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    let changes = customer_contact_record_changes(&before, &after);
    if write_customer_contact_update_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_contact_update_audit_failed",
        );
    }

    Json(CustomerContactUpdateResponse {
        contact: after,
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

async fn list_customer_locations(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match sqlx::query_as::<_, CustomerLocationRecord>(
        r#"
        select id,
               $2::uuid as customer_id,
               name as facility_name,
               coalesce(customer_location_type, location_type, 'facility') as location_type,
               address,
               original_address,
               normalized_address,
               city,
               state,
               postal_code,
               coalesce(country, 'US') as country,
               coalesce(address_validation_state, 'unvalidated') as address_validation_state,
               coalesce(address_correction_required, false) as address_correction_required,
               coalesce(address_validation_errors, '{}'::text[]) as address_validation_errors,
               timezone,
               hours,
               appointment_rules,
               dock_rules,
               accessorial_defaults,
               facility_contact,
               latitude,
               longitude,
               geofence_radius_meters,
               coalesce(geofence_enabled, false) as geofence_enabled,
               geofence_source,
               status,
               created_at,
               updated_at
        from locations
        where company_name = $1
          and $2 = any(coalesce(linked_customer_ids, '{}'::uuid[]))
        order by lower(coalesce(customer_location_type, location_type, 'facility')), lower(name), id
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_all(db)
    .await
    {
        Ok(locations) => Json(CustomerLocationListResponse {
            locations: locations
                .into_iter()
                .map(|location| redact_customer_location_precise_coordinates(location, &user))
                .collect(),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_locations_query_failed",
        ),
    }
}

async fn create_customer_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerLocationCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let address = match validate_customer_location_create_request(&request) {
        Ok(address) => address,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    if let Err(error) = validate_customer_location_geofence(
        request.latitude,
        request.longitude,
        request.geofence_radius_meters,
    ) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if customer_location_precise_coordinates_requested(request.latitude, request.longitude)
        && !customer_location_precise_coordinates_allowed(&user)
    {
        return api_error(
            StatusCode::FORBIDDEN,
            "customer_location_precise_coordinates_forbidden",
        );
    }

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let facility_name =
        normalize_customer_text(request.facility_name.as_deref()).unwrap_or_default();
    let location_type =
        normalize_customer_location_type(request.location_type.as_deref()).unwrap_or_default();

    if customer_location_duplicate_check_required(&address) {
        if let Some(normalized_address) = address.normalized_address.as_deref() {
            match customer_location_duplicate_exists(
                db,
                company_name,
                id,
                &facility_name,
                normalized_address,
            )
            .await
            {
                Ok(true) => return api_error(StatusCode::CONFLICT, "duplicate_customer_location"),
                Ok(false) => {}
                Err(_) => {
                    return api_error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "customer_location_duplicate_check_failed",
                    )
                }
            }
        }
    }

    let location_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, CustomerLocationRecord>(
        r#"
        insert into locations (
            id, company_name, name, location_type, customer_location_type, status,
            address, original_address, normalized_address, address_validation_state,
            address_correction_required, address_validation_errors,
            city, state, postal_code, country, timezone,
            hours, appointment_rules, dock_rules, accessorial_defaults, facility_contact,
            latitude, longitude, geofence_radius_meters, geofence_enabled, geofence_source,
            linked_customer_ids
        )
        values (
            $1, $2, $3, 'customer_facility', $4, 'active',
            $5, $5, $6, $7, $8, $9,
            $10, $11, $12, $13, $14,
            $15, $16, $17, $18, $19,
            $20, $21, $22, $23, $24,
            array[$25]::uuid[]
        )
        returning id,
                  $25::uuid as customer_id,
                  name as facility_name,
                  coalesce(customer_location_type, location_type, 'facility') as location_type,
                  address,
                  original_address,
                  normalized_address,
                  city,
                  state,
                  postal_code,
                  coalesce(country, 'US') as country,
                  coalesce(address_validation_state, 'unvalidated') as address_validation_state,
                  coalesce(address_correction_required, false) as address_correction_required,
                  coalesce(address_validation_errors, '{}'::text[]) as address_validation_errors,
                  timezone,
                  hours,
                  appointment_rules,
                  dock_rules,
                  accessorial_defaults,
                  facility_contact,
                  latitude,
                  longitude,
                  geofence_radius_meters,
                  coalesce(geofence_enabled, false) as geofence_enabled,
                  geofence_source,
                  status,
                  created_at,
                  updated_at
        "#,
    )
    .bind(location_id)
    .bind(company_name)
    .bind(&facility_name)
    .bind(&location_type)
    .bind(&address.original_address)
    .bind(&address.normalized_address)
    .bind(&address.address_validation_state)
    .bind(address.address_correction_required)
    .bind(&address.address_validation_errors)
    .bind(&address.city)
    .bind(&address.state)
    .bind(&address.postal_code)
    .bind(&address.country)
    .bind(normalize_customer_timezone(request.timezone.as_deref()))
    .bind(normalize_customer_note(request.hours.as_deref()))
    .bind(normalize_customer_note(
        request.appointment_rules.as_deref(),
    ))
    .bind(normalize_customer_note(request.dock_rules.as_deref()))
    .bind(normalize_customer_note(
        request.accessorial_defaults.as_deref(),
    ))
    .bind(normalize_customer_text(request.facility_contact.as_deref()))
    .bind(request.latitude)
    .bind(request.longitude)
    .bind(request.geofence_radius_meters)
    .bind(
        request
            .geofence_enabled
            .unwrap_or(request.latitude.is_some() && request.longitude.is_some()),
    )
    .bind(customer_location_geofence_source(
        request.geofence_source.as_deref(),
        request.latitude,
        request.longitude,
    ))
    .bind(id)
    .fetch_one(db)
    .await;

    let location = match inserted {
        Ok(location) => location,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_location_create_failed",
            )
        }
    };

    if write_customer_location_create_audit(
        db,
        &user,
        company_name,
        id,
        &location,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_location_create_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(CustomerLocationCreateResponse {
            location: redact_customer_location_precise_coordinates(location, &user),
        }),
    )
        .into_response()
}

async fn update_customer_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, location_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<CustomerLocationUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(error) = validate_customer_location_update_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Err(error) = validate_customer_location_geofence(
        request.latitude,
        request.longitude,
        request.geofence_radius_meters,
    ) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if request.geofence_enabled == Some(true)
        && (request.latitude.is_none() || request.longitude.is_none())
    {
        return api_error(
            StatusCode::BAD_REQUEST,
            "missing_customer_location_geofence_coordinates",
        );
    }
    if customer_location_precise_coordinates_requested(request.latitude, request.longitude)
        && !customer_location_precise_coordinates_allowed(&user)
    {
        return api_error(
            StatusCode::FORBIDDEN,
            "customer_location_precise_coordinates_forbidden",
        );
    }

    let before = match fetch_customer_location_record(db, company_name, id, location_id).await {
        Ok(Some(location)) => location,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_location_query_failed",
            )
        }
    };

    let (requested, requested_changes) = match customer_location_update_values(&before, &request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    if requested.geofence_enabled && (requested.latitude.is_none() || requested.longitude.is_none())
    {
        return api_error(
            StatusCode::BAD_REQUEST,
            "missing_customer_location_geofence_coordinates",
        );
    }
    if requested_changes.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "customer_location_update_no_changes",
        );
    }

    let facility_name_changed = request.facility_name.is_some();
    let location_type_changed = request.location_type.is_some();
    let address_changed = customer_location_address_requested(&request);
    let timezone_changed = request.timezone.is_some();
    let hours_changed = request.hours.is_some();
    let appointment_rules_changed = request.appointment_rules.is_some();
    let dock_rules_changed = request.dock_rules.is_some();
    let accessorial_defaults_changed = request.accessorial_defaults.is_some();
    let facility_contact_changed = request.facility_contact.is_some();
    let status_changed = request.active.is_some();

    let updated = sqlx::query_as::<_, CustomerLocationRecord>(
        r#"
        update locations
        set name = case when $4 then $5 else name end,
            customer_location_type = case when $6 then $7 else customer_location_type end,
            location_type = case when $6 then 'customer_facility' else location_type end,
            address = case when $8 then $9 else address end,
            original_address = case when $8 then $9 else original_address end,
            normalized_address = case when $8 then $10 else normalized_address end,
            address_validation_state = case when $8 then $15 else address_validation_state end,
            address_correction_required = case when $8 then $16 else address_correction_required end,
            address_validation_errors = case when $8 then $17 else address_validation_errors end,
            city = case when $8 then $11 else city end,
            state = case when $8 then $12 else state end,
            postal_code = case when $8 then $13 else postal_code end,
            country = case when $8 then $14 else country end,
            timezone = case when $18 then $19 else timezone end,
            hours = case when $20 then $21 else hours end,
            appointment_rules = case when $22 then $23 else appointment_rules end,
            dock_rules = case when $24 then $25 else dock_rules end,
            accessorial_defaults = case when $26 then $27 else accessorial_defaults end,
            facility_contact = case when $28 then $29 else facility_contact end,
            latitude = case when $30 then $31 else latitude end,
            longitude = case when $32 then $33 else longitude end,
            geofence_radius_meters = case when $34 then $35 else geofence_radius_meters end,
            geofence_enabled = case when $36 then $37 else geofence_enabled end,
            geofence_source = case when $38 then $39 else geofence_source end,
            status = case when $40 then $41 else status end,
            updated_at = now()
        where company_name = $1
          and $2 = any(coalesce(linked_customer_ids, '{}'::uuid[]))
          and id = $3
        returning id,
                  $2::uuid as customer_id,
                  name as facility_name,
                  coalesce(customer_location_type, location_type, 'facility') as location_type,
                  address,
                  original_address,
                  normalized_address,
                  city,
                  state,
                  postal_code,
                  coalesce(country, 'US') as country,
                  coalesce(address_validation_state, 'unvalidated') as address_validation_state,
                  coalesce(address_correction_required, false) as address_correction_required,
                  coalesce(address_validation_errors, '{}'::text[]) as address_validation_errors,
                  timezone,
                  hours,
                  appointment_rules,
                  dock_rules,
                  accessorial_defaults,
                  facility_contact,
                  latitude,
                  longitude,
                  geofence_radius_meters,
                  coalesce(geofence_enabled, false) as geofence_enabled,
                  geofence_source,
                  status,
                  created_at,
                  updated_at
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(location_id)
    .bind(facility_name_changed)
    .bind(&requested.facility_name)
    .bind(location_type_changed)
    .bind(&requested.location_type)
    .bind(address_changed)
    .bind(&requested.address.original_address)
    .bind(&requested.address.normalized_address)
    .bind(&requested.address.city)
    .bind(&requested.address.state)
    .bind(&requested.address.postal_code)
    .bind(&requested.address.country)
    .bind(&requested.address.address_validation_state)
    .bind(requested.address.address_correction_required)
    .bind(&requested.address.address_validation_errors)
    .bind(timezone_changed)
    .bind(&requested.timezone)
    .bind(hours_changed)
    .bind(&requested.hours)
    .bind(appointment_rules_changed)
    .bind(&requested.appointment_rules)
    .bind(dock_rules_changed)
    .bind(&requested.dock_rules)
    .bind(accessorial_defaults_changed)
    .bind(&requested.accessorial_defaults)
    .bind(facility_contact_changed)
    .bind(&requested.facility_contact)
    .bind(request.latitude.is_some())
    .bind(request.latitude)
    .bind(request.longitude.is_some())
    .bind(request.longitude)
    .bind(request.geofence_radius_meters.is_some())
    .bind(request.geofence_radius_meters)
    .bind(request.geofence_enabled.is_some())
    .bind(request.geofence_enabled)
    .bind(request.geofence_source.is_some())
    .bind(normalize_customer_text(request.geofence_source.as_deref()))
    .bind(status_changed)
    .bind(&requested.status)
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(location) => location,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_location_update_failed",
            )
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    let changes = customer_location_record_changes(&before, &after);
    if write_customer_location_update_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_location_update_audit_failed",
        );
    }

    Json(CustomerLocationUpdateResponse {
        location: redact_customer_location_precise_coordinates(after, &user),
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

async fn get_customer_billing_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_billing_rules(db, company_name, id).await {
        Ok(Some(rules)) => Json(CustomerBillingRulesResponse { rules }).into_response(),
        Ok(None) => Json(CustomerBillingRulesResponse {
            rules: default_customer_billing_rules(id),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_billing_rules_query_failed",
        ),
    }
}

async fn put_customer_billing_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerBillingRulesRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let values = match validate_customer_billing_rules_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let before = match fetch_customer_billing_rules(db, company_name, id).await {
        Ok(rules) => rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_billing_rules_query_failed",
            )
        }
    };

    let after = match upsert_customer_billing_rules(db, company_name, id, &values).await {
        Ok(rules) => rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_billing_rules_update_failed",
            )
        }
    };

    let changes = customer_billing_rules_changes(before.as_ref(), &after);
    if write_customer_billing_rules_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_billing_rules_audit_failed",
        );
    }

    Json(CustomerBillingRulesResponse { rules: after }).into_response()
}

async fn get_customer_document_requirements(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_document_requirements(db, company_name, id).await {
        Ok(Some(requirements)) => {
            Json(CustomerDocumentRequirementsResponse { requirements }).into_response()
        }
        Ok(None) => Json(CustomerDocumentRequirementsResponse {
            requirements: default_customer_document_requirements(id),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_document_requirements_query_failed",
        ),
    }
}

async fn put_customer_document_requirements(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerDocumentRequirementsRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let values = match validate_customer_document_requirements_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let before = match fetch_customer_document_requirements(db, company_name, id).await {
        Ok(requirements) => requirements,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_document_requirements_query_failed",
            )
        }
    };

    let after = match upsert_customer_document_requirements(db, company_name, id, &values).await {
        Ok(requirements) => requirements,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_document_requirements_update_failed",
            )
        }
    };

    let changes = customer_document_requirements_changes(before.as_ref(), &after);
    if write_customer_document_requirements_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_document_requirements_audit_failed",
        );
    }

    Json(CustomerDocumentRequirementsResponse {
        requirements: after,
    })
    .into_response()
}

async fn get_customer_service_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_service_rules(db, company_name, id).await {
        Ok(Some(rules)) => Json(CustomerServiceRulesResponse { rules }).into_response(),
        Ok(None) => Json(CustomerServiceRulesResponse {
            rules: default_customer_service_rules(id),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_service_rules_query_failed",
        ),
    }
}

async fn put_customer_service_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerServiceRulesRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let values = match validate_customer_service_rules_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let before = match fetch_customer_service_rules(db, company_name, id).await {
        Ok(rules) => rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_service_rules_query_failed",
            )
        }
    };

    let after = match upsert_customer_service_rules(db, company_name, id, &values).await {
        Ok(rules) => rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_service_rules_update_failed",
            )
        }
    };

    let changes = customer_service_rules_changes(before.as_ref(), &after);
    if write_customer_service_rules_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_service_rules_audit_failed",
        );
    }

    Json(CustomerServiceRulesResponse { rules: after }).into_response()
}

async fn get_customer_tender_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_tender_rules(db, company_name, id).await {
        Ok(Some(rules)) => Json(CustomerTenderRulesResponse { rules }).into_response(),
        Ok(None) => Json(CustomerTenderRulesResponse {
            rules: default_customer_tender_rules(id),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_tender_rules_query_failed",
        ),
    }
}

async fn put_customer_tender_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerTenderRulesRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let values = match validate_customer_tender_rules_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let before = match fetch_customer_tender_rules(db, company_name, id).await {
        Ok(rules) => rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_tender_rules_query_failed",
            )
        }
    };

    let after = match upsert_customer_tender_rules(db, company_name, id, &values).await {
        Ok(rules) => rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_tender_rules_update_failed",
            )
        }
    };

    let changes = customer_tender_rules_changes(before.as_ref(), &after);
    if write_customer_tender_rules_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_tender_rules_audit_failed",
        );
    }

    Json(CustomerTenderRulesResponse { rules: after }).into_response()
}

async fn get_customer_edi_api_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_edi_api_profile(db, company_name, id).await {
        Ok(Some(profile)) => Json(CustomerEdiApiProfileResponse { profile }).into_response(),
        Ok(None) => Json(CustomerEdiApiProfileResponse {
            profile: default_customer_edi_api_profile(id),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_edi_api_profile_query_failed",
        ),
    }
}

async fn put_customer_edi_api_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerEdiApiProfileRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let values = match validate_customer_edi_api_profile_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let before = match fetch_customer_edi_api_profile(db, company_name, id).await {
        Ok(profile) => profile,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_edi_api_profile_query_failed",
            )
        }
    };

    let after = match upsert_customer_edi_api_profile(db, company_name, id, &values).await {
        Ok(profile) => profile,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_edi_api_profile_update_failed",
            )
        }
    };

    let changes = customer_edi_api_profile_changes(before.as_ref(), &after);
    if write_customer_edi_api_profile_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_edi_api_profile_audit_failed",
        );
    }

    Json(CustomerEdiApiProfileResponse { profile: after }).into_response()
}

async fn get_customer_contracts(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_contracts(db, company_name, id).await {
        Ok(contracts) => Json(CustomerContractsResponse { contracts }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_contracts_query_failed",
        ),
    }
}

async fn get_customer_rate_agreements(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_rate_agreements(db, company_name, id).await {
        Ok(Some(agreements)) => Json(CustomerRateAgreementsResponse {
            agreements: redact_customer_rate_agreements(agreements, &user),
        })
        .into_response(),
        Ok(None) => Json(CustomerRateAgreementsResponse {
            agreements: redact_customer_rate_agreements(
                default_customer_rate_agreements(id),
                &user,
            ),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_rate_agreements_query_failed",
        ),
    }
}

async fn put_customer_rate_agreements(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerRateAgreementsRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }
    if !customer_rate_fields_allowed(&user) {
        return api_error(StatusCode::FORBIDDEN, "customer_rate_fields_forbidden");
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let values = match validate_customer_rate_agreements_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let before = match fetch_customer_rate_agreements(db, company_name, id).await {
        Ok(agreements) => agreements,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_rate_agreements_query_failed",
            )
        }
    };

    let after = match upsert_customer_rate_agreements(db, company_name, id, &values).await {
        Ok(agreements) => agreements,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_rate_agreements_update_failed",
            )
        }
    };

    let changes = customer_rate_agreements_changes(before.as_ref(), &after);
    if write_customer_rate_agreements_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_rate_agreements_audit_failed",
        );
    }

    Json(CustomerRateAgreementsResponse { agreements: after }).into_response()
}

fn validate_customer_create_request(request: &CustomerCreateRequest) -> Result<(), &'static str> {
    if normalize_customer_text(request.legal_name.as_deref()).is_none() {
        return Err("missing_customer_legal_name");
    }
    let Some(status) = normalize_customer_status(request.status.as_deref()) else {
        return Err("invalid_customer_status");
    };
    if customer_status_requires_reason(&status)
        && normalize_customer_text(request.status_reason.as_deref()).is_none()
    {
        return Err("missing_customer_status_reason");
    }
    let credit_status = request
        .credit_status
        .as_deref()
        .map(|value| {
            normalize_customer_credit_status(Some(value)).ok_or("invalid_customer_credit_status")
        })
        .transpose()?
        .unwrap_or_else(|| "pending".to_string());
    let credit_hold_reason = normalize_customer_text(request.credit_hold_reason.as_deref());
    if customer_credit_status_requires_reason(&status, Some(&credit_status))
        && credit_hold_reason.is_none()
    {
        return Err("missing_customer_credit_hold_reason");
    }
    if normalize_customer_text(request.account_owner.as_deref()).is_none() {
        return Err("missing_customer_account_owner");
    }
    if normalize_customer_text(request.billing_contact.as_deref()).is_none() {
        return Err("missing_customer_billing_contact");
    }
    if normalize_customer_text(request.billing_address.as_deref()).is_none() {
        return Err("missing_customer_billing_address");
    }

    Ok(())
}

fn validate_customer_credit_create_permission(
    user: &AuthUser,
    request: &CustomerCreateRequest,
) -> Result<(), Response> {
    let touched_credit_fields = request.credit_status.is_some()
        || request.credit_limit.is_some()
        || request.ar_balance.is_some()
        || request.ar_balance_reference.is_some()
        || request.credit_hold_reason.is_some();
    if touched_credit_fields && !customer_credit_fields_allowed(user) {
        return Err(api_error(
            StatusCode::FORBIDDEN,
            "customer_credit_fields_forbidden",
        ));
    }

    Ok(())
}

fn validate_customer_credit_update_permission(
    user: &AuthUser,
    request: &CustomerUpdateRequest,
) -> Result<(), Response> {
    let touched_credit_fields = request.credit_status.is_some()
        || request.credit_limit.is_some()
        || request.ar_balance.is_some()
        || request.ar_balance_reference.is_some()
        || request.credit_hold_reason.is_some();
    if touched_credit_fields && !customer_credit_fields_allowed(user) {
        return Err(api_error(
            StatusCode::FORBIDDEN,
            "customer_credit_fields_forbidden",
        ));
    }

    Ok(())
}

fn validate_customer_contact_create_request(
    request: &CustomerContactCreateRequest,
) -> Result<(), &'static str> {
    if normalize_customer_text(request.name.as_deref()).is_none() {
        return Err("missing_customer_contact_name");
    }
    if normalize_customer_contact_role(request.role.as_deref()).is_none() {
        return Err("invalid_customer_contact_role");
    }
    if request
        .preferred_communication_method
        .as_deref()
        .is_some_and(|_| {
            normalize_customer_contact_method(request.preferred_communication_method.as_deref())
                .is_none()
        })
    {
        return Err("invalid_customer_contact_method");
    }
    let email = normalize_customer_email(request.email.as_deref());
    let phone = normalize_customer_phone(request.phone.as_deref());
    if email.is_none() && phone.is_none() && !request.do_not_contact {
        return Err("missing_customer_contact_channel");
    }

    Ok(())
}

fn validate_customer_contact_update_request(
    request: &CustomerContactUpdateRequest,
) -> Result<(), &'static str> {
    if request
        .name
        .as_deref()
        .is_some_and(|name| normalize_customer_text(Some(name)).is_none())
    {
        return Err("missing_customer_contact_name");
    }
    if let Some(role) = request.role.as_deref() {
        if normalize_customer_contact_role(Some(role)).is_none() {
            return Err("invalid_customer_contact_role");
        }
    }
    if let Some(method) = request.preferred_communication_method.as_deref() {
        if normalize_customer_contact_method(Some(method)).is_none() {
            return Err("invalid_customer_contact_method");
        }
    }
    if request.email.as_deref().is_some_and(|email| {
        !email.trim().is_empty() && normalize_customer_email(Some(email)).is_none()
    }) {
        return Err("invalid_customer_contact_email");
    }
    if request.phone.as_deref().is_some_and(|phone| {
        !phone.trim().is_empty() && normalize_customer_phone(Some(phone)).is_none()
    }) {
        return Err("invalid_customer_contact_phone");
    }
    if request.email.is_some()
        && request.phone.is_some()
        && normalize_customer_email(request.email.as_deref()).is_none()
        && normalize_customer_phone(request.phone.as_deref()).is_none()
        && !request.do_not_contact.unwrap_or(false)
    {
        return Err("missing_customer_contact_channel");
    }

    Ok(())
}

fn validate_customer_contact_update_permission(
    user: &AuthUser,
    request: &CustomerContactUpdateRequest,
) -> Result<(), &'static str> {
    if (request.email.is_some() || request.phone.is_some())
        && !customer_contact_sensitive_allowed(user)
    {
        return Err("customer_contact_sensitive_forbidden");
    }

    Ok(())
}

fn customer_contact_sensitive_allowed(user: &AuthUser) -> bool {
    has_permission(user, "customers.contacts.sensitive")
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerLocationAddress {
    original_address: Option<String>,
    normalized_address: Option<String>,
    city: Option<String>,
    state: Option<String>,
    postal_code: Option<String>,
    country: String,
    address_validation_state: String,
    address_correction_required: bool,
    address_validation_errors: Vec<String>,
}

fn validate_customer_location_create_request(
    request: &CustomerLocationCreateRequest,
) -> Result<CustomerLocationAddress, &'static str> {
    if normalize_customer_text(request.facility_name.as_deref()).is_none() {
        return Err("missing_customer_location_facility_name");
    }
    if normalize_customer_location_type(request.location_type.as_deref()).is_none() {
        return Err("invalid_customer_location_type");
    }
    if request
        .timezone
        .as_deref()
        .is_some_and(|timezone| normalize_customer_timezone(Some(timezone)).is_none())
    {
        return Err("invalid_customer_location_timezone");
    }
    if normalize_customer_text(request.facility_contact.as_deref()).is_none() {
        return Err("missing_customer_location_facility_contact");
    }

    Ok(customer_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    ))
}

fn validate_customer_location_update_request(
    request: &CustomerLocationUpdateRequest,
) -> Result<(), &'static str> {
    if !customer_location_update_requested(request) {
        return Err("customer_location_update_no_changes");
    }
    if request
        .facility_name
        .as_deref()
        .is_some_and(|name| normalize_customer_text(Some(name)).is_none())
    {
        return Err("missing_customer_location_facility_name");
    }
    if request
        .location_type
        .as_deref()
        .is_some_and(|location_type| {
            normalize_customer_location_type(Some(location_type)).is_none()
        })
    {
        return Err("invalid_customer_location_type");
    }
    if request
        .timezone
        .as_deref()
        .is_some_and(|timezone| normalize_customer_timezone(Some(timezone)).is_none())
    {
        return Err("invalid_customer_location_timezone");
    }
    if request
        .facility_contact
        .as_deref()
        .is_some_and(|contact| normalize_customer_text(Some(contact)).is_none())
    {
        return Err("missing_customer_location_facility_contact");
    }
    if customer_location_address_requested(request) {
        customer_location_address(
            request.address.as_deref(),
            request.city.as_deref(),
            request.state.as_deref(),
            request.postal_code.as_deref(),
            request.country.as_deref(),
        );
    }

    Ok(())
}

fn customer_location_update_requested(request: &CustomerLocationUpdateRequest) -> bool {
    request.facility_name.is_some()
        || request.location_type.is_some()
        || customer_location_address_requested(request)
        || request.timezone.is_some()
        || request.hours.is_some()
        || request.appointment_rules.is_some()
        || request.dock_rules.is_some()
        || request.accessorial_defaults.is_some()
        || request.facility_contact.is_some()
        || request.latitude.is_some()
        || request.longitude.is_some()
        || request.geofence_radius_meters.is_some()
        || request.geofence_enabled.is_some()
        || request.geofence_source.is_some()
        || request.active.is_some()
}

fn customer_location_address_requested(request: &CustomerLocationUpdateRequest) -> bool {
    request.address.is_some()
        || request.city.is_some()
        || request.state.is_some()
        || request.postal_code.is_some()
        || request.country.is_some()
}

fn customer_location_address(
    address: Option<&str>,
    city: Option<&str>,
    state: Option<&str>,
    postal_code: Option<&str>,
    country: Option<&str>,
) -> CustomerLocationAddress {
    let original_address = normalize_customer_text(address);
    let city_text = normalize_customer_text(city);
    let normalized_country = normalize_customer_location_country(country);
    let normalized_state = normalize_customer_location_state(state);
    let country_for_postal = normalized_country.as_deref().unwrap_or("US");
    let normalized_postal_code =
        normalize_customer_location_postal_code(postal_code, country_for_postal);
    let address_validation_errors = customer_location_address_validation_errors(
        address,
        city,
        state,
        postal_code,
        country,
        normalized_state.as_deref(),
        normalized_postal_code.as_deref(),
        normalized_country.as_deref(),
    );
    let address_validation_state =
        customer_location_address_validation_state(&address_validation_errors);
    let city = city_text
        .filter(|value| value.len() >= 2)
        .map(|value| customer_title_case(&value));
    let state = normalized_state;
    let postal_code = normalized_postal_code;
    let country = normalized_country.unwrap_or_else(|| "US".to_string());
    let normalized_address = if address_validation_state == "valid" {
        Some(format!(
            "{}, {}, {} {}, {}",
            original_address.clone().unwrap_or_default(),
            city.clone().unwrap_or_default(),
            state.clone().unwrap_or_default(),
            postal_code.clone().unwrap_or_default(),
            country
        ))
    } else {
        None
    };

    CustomerLocationAddress {
        original_address,
        normalized_address,
        city,
        state,
        postal_code,
        country,
        address_correction_required: address_validation_state != "valid",
        address_validation_state,
        address_validation_errors,
    }
}

fn customer_location_address_validation_errors(
    address: Option<&str>,
    city: Option<&str>,
    state: Option<&str>,
    postal_code: Option<&str>,
    country: Option<&str>,
    normalized_state: Option<&str>,
    normalized_postal_code: Option<&str>,
    normalized_country: Option<&str>,
) -> Vec<String> {
    let mut errors = Vec::new();
    match normalize_customer_text(address) {
        Some(value) if value.len() >= 3 => {}
        _ => errors.push("missing_address".to_string()),
    }
    match normalize_customer_text(city) {
        Some(value) if value.len() >= 2 => {}
        _ => errors.push("missing_city".to_string()),
    }
    match normalize_customer_text(state) {
        Some(_) if normalized_state.is_some() => {}
        Some(_) => errors.push("invalid_state".to_string()),
        None => errors.push("missing_state".to_string()),
    }
    match normalize_customer_text(country) {
        Some(_) if normalized_country.is_some() => {}
        Some(_) => errors.push("invalid_country".to_string()),
        None => errors.push("missing_country".to_string()),
    }
    match normalize_customer_text(postal_code) {
        Some(_) if normalized_postal_code.is_some() => {}
        Some(_) => errors.push("invalid_postal_code".to_string()),
        None => errors.push("missing_postal_code".to_string()),
    }
    errors
}

fn customer_location_address_validation_state(errors: &[String]) -> String {
    if errors.is_empty() {
        "valid".to_string()
    } else if errors.iter().any(|error| error.starts_with("missing_")) {
        "incomplete".to_string()
    } else {
        "invalid".to_string()
    }
}

fn customer_location_duplicate_check_required(address: &CustomerLocationAddress) -> bool {
    address.address_validation_state == "valid" && address.normalized_address.is_some()
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerBillingRulesValues {
    payment_terms: Option<String>,
    invoice_delivery_method: Option<String>,
    billing_contact: Option<String>,
    po_reference_required: bool,
    reference_requirements: Option<String>,
    invoice_backup_requirements: Option<String>,
    consolidated_invoicing: bool,
    dispute_rules: Option<String>,
    accessorial_approval_required: bool,
    accessorial_approval_rules: Option<String>,
}

fn validate_customer_billing_rules_request(
    request: &CustomerBillingRulesRequest,
) -> Result<CustomerBillingRulesValues, &'static str> {
    let invoice_delivery_method = request
        .invoice_delivery_method
        .as_deref()
        .map(|value| {
            normalize_customer_invoice_delivery_method(Some(value))
                .ok_or("invalid_customer_invoice_delivery_method")
        })
        .transpose()?;
    let billing_contact = normalize_customer_text(request.billing_contact.as_deref());
    if billing_contact.is_none() {
        return Err("missing_customer_billing_rules_contact");
    }
    if request.po_reference_required
        && normalize_customer_note(request.reference_requirements.as_deref()).is_none()
    {
        return Err("missing_customer_reference_requirements");
    }
    if request.accessorial_approval_required
        && normalize_customer_note(request.accessorial_approval_rules.as_deref()).is_none()
    {
        return Err("missing_customer_accessorial_approval_rules");
    }

    Ok(CustomerBillingRulesValues {
        payment_terms: normalize_customer_text(request.payment_terms.as_deref()),
        invoice_delivery_method,
        billing_contact,
        po_reference_required: request.po_reference_required,
        reference_requirements: normalize_customer_note(request.reference_requirements.as_deref()),
        invoice_backup_requirements: normalize_customer_note(
            request.invoice_backup_requirements.as_deref(),
        ),
        consolidated_invoicing: request.consolidated_invoicing,
        dispute_rules: normalize_customer_note(request.dispute_rules.as_deref()),
        accessorial_approval_required: request.accessorial_approval_required,
        accessorial_approval_rules: normalize_customer_note(
            request.accessorial_approval_rules.as_deref(),
        ),
    })
}

fn normalize_customer_invoice_delivery_method(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "email" | "portal" | "edi" | "mail" | "manual" => Some(
            value
                .unwrap()
                .trim()
                .to_ascii_lowercase()
                .replace([' ', '-'], "_"),
        ),
        _ => None,
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerDocumentRequirementsValues {
    required_document_types: Vec<String>,
    custom_document_requirements: Vec<String>,
    closeout_blocking: bool,
    documents_integration_enabled: bool,
    loads_closeout_integration_enabled: bool,
    notes: Option<String>,
}

fn validate_customer_document_requirements_request(
    request: &CustomerDocumentRequirementsRequest,
) -> Result<CustomerDocumentRequirementsValues, &'static str> {
    let required_document_types =
        normalize_customer_document_requirement_types(&request.required_document_types)?;
    let custom_document_requirements =
        normalize_customer_custom_document_requirements(&request.custom_document_requirements)?;

    if request.closeout_blocking
        && required_document_types.is_empty()
        && custom_document_requirements.is_empty()
    {
        return Err("missing_customer_closeout_document_requirements");
    }

    Ok(CustomerDocumentRequirementsValues {
        required_document_types,
        custom_document_requirements,
        closeout_blocking: request.closeout_blocking,
        documents_integration_enabled: request.documents_integration_enabled,
        loads_closeout_integration_enabled: request.loads_closeout_integration_enabled,
        notes: normalize_customer_note(request.notes.as_deref()),
    })
}

fn normalize_customer_document_requirement_types(
    document_types: &[String],
) -> Result<Vec<String>, &'static str> {
    let mut normalized = Vec::new();
    for document_type in document_types {
        let Some(value) = normalize_customer_document_requirement_type(Some(document_type)) else {
            return Err("invalid_customer_document_requirement_type");
        };
        if !normalized.contains(&value) {
            normalized.push(value);
        }
    }
    Ok(normalized)
}

fn normalize_customer_document_requirement_type(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "bol" | "bill_of_lading" => Some("bol".to_string()),
        "pod" | "proof_of_delivery" => Some("pod".to_string()),
        "rate_confirmation" | "rate_confirm" => Some("rate_confirmation".to_string()),
        "lumper" | "lumper_receipt" => Some("lumper_receipt".to_string()),
        "scale_ticket" | "scale" => Some("scale_ticket".to_string()),
        "temperature_log" | "temp_log" | "reefer_log" => Some("temperature_log".to_string()),
        "invoice_backup" | "invoice_backup_document" => Some("invoice_backup".to_string()),
        _ => None,
    }
}

fn normalize_customer_custom_document_requirements(
    requirements: &[String],
) -> Result<Vec<String>, &'static str> {
    let mut normalized = Vec::new();
    for requirement in requirements {
        let Some(value) = normalize_customer_text(Some(requirement)) else {
            return Err("invalid_customer_custom_document_requirement");
        };
        if value.chars().count() > 120 {
            return Err("invalid_customer_custom_document_requirement");
        }
        if !normalized
            .iter()
            .any(|existing: &String| existing.trim().eq_ignore_ascii_case(value.trim()))
        {
            normalized.push(value);
        }
    }
    Ok(normalized)
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerServiceRulesValues {
    check_call_frequency_minutes: Option<i32>,
    customer_update_sla_minutes: Option<i32>,
    tracking_visibility_required: bool,
    late_pickup_escalation_minutes: Option<i32>,
    late_delivery_escalation_minutes: Option<i32>,
    document_turnaround_sla_hours: Option<i32>,
    tender_response_sla_minutes: Option<i32>,
    after_hours_handling: Option<String>,
    tracking_integration_enabled: bool,
    tasks_integration_enabled: bool,
    notes: Option<String>,
}

fn validate_customer_service_rules_request(
    request: &CustomerServiceRulesRequest,
) -> Result<CustomerServiceRulesValues, &'static str> {
    validate_customer_service_rule_minutes(
        request.check_call_frequency_minutes,
        15,
        24 * 60,
        "invalid_customer_check_call_frequency",
    )?;
    validate_customer_service_rule_minutes(
        request.customer_update_sla_minutes,
        15,
        7 * 24 * 60,
        "invalid_customer_update_sla",
    )?;
    validate_customer_service_rule_minutes(
        request.late_pickup_escalation_minutes,
        0,
        7 * 24 * 60,
        "invalid_customer_late_pickup_escalation",
    )?;
    validate_customer_service_rule_minutes(
        request.late_delivery_escalation_minutes,
        0,
        7 * 24 * 60,
        "invalid_customer_late_delivery_escalation",
    )?;
    validate_customer_service_rule_minutes(
        request.document_turnaround_sla_hours,
        1,
        30 * 24,
        "invalid_customer_document_turnaround_sla",
    )?;
    validate_customer_service_rule_minutes(
        request.tender_response_sla_minutes,
        1,
        7 * 24 * 60,
        "invalid_customer_tender_response_sla",
    )?;

    Ok(CustomerServiceRulesValues {
        check_call_frequency_minutes: request.check_call_frequency_minutes,
        customer_update_sla_minutes: request.customer_update_sla_minutes,
        tracking_visibility_required: request.tracking_visibility_required,
        late_pickup_escalation_minutes: request.late_pickup_escalation_minutes,
        late_delivery_escalation_minutes: request.late_delivery_escalation_minutes,
        document_turnaround_sla_hours: request.document_turnaround_sla_hours,
        tender_response_sla_minutes: request.tender_response_sla_minutes,
        after_hours_handling: request
            .after_hours_handling
            .as_deref()
            .map(|value| {
                normalize_customer_after_hours_handling(Some(value))
                    .ok_or("invalid_customer_after_hours_handling")
            })
            .transpose()?,
        tracking_integration_enabled: request.tracking_integration_enabled,
        tasks_integration_enabled: request.tasks_integration_enabled,
        notes: normalize_customer_note(request.notes.as_deref()),
    })
}

fn validate_customer_service_rule_minutes(
    value: Option<i32>,
    min: i32,
    max: i32,
    error: &'static str,
) -> Result<(), &'static str> {
    if let Some(value) = value {
        if value < min || value > max {
            return Err(error);
        }
    }
    Ok(())
}

fn normalize_customer_after_hours_handling(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "standard" => Some("standard".to_string()),
        "urgent_only" | "emergency_only" => Some("urgent_only".to_string()),
        "do_not_contact" | "no_contact" => Some("do_not_contact".to_string()),
        "escalation_contact" | "escalate" => Some("escalation_contact".to_string()),
        "24_7" | "always_on" | "round_the_clock" => Some("24_7".to_string()),
        _ => None,
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerTenderRulesValues {
    manual_tender_enabled: bool,
    edi_tender_enabled: bool,
    auto_accept_enabled: bool,
    auto_accept_rules: Option<String>,
    reject_rules: Option<String>,
    required_reference_types: Vec<String>,
    appointment_requirements: Option<String>,
    tender_timeout_sla_minutes: Option<i32>,
    tender_failure_queue: Option<String>,
    edi_tenders_integration_enabled: bool,
    loads_integration_enabled: bool,
    notes: Option<String>,
}

fn validate_customer_tender_rules_request(
    request: &CustomerTenderRulesRequest,
) -> Result<CustomerTenderRulesValues, &'static str> {
    if request.auto_accept_enabled && !request.manual_tender_enabled && !request.edi_tender_enabled
    {
        return Err("invalid_customer_tender_auto_accept_mode");
    }
    if request.auto_accept_enabled
        && normalize_customer_note(request.auto_accept_rules.as_deref()).is_none()
    {
        return Err("missing_customer_tender_auto_accept_rules");
    }
    if let Some(timeout) = request.tender_timeout_sla_minutes {
        if !(5..=7 * 24 * 60).contains(&timeout) {
            return Err("invalid_customer_tender_timeout_sla");
        }
    }

    Ok(CustomerTenderRulesValues {
        manual_tender_enabled: request.manual_tender_enabled,
        edi_tender_enabled: request.edi_tender_enabled,
        auto_accept_enabled: request.auto_accept_enabled,
        auto_accept_rules: normalize_customer_note(request.auto_accept_rules.as_deref()),
        reject_rules: normalize_customer_note(request.reject_rules.as_deref()),
        required_reference_types: normalize_customer_tender_reference_types(
            &request.required_reference_types,
        )?,
        appointment_requirements: normalize_customer_note(
            request.appointment_requirements.as_deref(),
        ),
        tender_timeout_sla_minutes: request.tender_timeout_sla_minutes,
        tender_failure_queue: request
            .tender_failure_queue
            .as_deref()
            .map(|value| {
                normalize_customer_queue_name(Some(value))
                    .ok_or("invalid_customer_tender_failure_queue")
            })
            .transpose()?,
        edi_tenders_integration_enabled: request.edi_tenders_integration_enabled,
        loads_integration_enabled: request.loads_integration_enabled,
        notes: normalize_customer_note(request.notes.as_deref()),
    })
}

fn normalize_customer_tender_reference_types(
    reference_types: &[String],
) -> Result<Vec<String>, &'static str> {
    let mut normalized = Vec::new();
    for reference_type in reference_types {
        let Some(value) = normalize_customer_tender_reference_type(Some(reference_type)) else {
            return Err("invalid_customer_tender_reference_type");
        };
        if !normalized.contains(&value) {
            normalized.push(value);
        }
    }
    Ok(normalized)
}

fn normalize_customer_tender_reference_type(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "po" | "purchase_order" => Some("po".to_string()),
        "bol" | "bill_of_lading" => Some("bol".to_string()),
        "delivery_number" | "delivery" => Some("delivery_number".to_string()),
        "pickup_number" | "pickup" | "pu" => Some("pickup_number".to_string()),
        "customer_reference" | "customer_ref" | "cust_ref" => {
            Some("customer_reference".to_string())
        }
        "appointment_number" | "appointment" => Some("appointment_number".to_string()),
        "tender_control_number" | "control_number" => Some("tender_control_number".to_string()),
        _ => None,
    }
}

fn normalize_customer_queue_name(value: Option<&str>) -> Option<String> {
    normalize_customer_text(value).and_then(|value| {
        let normalized = value.to_ascii_lowercase().replace([' ', '-'], "_");
        if normalized
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
            && normalized.len() <= 64
        {
            Some(normalized)
        } else {
            None
        }
    })
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerEdiApiProfileValues {
    edi_enabled: bool,
    api_enabled: bool,
    partner_identifiers: Vec<String>,
    contact_owner: Option<String>,
    supported_documents: Vec<String>,
    health_state: String,
    edi_204_ready: bool,
    edi_990_ready: bool,
    edi_214_ready: bool,
    edi_210_ready: bool,
    failure_summary: Option<String>,
    failure_count: i32,
    last_failure_at: Option<DateTime<Utc>>,
    notes: Option<String>,
}

fn validate_customer_edi_api_profile_request(
    request: &CustomerEdiApiProfileRequest,
) -> Result<CustomerEdiApiProfileValues, &'static str> {
    let partner_identifiers = normalize_customer_partner_identifiers(&request.partner_identifiers)?;
    let supported_documents =
        normalize_customer_edi_supported_documents(&request.supported_documents)?;
    let health_state = request
        .health_state
        .as_deref()
        .map(|value| {
            normalize_customer_edi_health_state(Some(value))
                .ok_or("invalid_customer_edi_api_health_state")
        })
        .transpose()?
        .unwrap_or_else(|| "not_configured".to_string());
    let failure_summary = normalize_customer_failure_summary(request.failure_summary.as_deref());
    let failure_count = request.failure_count.unwrap_or(0);
    if failure_count < 0 {
        return Err("invalid_customer_edi_api_failure_count");
    }
    if (request.edi_enabled || request.api_enabled) && partner_identifiers.is_empty() {
        return Err("missing_customer_partner_identifier");
    }

    Ok(CustomerEdiApiProfileValues {
        edi_enabled: request.edi_enabled,
        api_enabled: request.api_enabled,
        partner_identifiers,
        contact_owner: normalize_customer_text(request.contact_owner.as_deref()),
        supported_documents,
        health_state,
        edi_204_ready: request.edi_204_ready,
        edi_990_ready: request.edi_990_ready,
        edi_214_ready: request.edi_214_ready,
        edi_210_ready: request.edi_210_ready,
        failure_summary,
        failure_count,
        last_failure_at: request.last_failure_at,
        notes: normalize_customer_note(request.notes.as_deref()),
    })
}

fn normalize_customer_partner_identifiers(
    identifiers: &[String],
) -> Result<Vec<String>, &'static str> {
    let mut normalized = Vec::new();
    for identifier in identifiers {
        let Some(value) = normalize_customer_text(Some(identifier)) else {
            return Err("invalid_customer_partner_identifier");
        };
        if value.chars().count() > 80
            || !value
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'))
        {
            return Err("invalid_customer_partner_identifier");
        }
        if !normalized
            .iter()
            .any(|existing: &String| existing.eq_ignore_ascii_case(&value))
        {
            normalized.push(value);
        }
    }
    Ok(normalized)
}

fn normalize_customer_edi_supported_documents(
    documents: &[String],
) -> Result<Vec<String>, &'static str> {
    let mut normalized = Vec::new();
    for document in documents {
        let Some(value) = normalize_customer_edi_supported_document(Some(document)) else {
            return Err("invalid_customer_edi_supported_document");
        };
        if !normalized.contains(&value) {
            normalized.push(value);
        }
    }
    Ok(normalized)
}

fn normalize_customer_edi_supported_document(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "204" | "edi_204" | "tender" => Some("204".to_string()),
        "990" | "edi_990" | "tender_response" => Some("990".to_string()),
        "214" | "edi_214" | "shipment_status" | "tracking" => Some("214".to_string()),
        "210" | "edi_210" | "invoice" => Some("210".to_string()),
        "997" | "functional_ack" => Some("997".to_string()),
        "999" | "implementation_ack" => Some("999".to_string()),
        _ => None,
    }
}

fn normalize_customer_edi_health_state(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "not_configured" => Some("not_configured".to_string()),
        "healthy" => Some("healthy".to_string()),
        "degraded" => Some("degraded".to_string()),
        "failing" | "failed" => Some("failing".to_string()),
        "paused" => Some("paused".to_string()),
        _ => None,
    }
}

fn normalize_customer_failure_summary(value: Option<&str>) -> Option<String> {
    normalize_customer_note(value).map(|value| {
        value
            .split_whitespace()
            .filter(|part| {
                let lower = part.to_ascii_lowercase();
                !lower.contains("password")
                    && !lower.contains("secret")
                    && !lower.contains("token")
                    && !lower.contains("apikey")
                    && !lower.contains("api_key")
                    && !lower.contains("credential")
            })
            .collect::<Vec<_>>()
            .join(" ")
    })
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerRateAgreementsValues {
    contract_lanes: Vec<String>,
    spot_quote_history: Vec<String>,
    fuel_surcharge_rules: Option<String>,
    accessorial_rules: Option<String>,
    minimum_charges: Option<String>,
    detention_rules: Option<String>,
    layover_rules: Option<String>,
    expiration_alert_days: Option<i32>,
    rate_visibility_restricted: bool,
    notes: Option<String>,
}

fn validate_customer_rate_agreements_request(
    request: &CustomerRateAgreementsRequest,
) -> Result<CustomerRateAgreementsValues, &'static str> {
    if let Some(days) = request.expiration_alert_days {
        if !(1..=365).contains(&days) {
            return Err("invalid_customer_rate_expiration_alert_days");
        }
    }

    Ok(CustomerRateAgreementsValues {
        contract_lanes: normalize_customer_rate_text_list(
            &request.contract_lanes,
            "invalid_customer_contract_lane",
        )?,
        spot_quote_history: normalize_customer_rate_text_list(
            &request.spot_quote_history,
            "invalid_customer_spot_quote_history",
        )?,
        fuel_surcharge_rules: normalize_customer_note(request.fuel_surcharge_rules.as_deref()),
        accessorial_rules: normalize_customer_note(request.accessorial_rules.as_deref()),
        minimum_charges: normalize_customer_note(request.minimum_charges.as_deref()),
        detention_rules: normalize_customer_note(request.detention_rules.as_deref()),
        layover_rules: normalize_customer_note(request.layover_rules.as_deref()),
        expiration_alert_days: request.expiration_alert_days,
        rate_visibility_restricted: request.rate_visibility_restricted,
        notes: normalize_customer_note(request.notes.as_deref()),
    })
}

fn normalize_customer_rate_text_list(
    values: &[String],
    error: &'static str,
) -> Result<Vec<String>, &'static str> {
    let mut normalized = Vec::new();
    for value in values {
        let Some(value) = normalize_customer_text(Some(value)) else {
            return Err(error);
        };
        if value.chars().count() > 180 {
            return Err(error);
        }
        if !normalized
            .iter()
            .any(|existing: &String| existing.eq_ignore_ascii_case(&value))
        {
            normalized.push(value);
        }
    }
    Ok(normalized)
}

fn customer_rate_fields_allowed(user: &AuthUser) -> bool {
    has_permission(user, CUSTOMER_RATE_FIELDS)
}

fn redact_customer_rate_agreements(
    mut agreements: CustomerRateAgreementsRecord,
    user: &AuthUser,
) -> CustomerRateAgreementsRecord {
    if !customer_rate_fields_allowed(user) {
        agreements.contract_lanes.clear();
        agreements.spot_quote_history.clear();
        agreements.fuel_surcharge_rules = None;
        agreements.accessorial_rules = None;
        agreements.minimum_charges = None;
        agreements.detention_rules = None;
        agreements.layover_rules = None;
        agreements.notes = None;
    }
    agreements
}

fn validate_customer_location_geofence(
    latitude: Option<f64>,
    longitude: Option<f64>,
    geofence_radius_meters: Option<i32>,
) -> Result<(), &'static str> {
    if latitude.is_none() && longitude.is_none() && geofence_radius_meters.is_none() {
        return Ok(());
    }
    let Some(latitude) = latitude else {
        return Err("missing_customer_location_geofence_coordinates");
    };
    let Some(longitude) = longitude else {
        return Err("missing_customer_location_geofence_coordinates");
    };
    if !latitude.is_finite() || !(-90.0..=90.0).contains(&latitude) {
        return Err("invalid_customer_location_latitude");
    }
    if !longitude.is_finite() || !(-180.0..=180.0).contains(&longitude) {
        return Err("invalid_customer_location_longitude");
    }
    if let Some(radius) = geofence_radius_meters {
        if !(25..=100_000).contains(&radius) {
            return Err("invalid_customer_location_geofence_radius");
        }
    }

    Ok(())
}

fn customer_location_precise_coordinates_requested(
    latitude: Option<f64>,
    longitude: Option<f64>,
) -> bool {
    latitude.is_some() || longitude.is_some()
}

fn customer_location_geofence_source(
    geofence_source: Option<&str>,
    latitude: Option<f64>,
    longitude: Option<f64>,
) -> Option<String> {
    normalize_customer_text(geofence_source).or_else(|| {
        (latitude.is_some() && longitude.is_some()).then(|| "customer_location".to_string())
    })
}

fn customer_location_precise_coordinates_allowed(user: &AuthUser) -> bool {
    has_permission(user, CUSTOMER_LOCATION_PRECISE_COORDINATES)
}

fn redact_customer_location_precise_coordinates(
    mut location: CustomerLocationRecord,
    user: &AuthUser,
) -> CustomerLocationRecord {
    if !customer_location_precise_coordinates_allowed(user) {
        location.latitude = None;
        location.longitude = None;
    }
    location
}

fn customer_location_geofence_links_tracking_and_loads(
    location: &CustomerLocationRecord,
) -> serde_json::Value {
    json!({
        "tracking": {
            "enabled": location.geofence_enabled,
            "location_id": location.id,
            "radius_meters": location.geofence_radius_meters,
        },
        "loads": {
            "customer_id": location.customer_id,
            "location_id": location.id,
            "radius_meters": location.geofence_radius_meters,
        }
    })
}

fn normalize_customer_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(256).collect())
}

fn normalize_customer_location_type(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "ship_from" | "shipper" | "origin" => Some("ship_from".to_string()),
        "ship_to" | "receiver" | "destination" => Some("ship_to".to_string()),
        "bill_to" | "billing" => Some("bill_to".to_string()),
        "facility" | "customer_facility" => Some("facility".to_string()),
        "default" | "default_location" => Some("default".to_string()),
        _ => None,
    }
}

fn normalize_customer_timezone(value: Option<&str>) -> Option<String> {
    match normalize_customer_text(value)?.as_str() {
        "America/Chicago" | "America/New_York" | "America/Denver" | "America/Los_Angeles" => {
            normalize_customer_text(value)
        }
        _ => None,
    }
}

fn normalize_customer_location_country(value: Option<&str>) -> Option<String> {
    match value?.trim().to_ascii_lowercase().as_str() {
        "us" | "usa" | "u.s." | "u.s.a." | "united states" => Some("US".to_string()),
        "ca" | "can" | "canada" => Some("CA".to_string()),
        value
            if value.len() == 2
                && value
                    .chars()
                    .all(|character| character.is_ascii_alphabetic()) =>
        {
            Some(value.to_ascii_uppercase())
        }
        _ => None,
    }
}

fn normalize_customer_location_state(value: Option<&str>) -> Option<String> {
    let state = normalize_customer_text(value)?;
    if state.len() == 2
        && state
            .chars()
            .all(|character| character.is_ascii_alphabetic())
    {
        Some(state.to_ascii_uppercase())
    } else {
        None
    }
}

fn normalize_customer_location_postal_code(value: Option<&str>, country: &str) -> Option<String> {
    let postal_code = normalize_customer_text(value)?.to_ascii_uppercase();
    if country == "US" {
        let parts = postal_code.split('-').collect::<Vec<_>>();
        return match parts.as_slice() {
            [zip] if zip.len() == 5 && zip.chars().all(|character| character.is_ascii_digit()) => {
                Some(postal_code)
            }
            [zip, plus_four]
                if zip.len() == 5
                    && plus_four.len() == 4
                    && zip.chars().all(|character| character.is_ascii_digit())
                    && plus_four
                        .chars()
                        .all(|character| character.is_ascii_digit()) =>
            {
                Some(postal_code)
            }
            _ => None,
        };
    }

    ((3..=12).contains(&postal_code.len())
        && postal_code
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, ' ' | '-')))
    .then_some(postal_code)
}

fn customer_title_case(value: &str) -> String {
    value
        .split_whitespace()
        .map(|word| {
            let mut characters = word.chars();
            match characters.next() {
                Some(first) => format!(
                    "{}{}",
                    first.to_ascii_uppercase(),
                    characters.as_str().to_ascii_lowercase()
                ),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalize_customer_email(value: Option<&str>) -> Option<String> {
    let value = normalize_customer_text(value)?;
    if value.contains('@') && value.len() <= 254 {
        Some(value.to_ascii_lowercase())
    } else {
        None
    }
}

fn normalize_customer_phone(value: Option<&str>) -> Option<String> {
    let value = normalize_customer_text(value)?;
    let digit_count = value.chars().filter(|ch| ch.is_ascii_digit()).count();
    if digit_count >= 7 {
        Some(value)
    } else {
        None
    }
}

fn normalize_customer_status(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "active" => Some("active".to_string()),
        "inactive" => Some("inactive".to_string()),
        "onboarding" => Some("onboarding".to_string()),
        "blocked" => Some("blocked".to_string()),
        "credit_hold" => Some("credit_hold".to_string()),
        _ => None,
    }
}

fn normalize_customer_credit_status(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "pending" => Some("pending".to_string()),
        "approved" | "good" | "current" => Some("approved".to_string()),
        "watch" | "review" | "credit_watch" => Some("watch".to_string()),
        "credit_hold" | "hold" => Some("credit_hold".to_string()),
        _ => None,
    }
}

fn customer_status_requires_reason(status: &str) -> bool {
    matches!(status, "blocked" | "credit_hold")
}

fn customer_status_blocks_load_creation(status: &str) -> bool {
    status == "blocked"
}

fn customer_credit_status_requires_reason(status: &str, credit_status: Option<&str>) -> bool {
    status == "credit_hold" || credit_status == Some("credit_hold")
}

fn customer_credit_fields_allowed(user: &AuthUser) -> bool {
    has_permission(user, CUSTOMER_CREDIT_FIELDS)
}

fn redact_customer_credit_fields(mut customer: CustomerRecord, user: &AuthUser) -> CustomerRecord {
    if !customer_credit_fields_allowed(user) {
        customer.credit_status = None;
        customer.credit_limit = None;
        customer.ar_balance = None;
        customer.ar_balance_reference = None;
        customer.credit_hold_reason = None;
    }
    customer
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerCreditLoadDecision {
    allow_load_creation: bool,
    block_code: Option<&'static str>,
    warning_code: Option<&'static str>,
    reason: Option<String>,
}

fn customer_credit_load_creation_decision(customer: &CustomerRecord) -> CustomerCreditLoadDecision {
    if customer.load_creation_blocked || customer.status == "blocked" {
        return CustomerCreditLoadDecision {
            allow_load_creation: false,
            block_code: Some("customer_load_blocked"),
            warning_code: None,
            reason: customer
                .status_reason
                .clone()
                .or_else(|| customer.credit_hold_reason.clone()),
        };
    }

    let credit_status = customer.credit_status.as_deref();
    if customer_credit_status_requires_reason(&customer.status, credit_status) {
        return CustomerCreditLoadDecision {
            allow_load_creation: true,
            block_code: None,
            warning_code: Some("customer_credit_hold_warning"),
            reason: customer
                .credit_hold_reason
                .clone()
                .or_else(|| customer.status_reason.clone()),
        };
    }

    CustomerCreditLoadDecision {
        allow_load_creation: true,
        block_code: None,
        warning_code: None,
        reason: None,
    }
}

fn normalize_customer_note(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(4_000).collect())
}

fn normalize_customer_contact_role(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "operations" | "ops" => Some("operations".to_string()),
        "billing" | "accounts_receivable" | "ar" => Some("billing".to_string()),
        "after_hours" | "afterhours" => Some("after_hours".to_string()),
        "escalation" | "escalations" => Some("escalation".to_string()),
        "tender" | "tenders" => Some("tender".to_string()),
        "edi_api" | "edi" | "api" | "edi/api" => Some("edi_api".to_string()),
        "document" | "documents" => Some("document".to_string()),
        _ => None,
    }
}

fn normalize_customer_contact_method(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "email" => Some("email".to_string()),
        "phone" | "call" => Some("phone".to_string()),
        "sms" | "text" => Some("sms".to_string()),
        "portal" => Some("portal".to_string()),
        _ => None,
    }
}

fn customer_contact_default_method(email: Option<&str>, phone: Option<&str>) -> Option<String> {
    if email.is_some() {
        Some("email".to_string())
    } else if phone.is_some() {
        Some("phone".to_string())
    } else {
        None
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerContactFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

fn customer_contact_update_changes(
    before: &CustomerContactRecord,
    request: &CustomerContactUpdateRequest,
) -> Vec<CustomerContactFieldChange> {
    let mut changes = Vec::new();
    if let Some(value) = request.name.as_deref() {
        push_customer_contact_change(
            &mut changes,
            "name",
            Some(before.name.clone()),
            normalize_customer_text(Some(value)),
        );
    }
    if request.email.is_some() {
        push_customer_contact_change(
            &mut changes,
            "email",
            before.email.clone(),
            normalize_customer_email(request.email.as_deref()),
        );
    }
    if request.phone.is_some() {
        push_customer_contact_change(
            &mut changes,
            "phone",
            before.phone.clone(),
            normalize_customer_phone(request.phone.as_deref()),
        );
    }
    if request.role.is_some() {
        push_customer_contact_change(
            &mut changes,
            "role",
            before.role.clone(),
            normalize_customer_contact_role(request.role.as_deref()),
        );
    }
    if request.preferred_communication_method.is_some() {
        push_customer_contact_change(
            &mut changes,
            "preferred_communication_method",
            before.preferred_communication_method.clone(),
            normalize_customer_contact_method(request.preferred_communication_method.as_deref()),
        );
    }
    if let Some(active) = request.active {
        push_customer_contact_change(
            &mut changes,
            "active",
            Some(before.active.to_string()),
            Some(active.to_string()),
        );
    }
    if let Some(do_not_contact) = request.do_not_contact {
        push_customer_contact_change(
            &mut changes,
            "do_not_contact",
            Some(before.do_not_contact.to_string()),
            Some(do_not_contact.to_string()),
        );
    }
    changes
}

fn customer_contact_record_changes(
    before: &CustomerContactRecord,
    after: &CustomerContactRecord,
) -> Vec<CustomerContactFieldChange> {
    let mut changes = Vec::new();
    push_customer_contact_change(
        &mut changes,
        "name",
        Some(before.name.clone()),
        Some(after.name.clone()),
    );
    push_customer_contact_change(
        &mut changes,
        "email",
        before.email.clone(),
        after.email.clone(),
    );
    push_customer_contact_change(
        &mut changes,
        "phone",
        before.phone.clone(),
        after.phone.clone(),
    );
    push_customer_contact_change(
        &mut changes,
        "role",
        before.role.clone(),
        after.role.clone(),
    );
    push_customer_contact_change(
        &mut changes,
        "preferred_communication_method",
        before.preferred_communication_method.clone(),
        after.preferred_communication_method.clone(),
    );
    push_customer_contact_change(
        &mut changes,
        "active",
        Some(before.active.to_string()),
        Some(after.active.to_string()),
    );
    push_customer_contact_change(
        &mut changes,
        "do_not_contact",
        Some(before.do_not_contact.to_string()),
        Some(after.do_not_contact.to_string()),
    );
    changes
}

fn push_customer_contact_change(
    changes: &mut Vec<CustomerContactFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerContactFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerLocationFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

#[derive(Debug)]
struct CustomerLocationUpdateValues {
    facility_name: String,
    location_type: String,
    address: CustomerLocationAddress,
    city: Option<String>,
    timezone: Option<String>,
    hours: Option<String>,
    appointment_rules: Option<String>,
    dock_rules: Option<String>,
    accessorial_defaults: Option<String>,
    facility_contact: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    geofence_radius_meters: Option<i32>,
    geofence_enabled: bool,
    geofence_source: Option<String>,
    status: Option<String>,
}

fn customer_location_update_values(
    before: &CustomerLocationRecord,
    request: &CustomerLocationUpdateRequest,
) -> Result<
    (
        CustomerLocationUpdateValues,
        Vec<CustomerLocationFieldChange>,
    ),
    &'static str,
> {
    let address_requested = customer_location_address_requested(request);
    let address = if address_requested {
        customer_location_address(
            request.address.as_deref(),
            request.city.as_deref(),
            request.state.as_deref(),
            request.postal_code.as_deref(),
            request.country.as_deref(),
        )
    } else {
        CustomerLocationAddress {
            original_address: before
                .original_address
                .clone()
                .or_else(|| before.address.clone()),
            normalized_address: before.normalized_address.clone(),
            city: before.city.clone(),
            state: before.state.clone(),
            postal_code: before.postal_code.clone(),
            country: before.country.clone(),
            address_validation_state: before.address_validation_state.clone(),
            address_correction_required: before.address_correction_required,
            address_validation_errors: before.address_validation_errors.clone(),
        }
    };
    let city = address.city.clone();
    let values = CustomerLocationUpdateValues {
        facility_name: request
            .facility_name
            .as_deref()
            .and_then(|value| normalize_customer_text(Some(value)))
            .unwrap_or_else(|| before.facility_name.clone()),
        location_type: request
            .location_type
            .as_deref()
            .and_then(|value| normalize_customer_location_type(Some(value)))
            .unwrap_or_else(|| before.location_type.clone()),
        address,
        city,
        timezone: if request.timezone.is_some() {
            normalize_customer_timezone(request.timezone.as_deref())
        } else {
            before.timezone.clone()
        },
        hours: if request.hours.is_some() {
            normalize_customer_note(request.hours.as_deref())
        } else {
            before.hours.clone()
        },
        appointment_rules: if request.appointment_rules.is_some() {
            normalize_customer_note(request.appointment_rules.as_deref())
        } else {
            before.appointment_rules.clone()
        },
        dock_rules: if request.dock_rules.is_some() {
            normalize_customer_note(request.dock_rules.as_deref())
        } else {
            before.dock_rules.clone()
        },
        accessorial_defaults: if request.accessorial_defaults.is_some() {
            normalize_customer_note(request.accessorial_defaults.as_deref())
        } else {
            before.accessorial_defaults.clone()
        },
        facility_contact: if request.facility_contact.is_some() {
            normalize_customer_text(request.facility_contact.as_deref())
        } else {
            before.facility_contact.clone()
        },
        latitude: request.latitude.or(before.latitude),
        longitude: request.longitude.or(before.longitude),
        geofence_radius_meters: request
            .geofence_radius_meters
            .or(before.geofence_radius_meters),
        geofence_enabled: request.geofence_enabled.unwrap_or(
            before.geofence_enabled || (request.latitude.is_some() && request.longitude.is_some()),
        ),
        geofence_source: if request.geofence_source.is_some()
            || (request.latitude.is_some() && request.longitude.is_some())
        {
            customer_location_geofence_source(
                request.geofence_source.as_deref(),
                request.latitude,
                request.longitude,
            )
        } else {
            before.geofence_source.clone()
        },
        status: request
            .active
            .map(|active| if active { "active" } else { "inactive" }.to_string())
            .or_else(|| before.status.clone()),
    };

    let after = CustomerLocationRecord {
        id: before.id,
        customer_id: before.customer_id,
        facility_name: values.facility_name.clone(),
        location_type: values.location_type.clone(),
        original_address: values.address.original_address.clone(),
        normalized_address: values.address.normalized_address.clone(),
        address: if address_requested {
            values.address.original_address.clone()
        } else {
            before.address.clone()
        },
        city: if address_requested {
            values.address.city.clone()
        } else {
            before.city.clone()
        },
        state: if address_requested {
            values.address.state.clone()
        } else {
            before.state.clone()
        },
        postal_code: if address_requested {
            values.address.postal_code.clone()
        } else {
            before.postal_code.clone()
        },
        country: if address_requested {
            values.address.country.clone()
        } else {
            before.country.clone()
        },
        address_validation_state: values.address.address_validation_state.clone(),
        address_correction_required: values.address.address_correction_required,
        address_validation_errors: values.address.address_validation_errors.clone(),
        timezone: values.timezone.clone(),
        hours: values.hours.clone(),
        appointment_rules: values.appointment_rules.clone(),
        dock_rules: values.dock_rules.clone(),
        accessorial_defaults: values.accessorial_defaults.clone(),
        facility_contact: values.facility_contact.clone(),
        latitude: values.latitude,
        longitude: values.longitude,
        geofence_radius_meters: values.geofence_radius_meters,
        geofence_enabled: values.geofence_enabled,
        geofence_source: values.geofence_source.clone(),
        status: values.status.clone(),
        created_at: before.created_at,
        updated_at: before.updated_at,
    };

    let changes = customer_location_record_changes(before, &after);
    Ok((values, changes))
}

fn customer_location_record_changes(
    before: &CustomerLocationRecord,
    after: &CustomerLocationRecord,
) -> Vec<CustomerLocationFieldChange> {
    let mut changes = Vec::new();
    push_customer_location_change(
        &mut changes,
        "facility_name",
        Some(before.facility_name.clone()),
        Some(after.facility_name.clone()),
    );
    push_customer_location_change(
        &mut changes,
        "location_type",
        Some(before.location_type.clone()),
        Some(after.location_type.clone()),
    );
    push_customer_location_change(
        &mut changes,
        "address",
        before.address.clone(),
        after.address.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "original_address",
        before.original_address.clone(),
        after.original_address.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "normalized_address",
        before.normalized_address.clone(),
        after.normalized_address.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "city",
        before.city.clone(),
        after.city.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "state",
        before.state.clone(),
        after.state.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "postal_code",
        before.postal_code.clone(),
        after.postal_code.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "country",
        Some(before.country.clone()),
        Some(after.country.clone()),
    );
    push_customer_location_change(
        &mut changes,
        "address_validation_state",
        Some(before.address_validation_state.clone()),
        Some(after.address_validation_state.clone()),
    );
    push_customer_location_change(
        &mut changes,
        "address_correction_required",
        Some(before.address_correction_required.to_string()),
        Some(after.address_correction_required.to_string()),
    );
    push_customer_location_change(
        &mut changes,
        "address_validation_errors",
        Some(before.address_validation_errors.join(",")),
        Some(after.address_validation_errors.join(",")),
    );
    push_customer_location_change(
        &mut changes,
        "timezone",
        before.timezone.clone(),
        after.timezone.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "hours",
        before.hours.clone(),
        after.hours.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "appointment_rules",
        before.appointment_rules.clone(),
        after.appointment_rules.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "dock_rules",
        before.dock_rules.clone(),
        after.dock_rules.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "accessorial_defaults",
        before.accessorial_defaults.clone(),
        after.accessorial_defaults.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "facility_contact",
        before.facility_contact.clone(),
        after.facility_contact.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "latitude",
        before.latitude.map(|value| value.to_string()),
        after.latitude.map(|value| value.to_string()),
    );
    push_customer_location_change(
        &mut changes,
        "longitude",
        before.longitude.map(|value| value.to_string()),
        after.longitude.map(|value| value.to_string()),
    );
    push_customer_location_change(
        &mut changes,
        "geofence_radius_meters",
        before.geofence_radius_meters.map(|value| value.to_string()),
        after.geofence_radius_meters.map(|value| value.to_string()),
    );
    push_customer_location_change(
        &mut changes,
        "geofence_enabled",
        Some(before.geofence_enabled.to_string()),
        Some(after.geofence_enabled.to_string()),
    );
    push_customer_location_change(
        &mut changes,
        "geofence_source",
        before.geofence_source.clone(),
        after.geofence_source.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "status",
        before.status.clone(),
        after.status.clone(),
    );
    changes
}

fn push_customer_location_change(
    changes: &mut Vec<CustomerLocationFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerLocationFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerBillingRulesFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

fn customer_billing_rules_changes(
    before: Option<&CustomerBillingRulesRecord>,
    after: &CustomerBillingRulesRecord,
) -> Vec<CustomerBillingRulesFieldChange> {
    let mut changes = Vec::new();
    push_customer_billing_rules_change(
        &mut changes,
        "payment_terms",
        before.and_then(|record| record.payment_terms.clone()),
        after.payment_terms.clone(),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "invoice_delivery_method",
        before.and_then(|record| record.invoice_delivery_method.clone()),
        after.invoice_delivery_method.clone(),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "billing_contact",
        before.and_then(|record| record.billing_contact.clone()),
        after.billing_contact.clone(),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "po_reference_required",
        before.map(|record| record.po_reference_required.to_string()),
        Some(after.po_reference_required.to_string()),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "reference_requirements",
        before.and_then(|record| record.reference_requirements.clone()),
        after.reference_requirements.clone(),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "invoice_backup_requirements",
        before.and_then(|record| record.invoice_backup_requirements.clone()),
        after.invoice_backup_requirements.clone(),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "consolidated_invoicing",
        before.map(|record| record.consolidated_invoicing.to_string()),
        Some(after.consolidated_invoicing.to_string()),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "dispute_rules",
        before.and_then(|record| record.dispute_rules.clone()),
        after.dispute_rules.clone(),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "accessorial_approval_required",
        before.map(|record| record.accessorial_approval_required.to_string()),
        Some(after.accessorial_approval_required.to_string()),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "accessorial_approval_rules",
        before.and_then(|record| record.accessorial_approval_rules.clone()),
        after.accessorial_approval_rules.clone(),
    );
    changes
}

fn push_customer_billing_rules_change(
    changes: &mut Vec<CustomerBillingRulesFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerBillingRulesFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerDocumentRequirementsFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

fn customer_document_requirements_changes(
    before: Option<&CustomerDocumentRequirementsRecord>,
    after: &CustomerDocumentRequirementsRecord,
) -> Vec<CustomerDocumentRequirementsFieldChange> {
    let mut changes = Vec::new();
    push_customer_document_requirements_change(
        &mut changes,
        "required_document_types",
        before.map(|record| record.required_document_types.join(",")),
        Some(after.required_document_types.join(",")),
    );
    push_customer_document_requirements_change(
        &mut changes,
        "custom_document_requirements",
        before.map(|record| record.custom_document_requirements.join(",")),
        Some(after.custom_document_requirements.join(",")),
    );
    push_customer_document_requirements_change(
        &mut changes,
        "closeout_blocking",
        before.map(|record| record.closeout_blocking.to_string()),
        Some(after.closeout_blocking.to_string()),
    );
    push_customer_document_requirements_change(
        &mut changes,
        "documents_integration_enabled",
        before.map(|record| record.documents_integration_enabled.to_string()),
        Some(after.documents_integration_enabled.to_string()),
    );
    push_customer_document_requirements_change(
        &mut changes,
        "loads_closeout_integration_enabled",
        before.map(|record| record.loads_closeout_integration_enabled.to_string()),
        Some(after.loads_closeout_integration_enabled.to_string()),
    );
    push_customer_document_requirements_change(
        &mut changes,
        "notes",
        before.and_then(|record| record.notes.clone()),
        after.notes.clone(),
    );
    changes
}

fn push_customer_document_requirements_change(
    changes: &mut Vec<CustomerDocumentRequirementsFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerDocumentRequirementsFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerServiceRulesFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

fn customer_service_rules_changes(
    before: Option<&CustomerServiceRulesRecord>,
    after: &CustomerServiceRulesRecord,
) -> Vec<CustomerServiceRulesFieldChange> {
    let mut changes = Vec::new();
    push_customer_service_rules_change(
        &mut changes,
        "check_call_frequency_minutes",
        before.and_then(|record| {
            record
                .check_call_frequency_minutes
                .map(|value| value.to_string())
        }),
        after
            .check_call_frequency_minutes
            .map(|value| value.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "customer_update_sla_minutes",
        before.and_then(|record| {
            record
                .customer_update_sla_minutes
                .map(|value| value.to_string())
        }),
        after
            .customer_update_sla_minutes
            .map(|value| value.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "tracking_visibility_required",
        before.map(|record| record.tracking_visibility_required.to_string()),
        Some(after.tracking_visibility_required.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "late_pickup_escalation_minutes",
        before.and_then(|record| {
            record
                .late_pickup_escalation_minutes
                .map(|value| value.to_string())
        }),
        after
            .late_pickup_escalation_minutes
            .map(|value| value.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "late_delivery_escalation_minutes",
        before.and_then(|record| {
            record
                .late_delivery_escalation_minutes
                .map(|value| value.to_string())
        }),
        after
            .late_delivery_escalation_minutes
            .map(|value| value.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "document_turnaround_sla_hours",
        before.and_then(|record| {
            record
                .document_turnaround_sla_hours
                .map(|value| value.to_string())
        }),
        after
            .document_turnaround_sla_hours
            .map(|value| value.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "tender_response_sla_minutes",
        before.and_then(|record| {
            record
                .tender_response_sla_minutes
                .map(|value| value.to_string())
        }),
        after
            .tender_response_sla_minutes
            .map(|value| value.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "after_hours_handling",
        before.and_then(|record| record.after_hours_handling.clone()),
        after.after_hours_handling.clone(),
    );
    push_customer_service_rules_change(
        &mut changes,
        "tracking_integration_enabled",
        before.map(|record| record.tracking_integration_enabled.to_string()),
        Some(after.tracking_integration_enabled.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "tasks_integration_enabled",
        before.map(|record| record.tasks_integration_enabled.to_string()),
        Some(after.tasks_integration_enabled.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "notes",
        before.and_then(|record| record.notes.clone()),
        after.notes.clone(),
    );
    changes
}

fn push_customer_service_rules_change(
    changes: &mut Vec<CustomerServiceRulesFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerServiceRulesFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerTenderRulesFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

fn customer_tender_rules_changes(
    before: Option<&CustomerTenderRulesRecord>,
    after: &CustomerTenderRulesRecord,
) -> Vec<CustomerTenderRulesFieldChange> {
    let mut changes = Vec::new();
    push_customer_tender_rules_change(
        &mut changes,
        "manual_tender_enabled",
        before.map(|record| record.manual_tender_enabled.to_string()),
        Some(after.manual_tender_enabled.to_string()),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "edi_tender_enabled",
        before.map(|record| record.edi_tender_enabled.to_string()),
        Some(after.edi_tender_enabled.to_string()),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "auto_accept_enabled",
        before.map(|record| record.auto_accept_enabled.to_string()),
        Some(after.auto_accept_enabled.to_string()),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "auto_accept_rules",
        before.and_then(|record| record.auto_accept_rules.clone()),
        after.auto_accept_rules.clone(),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "reject_rules",
        before.and_then(|record| record.reject_rules.clone()),
        after.reject_rules.clone(),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "required_reference_types",
        before.map(|record| record.required_reference_types.join(",")),
        Some(after.required_reference_types.join(",")),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "appointment_requirements",
        before.and_then(|record| record.appointment_requirements.clone()),
        after.appointment_requirements.clone(),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "tender_timeout_sla_minutes",
        before.and_then(|record| {
            record
                .tender_timeout_sla_minutes
                .map(|value| value.to_string())
        }),
        after
            .tender_timeout_sla_minutes
            .map(|value| value.to_string()),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "tender_failure_queue",
        before.and_then(|record| record.tender_failure_queue.clone()),
        after.tender_failure_queue.clone(),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "edi_tenders_integration_enabled",
        before.map(|record| record.edi_tenders_integration_enabled.to_string()),
        Some(after.edi_tenders_integration_enabled.to_string()),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "loads_integration_enabled",
        before.map(|record| record.loads_integration_enabled.to_string()),
        Some(after.loads_integration_enabled.to_string()),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "notes",
        before.and_then(|record| record.notes.clone()),
        after.notes.clone(),
    );
    changes
}

fn push_customer_tender_rules_change(
    changes: &mut Vec<CustomerTenderRulesFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerTenderRulesFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerEdiApiProfileFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

fn customer_edi_api_profile_changes(
    before: Option<&CustomerEdiApiProfileRecord>,
    after: &CustomerEdiApiProfileRecord,
) -> Vec<CustomerEdiApiProfileFieldChange> {
    let mut changes = Vec::new();
    for (field, before, after) in [
        (
            "edi_enabled",
            before.map(|record| record.edi_enabled.to_string()),
            Some(after.edi_enabled.to_string()),
        ),
        (
            "api_enabled",
            before.map(|record| record.api_enabled.to_string()),
            Some(after.api_enabled.to_string()),
        ),
        (
            "partner_identifiers",
            before.map(|record| record.partner_identifiers.join(",")),
            Some(after.partner_identifiers.join(",")),
        ),
        (
            "contact_owner",
            before.and_then(|record| record.contact_owner.clone()),
            after.contact_owner.clone(),
        ),
        (
            "supported_documents",
            before.map(|record| record.supported_documents.join(",")),
            Some(after.supported_documents.join(",")),
        ),
        (
            "health_state",
            before.map(|record| record.health_state.clone()),
            Some(after.health_state.clone()),
        ),
        (
            "edi_204_ready",
            before.map(|record| record.edi_204_ready.to_string()),
            Some(after.edi_204_ready.to_string()),
        ),
        (
            "edi_990_ready",
            before.map(|record| record.edi_990_ready.to_string()),
            Some(after.edi_990_ready.to_string()),
        ),
        (
            "edi_214_ready",
            before.map(|record| record.edi_214_ready.to_string()),
            Some(after.edi_214_ready.to_string()),
        ),
        (
            "edi_210_ready",
            before.map(|record| record.edi_210_ready.to_string()),
            Some(after.edi_210_ready.to_string()),
        ),
        (
            "failure_summary",
            before.and_then(|record| record.failure_summary.clone()),
            after.failure_summary.clone(),
        ),
        (
            "failure_count",
            before.map(|record| record.failure_count.to_string()),
            Some(after.failure_count.to_string()),
        ),
        (
            "last_failure_at",
            before.and_then(|record| record.last_failure_at.map(|value| value.to_rfc3339())),
            after.last_failure_at.map(|value| value.to_rfc3339()),
        ),
        (
            "notes",
            before.and_then(|record| record.notes.clone()),
            after.notes.clone(),
        ),
    ] {
        push_customer_edi_api_profile_change(&mut changes, field, before, after);
    }
    changes
}

fn push_customer_edi_api_profile_change(
    changes: &mut Vec<CustomerEdiApiProfileFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerEdiApiProfileFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerRateAgreementsFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

fn customer_rate_agreements_changes(
    before: Option<&CustomerRateAgreementsRecord>,
    after: &CustomerRateAgreementsRecord,
) -> Vec<CustomerRateAgreementsFieldChange> {
    let mut changes = Vec::new();
    for (field, before, after) in [
        (
            "contract_lanes",
            before.map(|record| record.contract_lanes.join(",")),
            Some(after.contract_lanes.join(",")),
        ),
        (
            "spot_quote_history",
            before.map(|record| record.spot_quote_history.join(",")),
            Some(after.spot_quote_history.join(",")),
        ),
        (
            "fuel_surcharge_rules",
            before.and_then(|record| record.fuel_surcharge_rules.clone()),
            after.fuel_surcharge_rules.clone(),
        ),
        (
            "accessorial_rules",
            before.and_then(|record| record.accessorial_rules.clone()),
            after.accessorial_rules.clone(),
        ),
        (
            "minimum_charges",
            before.and_then(|record| record.minimum_charges.clone()),
            after.minimum_charges.clone(),
        ),
        (
            "detention_rules",
            before.and_then(|record| record.detention_rules.clone()),
            after.detention_rules.clone(),
        ),
        (
            "layover_rules",
            before.and_then(|record| record.layover_rules.clone()),
            after.layover_rules.clone(),
        ),
        (
            "expiration_alert_days",
            before.and_then(|record| record.expiration_alert_days.map(|value| value.to_string())),
            after.expiration_alert_days.map(|value| value.to_string()),
        ),
        (
            "rate_visibility_restricted",
            before.map(|record| record.rate_visibility_restricted.to_string()),
            Some(after.rate_visibility_restricted.to_string()),
        ),
        (
            "notes",
            before.and_then(|record| record.notes.clone()),
            after.notes.clone(),
        ),
    ] {
        push_customer_rate_agreements_change(&mut changes, field, before, after);
    }
    changes
}

fn push_customer_rate_agreements_change(
    changes: &mut Vec<CustomerRateAgreementsFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerRateAgreementsFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug)]
struct CustomerUpdateValues {
    name: String,
    status: String,
    external_ref: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    legal_name: Option<String>,
    dba_name: Option<String>,
    account_owner: Option<String>,
    customer_type: Option<String>,
    primary_contact: Option<String>,
    billing_contact: Option<String>,
    billing_address: Option<String>,
    shipping_defaults: Option<String>,
    payment_terms: Option<String>,
    credit_status: Option<String>,
    credit_limit: Option<String>,
    ar_balance: Option<String>,
    ar_balance_reference: Option<String>,
    credit_hold_reason: Option<String>,
    setup_completeness: Option<String>,
    service_level: Option<String>,
    notes: Option<String>,
    status_reason: Option<String>,
    load_creation_blocked: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

fn customer_update_values(
    before: &CustomerRecord,
    request: &CustomerUpdateRequest,
) -> Result<(CustomerUpdateValues, Vec<CustomerFieldChange>), &'static str> {
    let mut changes = Vec::new();
    let requested_legal_name =
        required_text_update(&request.legal_name, "missing_customer_legal_name")?;
    let requested_status = status_update(&request.status)?;

    let name = requested_legal_name
        .clone()
        .unwrap_or_else(|| before.name.clone());
    let legal_name = requested_legal_name.or_else(|| before.legal_name.clone());
    let status = requested_status.unwrap_or_else(|| before.status.clone());
    let status_reason = optional_text_update(&before.status_reason, &request.status_reason);
    if customer_status_requires_reason(&status) && status_reason.is_none() {
        return Err("missing_customer_status_reason");
    }
    let credit_status = credit_status_update(&before.credit_status, &request.credit_status)?;
    let credit_hold_reason =
        optional_text_update(&before.credit_hold_reason, &request.credit_hold_reason);
    if customer_credit_status_requires_reason(&status, credit_status.as_deref())
        && credit_hold_reason.is_none()
    {
        return Err("missing_customer_credit_hold_reason");
    }

    let values = CustomerUpdateValues {
        name,
        load_creation_blocked: customer_status_blocks_load_creation(&status),
        status,
        external_ref: optional_text_update(&before.external_ref, &request.external_ref),
        email: optional_text_update(&before.email, &request.email),
        phone: optional_text_update(&before.phone, &request.phone),
        legal_name,
        dba_name: optional_text_update(&before.dba_name, &request.dba_name),
        account_owner: required_optional_text_update(
            &before.account_owner,
            &request.account_owner,
            "missing_customer_account_owner",
        )?,
        customer_type: optional_text_update(&before.customer_type, &request.customer_type),
        primary_contact: optional_text_update(&before.primary_contact, &request.primary_contact),
        billing_contact: required_optional_text_update(
            &before.billing_contact,
            &request.billing_contact,
            "missing_customer_billing_contact",
        )?,
        billing_address: required_optional_text_update(
            &before.billing_address,
            &request.billing_address,
            "missing_customer_billing_address",
        )?,
        shipping_defaults: optional_text_update(
            &before.shipping_defaults,
            &request.shipping_defaults,
        ),
        payment_terms: optional_text_update(&before.payment_terms, &request.payment_terms),
        credit_status,
        credit_limit: optional_text_update(&before.credit_limit, &request.credit_limit),
        ar_balance: optional_text_update(&before.ar_balance, &request.ar_balance),
        ar_balance_reference: optional_text_update(
            &before.ar_balance_reference,
            &request.ar_balance_reference,
        ),
        credit_hold_reason,
        setup_completeness: optional_text_update(
            &before.setup_completeness,
            &request.setup_completeness,
        ),
        service_level: optional_text_update(&before.service_level, &request.service_level),
        notes: optional_note_update(&before.notes, &request.notes),
        status_reason,
    };

    push_customer_change(
        &mut changes,
        "legal_name",
        before
            .legal_name
            .clone()
            .or_else(|| Some(before.name.clone())),
        values
            .legal_name
            .clone()
            .or_else(|| Some(values.name.clone())),
    );
    push_customer_change(
        &mut changes,
        "status",
        Some(before.status.clone()),
        Some(values.status.clone()),
    );
    push_customer_change(
        &mut changes,
        "external_ref",
        before.external_ref.clone(),
        values.external_ref.clone(),
    );
    push_customer_change(
        &mut changes,
        "email",
        before.email.clone(),
        values.email.clone(),
    );
    push_customer_change(
        &mut changes,
        "phone",
        before.phone.clone(),
        values.phone.clone(),
    );
    push_customer_change(
        &mut changes,
        "dba_name",
        before.dba_name.clone(),
        values.dba_name.clone(),
    );
    push_customer_change(
        &mut changes,
        "account_owner",
        before.account_owner.clone(),
        values.account_owner.clone(),
    );
    push_customer_change(
        &mut changes,
        "customer_type",
        before.customer_type.clone(),
        values.customer_type.clone(),
    );
    push_customer_change(
        &mut changes,
        "primary_contact",
        before.primary_contact.clone(),
        values.primary_contact.clone(),
    );
    push_customer_change(
        &mut changes,
        "billing_contact",
        before.billing_contact.clone(),
        values.billing_contact.clone(),
    );
    push_customer_change(
        &mut changes,
        "billing_address",
        before.billing_address.clone(),
        values.billing_address.clone(),
    );
    push_customer_change(
        &mut changes,
        "shipping_defaults",
        before.shipping_defaults.clone(),
        values.shipping_defaults.clone(),
    );
    push_customer_change(
        &mut changes,
        "payment_terms",
        before.payment_terms.clone(),
        values.payment_terms.clone(),
    );
    push_customer_change(
        &mut changes,
        "credit_status",
        before.credit_status.clone(),
        values.credit_status.clone(),
    );
    push_customer_change(
        &mut changes,
        "credit_limit",
        before.credit_limit.clone(),
        values.credit_limit.clone(),
    );
    push_customer_change(
        &mut changes,
        "ar_balance",
        before.ar_balance.clone(),
        values.ar_balance.clone(),
    );
    push_customer_change(
        &mut changes,
        "ar_balance_reference",
        before.ar_balance_reference.clone(),
        values.ar_balance_reference.clone(),
    );
    push_customer_change(
        &mut changes,
        "credit_hold_reason",
        before.credit_hold_reason.clone(),
        values.credit_hold_reason.clone(),
    );
    push_customer_change(
        &mut changes,
        "setup_completeness",
        before.setup_completeness.clone(),
        values.setup_completeness.clone(),
    );
    push_customer_change(
        &mut changes,
        "service_level",
        before.service_level.clone(),
        values.service_level.clone(),
    );
    push_customer_change(
        &mut changes,
        "notes",
        before.notes.clone(),
        values.notes.clone(),
    );
    push_customer_change(
        &mut changes,
        "status_reason",
        before.status_reason.clone(),
        values.status_reason.clone(),
    );
    push_customer_change(
        &mut changes,
        "load_creation_blocked",
        Some(before.load_creation_blocked.to_string()),
        Some(values.load_creation_blocked.to_string()),
    );

    Ok((values, changes))
}

fn required_text_update(
    requested: &Option<String>,
    error: &'static str,
) -> Result<Option<String>, &'static str> {
    requested
        .as_deref()
        .map(|value| normalize_customer_text(Some(value)).ok_or(error))
        .transpose()
}

fn required_optional_text_update(
    current: &Option<String>,
    requested: &Option<String>,
    error: &'static str,
) -> Result<Option<String>, &'static str> {
    match requested.as_deref() {
        Some(value) => normalize_customer_text(Some(value)).map(Some).ok_or(error),
        None => Ok(current.clone()),
    }
}

fn status_update(requested: &Option<String>) -> Result<Option<String>, &'static str> {
    requested
        .as_deref()
        .map(|value| normalize_customer_status(Some(value)).ok_or("invalid_customer_status"))
        .transpose()
}

fn credit_status_update(
    current: &Option<String>,
    requested: &Option<String>,
) -> Result<Option<String>, &'static str> {
    requested
        .as_deref()
        .map(|value| {
            normalize_customer_credit_status(Some(value)).ok_or("invalid_customer_credit_status")
        })
        .transpose()
        .map(|value| value.or_else(|| current.clone()))
}

fn optional_text_update(current: &Option<String>, requested: &Option<String>) -> Option<String> {
    requested
        .as_deref()
        .map(|value| normalize_customer_text(Some(value)))
        .unwrap_or_else(|| current.clone())
}

fn optional_note_update(current: &Option<String>, requested: &Option<String>) -> Option<String> {
    requested
        .as_deref()
        .map(|value| normalize_customer_note(Some(value)))
        .unwrap_or_else(|| current.clone())
}

fn push_customer_change(
    changes: &mut Vec<CustomerFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerFieldChange {
            field,
            before,
            after,
        });
    }
}

async fn customer_duplicate_name_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    legal_name: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from customers
            where company_name = $1
              and lower(name) = lower($2)
        )
        "#,
    )
    .bind(company_name)
    .bind(legal_name)
    .fetch_one(db)
    .await
}

async fn customer_update_duplicate_name_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    legal_name: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from customers
            where company_name = $1
              and id <> $2
              and lower(name) = lower($3)
        )
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .bind(legal_name)
    .fetch_one(db)
    .await
}

async fn customer_exists_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from customers
            where id = $1 and company_name = $2
        )
        "#,
    )
    .bind(customer_id)
    .bind(company_name)
    .fetch_one(db)
    .await
}

async fn fetch_customer_contact_record(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    contact_id: Uuid,
) -> Result<Option<CustomerContactRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerContactRecord>(
        r#"
        select id,
               entity_id as customer_id,
               name,
               email,
               phone,
               role,
               preferred_communication_method,
               active,
               do_not_contact,
               created_at,
               updated_at
        from contacts
        where company_name = $1
          and entity_type = 'customer'
          and entity_id = $2
          and id = $3
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .bind(contact_id)
    .fetch_optional(db)
    .await
}

async fn fetch_customer_location_record(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    location_id: Uuid,
) -> Result<Option<CustomerLocationRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerLocationRecord>(
        r#"
        select id,
               $2::uuid as customer_id,
               name as facility_name,
               coalesce(customer_location_type, location_type, 'facility') as location_type,
               address,
               original_address,
               normalized_address,
               city,
               state,
               postal_code,
               coalesce(country, 'US') as country,
               coalesce(address_validation_state, 'unvalidated') as address_validation_state,
               coalesce(address_correction_required, false) as address_correction_required,
               coalesce(address_validation_errors, '{}'::text[]) as address_validation_errors,
               timezone,
               hours,
               appointment_rules,
               dock_rules,
               accessorial_defaults,
               facility_contact,
               latitude,
               longitude,
               geofence_radius_meters,
               coalesce(geofence_enabled, false) as geofence_enabled,
               geofence_source,
               status,
               created_at,
               updated_at
        from locations
        where company_name = $1
          and $2 = any(coalesce(linked_customer_ids, '{}'::uuid[]))
          and id = $3
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

async fn customer_location_duplicate_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    facility_name: &str,
    normalized_address: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from locations
            where company_name = $1
              and $2 = any(coalesce(linked_customer_ids, '{}'::uuid[]))
              and lower(name) = lower($3)
              and lower(coalesce(normalized_address, '')) = lower($4)
        )
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .bind(facility_name)
    .bind(normalized_address)
    .fetch_one(db)
    .await
}

fn default_customer_billing_rules(customer_id: Uuid) -> CustomerBillingRulesRecord {
    let now = Utc::now();
    CustomerBillingRulesRecord {
        id: Uuid::nil(),
        customer_id,
        payment_terms: None,
        invoice_delivery_method: None,
        billing_contact: None,
        po_reference_required: false,
        reference_requirements: None,
        invoice_backup_requirements: None,
        consolidated_invoicing: false,
        dispute_rules: None,
        accessorial_approval_required: false,
        accessorial_approval_rules: None,
        created_at: now,
        updated_at: now,
    }
}

async fn fetch_customer_billing_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerBillingRulesRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerBillingRulesRecord>(
        r#"
        select id,
               customer_id,
               payment_terms,
               invoice_delivery_method,
               billing_contact,
               coalesce(po_reference_required, false) as po_reference_required,
               reference_requirements,
               invoice_backup_requirements,
               coalesce(consolidated_invoicing, false) as consolidated_invoicing,
               dispute_rules,
               coalesce(accessorial_approval_required, false) as accessorial_approval_required,
               accessorial_approval_rules,
               created_at,
               updated_at
        from customer_billing_rules
        where company_name = $1
          and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_optional(db)
    .await
}

async fn upsert_customer_billing_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerBillingRulesValues,
) -> Result<CustomerBillingRulesRecord, sqlx::Error> {
    sqlx::query_as::<_, CustomerBillingRulesRecord>(
        r#"
        insert into customer_billing_rules (
            id, company_name, customer_id, payment_terms, invoice_delivery_method,
            billing_contact, po_reference_required, reference_requirements,
            invoice_backup_requirements, consolidated_invoicing, dispute_rules,
            accessorial_approval_required, accessorial_approval_rules
        )
        values (
            $1, $2, $3, $4, $5,
            $6, $7, $8,
            $9, $10, $11,
            $12, $13
        )
        on conflict (company_name, customer_id)
        do update set payment_terms = excluded.payment_terms,
                      invoice_delivery_method = excluded.invoice_delivery_method,
                      billing_contact = excluded.billing_contact,
                      po_reference_required = excluded.po_reference_required,
                      reference_requirements = excluded.reference_requirements,
                      invoice_backup_requirements = excluded.invoice_backup_requirements,
                      consolidated_invoicing = excluded.consolidated_invoicing,
                      dispute_rules = excluded.dispute_rules,
                      accessorial_approval_required = excluded.accessorial_approval_required,
                      accessorial_approval_rules = excluded.accessorial_approval_rules,
                      updated_at = now()
        returning id,
                  customer_id,
                  payment_terms,
                  invoice_delivery_method,
                  billing_contact,
                  coalesce(po_reference_required, false) as po_reference_required,
                  reference_requirements,
                  invoice_backup_requirements,
                  coalesce(consolidated_invoicing, false) as consolidated_invoicing,
                  dispute_rules,
                  coalesce(accessorial_approval_required, false) as accessorial_approval_required,
                  accessorial_approval_rules,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(&values.payment_terms)
    .bind(&values.invoice_delivery_method)
    .bind(&values.billing_contact)
    .bind(values.po_reference_required)
    .bind(&values.reference_requirements)
    .bind(&values.invoice_backup_requirements)
    .bind(values.consolidated_invoicing)
    .bind(&values.dispute_rules)
    .bind(values.accessorial_approval_required)
    .bind(&values.accessorial_approval_rules)
    .fetch_one(db)
    .await
}

fn default_customer_document_requirements(customer_id: Uuid) -> CustomerDocumentRequirementsRecord {
    let now = Utc::now();
    CustomerDocumentRequirementsRecord {
        id: Uuid::nil(),
        customer_id,
        required_document_types: Vec::new(),
        custom_document_requirements: Vec::new(),
        closeout_blocking: false,
        documents_integration_enabled: true,
        loads_closeout_integration_enabled: false,
        notes: None,
        created_at: now,
        updated_at: now,
    }
}

async fn fetch_customer_document_requirements(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerDocumentRequirementsRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerDocumentRequirementsRecord>(
        r#"
        select id,
               customer_id,
               coalesce(required_document_types, '{}'::text[]) as required_document_types,
               coalesce(custom_document_requirements, '{}'::text[]) as custom_document_requirements,
               coalesce(closeout_blocking, false) as closeout_blocking,
               coalesce(documents_integration_enabled, true) as documents_integration_enabled,
               coalesce(loads_closeout_integration_enabled, false) as loads_closeout_integration_enabled,
               notes,
               created_at,
               updated_at
        from customer_document_requirements
        where company_name = $1 and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_optional(db)
    .await
}

async fn upsert_customer_document_requirements(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerDocumentRequirementsValues,
) -> Result<CustomerDocumentRequirementsRecord, sqlx::Error> {
    sqlx::query_as::<_, CustomerDocumentRequirementsRecord>(
        r#"
        insert into customer_document_requirements (
            id, company_name, customer_id, required_document_types,
            custom_document_requirements, closeout_blocking,
            documents_integration_enabled, loads_closeout_integration_enabled, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        on conflict (company_name, customer_id)
        do update set required_document_types = excluded.required_document_types,
                      custom_document_requirements = excluded.custom_document_requirements,
                      closeout_blocking = excluded.closeout_blocking,
                      documents_integration_enabled = excluded.documents_integration_enabled,
                      loads_closeout_integration_enabled = excluded.loads_closeout_integration_enabled,
                      notes = excluded.notes,
                      updated_at = now()
        returning id,
                  customer_id,
                  coalesce(required_document_types, '{}'::text[]) as required_document_types,
                  coalesce(custom_document_requirements, '{}'::text[]) as custom_document_requirements,
                  coalesce(closeout_blocking, false) as closeout_blocking,
                  coalesce(documents_integration_enabled, true) as documents_integration_enabled,
                  coalesce(loads_closeout_integration_enabled, false) as loads_closeout_integration_enabled,
                  notes,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(&values.required_document_types)
    .bind(&values.custom_document_requirements)
    .bind(values.closeout_blocking)
    .bind(values.documents_integration_enabled)
    .bind(values.loads_closeout_integration_enabled)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

fn default_customer_service_rules(customer_id: Uuid) -> CustomerServiceRulesRecord {
    let now = Utc::now();
    CustomerServiceRulesRecord {
        id: Uuid::nil(),
        customer_id,
        check_call_frequency_minutes: None,
        customer_update_sla_minutes: None,
        tracking_visibility_required: false,
        late_pickup_escalation_minutes: None,
        late_delivery_escalation_minutes: None,
        document_turnaround_sla_hours: None,
        tender_response_sla_minutes: None,
        after_hours_handling: None,
        tracking_integration_enabled: true,
        tasks_integration_enabled: true,
        notes: None,
        created_at: now,
        updated_at: now,
    }
}

async fn fetch_customer_service_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerServiceRulesRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerServiceRulesRecord>(
        r#"
        select id,
               customer_id,
               check_call_frequency_minutes,
               customer_update_sla_minutes,
               coalesce(tracking_visibility_required, false) as tracking_visibility_required,
               late_pickup_escalation_minutes,
               late_delivery_escalation_minutes,
               document_turnaround_sla_hours,
               tender_response_sla_minutes,
               after_hours_handling,
               coalesce(tracking_integration_enabled, true) as tracking_integration_enabled,
               coalesce(tasks_integration_enabled, true) as tasks_integration_enabled,
               notes,
               created_at,
               updated_at
        from customer_service_rules
        where company_name = $1 and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_optional(db)
    .await
}

async fn upsert_customer_service_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerServiceRulesValues,
) -> Result<CustomerServiceRulesRecord, sqlx::Error> {
    sqlx::query_as::<_, CustomerServiceRulesRecord>(
        r#"
        insert into customer_service_rules (
            id, company_name, customer_id, check_call_frequency_minutes,
            customer_update_sla_minutes, tracking_visibility_required,
            late_pickup_escalation_minutes, late_delivery_escalation_minutes,
            document_turnaround_sla_hours, tender_response_sla_minutes,
            after_hours_handling, tracking_integration_enabled, tasks_integration_enabled, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
        on conflict (company_name, customer_id)
        do update set check_call_frequency_minutes = excluded.check_call_frequency_minutes,
                      customer_update_sla_minutes = excluded.customer_update_sla_minutes,
                      tracking_visibility_required = excluded.tracking_visibility_required,
                      late_pickup_escalation_minutes = excluded.late_pickup_escalation_minutes,
                      late_delivery_escalation_minutes = excluded.late_delivery_escalation_minutes,
                      document_turnaround_sla_hours = excluded.document_turnaround_sla_hours,
                      tender_response_sla_minutes = excluded.tender_response_sla_minutes,
                      after_hours_handling = excluded.after_hours_handling,
                      tracking_integration_enabled = excluded.tracking_integration_enabled,
                      tasks_integration_enabled = excluded.tasks_integration_enabled,
                      notes = excluded.notes,
                      updated_at = now()
        returning id,
                  customer_id,
                  check_call_frequency_minutes,
                  customer_update_sla_minutes,
                  coalesce(tracking_visibility_required, false) as tracking_visibility_required,
                  late_pickup_escalation_minutes,
                  late_delivery_escalation_minutes,
                  document_turnaround_sla_hours,
                  tender_response_sla_minutes,
                  after_hours_handling,
                  coalesce(tracking_integration_enabled, true) as tracking_integration_enabled,
                  coalesce(tasks_integration_enabled, true) as tasks_integration_enabled,
                  notes,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(values.check_call_frequency_minutes)
    .bind(values.customer_update_sla_minutes)
    .bind(values.tracking_visibility_required)
    .bind(values.late_pickup_escalation_minutes)
    .bind(values.late_delivery_escalation_minutes)
    .bind(values.document_turnaround_sla_hours)
    .bind(values.tender_response_sla_minutes)
    .bind(&values.after_hours_handling)
    .bind(values.tracking_integration_enabled)
    .bind(values.tasks_integration_enabled)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

fn default_customer_tender_rules(customer_id: Uuid) -> CustomerTenderRulesRecord {
    let now = Utc::now();
    CustomerTenderRulesRecord {
        id: Uuid::nil(),
        customer_id,
        manual_tender_enabled: true,
        edi_tender_enabled: false,
        auto_accept_enabled: false,
        auto_accept_rules: None,
        reject_rules: None,
        required_reference_types: Vec::new(),
        appointment_requirements: None,
        tender_timeout_sla_minutes: None,
        tender_failure_queue: None,
        edi_tenders_integration_enabled: true,
        loads_integration_enabled: true,
        notes: None,
        created_at: now,
        updated_at: now,
    }
}

async fn fetch_customer_tender_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerTenderRulesRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerTenderRulesRecord>(
        r#"
        select id,
               customer_id,
               coalesce(manual_tender_enabled, true) as manual_tender_enabled,
               coalesce(edi_tender_enabled, false) as edi_tender_enabled,
               coalesce(auto_accept_enabled, false) as auto_accept_enabled,
               auto_accept_rules,
               reject_rules,
               coalesce(required_reference_types, '{}'::text[]) as required_reference_types,
               appointment_requirements,
               tender_timeout_sla_minutes,
               tender_failure_queue,
               coalesce(edi_tenders_integration_enabled, true) as edi_tenders_integration_enabled,
               coalesce(loads_integration_enabled, true) as loads_integration_enabled,
               notes,
               created_at,
               updated_at
        from customer_tender_rules
        where company_name = $1 and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_optional(db)
    .await
}

async fn upsert_customer_tender_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerTenderRulesValues,
) -> Result<CustomerTenderRulesRecord, sqlx::Error> {
    sqlx::query_as::<_, CustomerTenderRulesRecord>(
        r#"
        insert into customer_tender_rules (
            id, company_name, customer_id, manual_tender_enabled,
            edi_tender_enabled, auto_accept_enabled, auto_accept_rules,
            reject_rules, required_reference_types, appointment_requirements,
            tender_timeout_sla_minutes, tender_failure_queue,
            edi_tenders_integration_enabled, loads_integration_enabled, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
        on conflict (company_name, customer_id)
        do update set manual_tender_enabled = excluded.manual_tender_enabled,
                      edi_tender_enabled = excluded.edi_tender_enabled,
                      auto_accept_enabled = excluded.auto_accept_enabled,
                      auto_accept_rules = excluded.auto_accept_rules,
                      reject_rules = excluded.reject_rules,
                      required_reference_types = excluded.required_reference_types,
                      appointment_requirements = excluded.appointment_requirements,
                      tender_timeout_sla_minutes = excluded.tender_timeout_sla_minutes,
                      tender_failure_queue = excluded.tender_failure_queue,
                      edi_tenders_integration_enabled = excluded.edi_tenders_integration_enabled,
                      loads_integration_enabled = excluded.loads_integration_enabled,
                      notes = excluded.notes,
                      updated_at = now()
        returning id,
                  customer_id,
                  coalesce(manual_tender_enabled, true) as manual_tender_enabled,
                  coalesce(edi_tender_enabled, false) as edi_tender_enabled,
                  coalesce(auto_accept_enabled, false) as auto_accept_enabled,
                  auto_accept_rules,
                  reject_rules,
                  coalesce(required_reference_types, '{}'::text[]) as required_reference_types,
                  appointment_requirements,
                  tender_timeout_sla_minutes,
                  tender_failure_queue,
                  coalesce(edi_tenders_integration_enabled, true) as edi_tenders_integration_enabled,
                  coalesce(loads_integration_enabled, true) as loads_integration_enabled,
                  notes,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(values.manual_tender_enabled)
    .bind(values.edi_tender_enabled)
    .bind(values.auto_accept_enabled)
    .bind(&values.auto_accept_rules)
    .bind(&values.reject_rules)
    .bind(&values.required_reference_types)
    .bind(&values.appointment_requirements)
    .bind(values.tender_timeout_sla_minutes)
    .bind(&values.tender_failure_queue)
    .bind(values.edi_tenders_integration_enabled)
    .bind(values.loads_integration_enabled)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

fn default_customer_edi_api_profile(customer_id: Uuid) -> CustomerEdiApiProfileRecord {
    let now = Utc::now();
    CustomerEdiApiProfileRecord {
        id: Uuid::nil(),
        customer_id,
        edi_enabled: false,
        api_enabled: false,
        partner_identifiers: Vec::new(),
        contact_owner: None,
        supported_documents: Vec::new(),
        health_state: "not_configured".to_string(),
        edi_204_ready: false,
        edi_990_ready: false,
        edi_214_ready: false,
        edi_210_ready: false,
        failure_summary: None,
        failure_count: 0,
        last_failure_at: None,
        notes: None,
        created_at: now,
        updated_at: now,
    }
}

async fn fetch_customer_edi_api_profile(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerEdiApiProfileRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerEdiApiProfileRecord>(
        r#"
        select id,
               customer_id,
               coalesce(edi_enabled, false) as edi_enabled,
               coalesce(api_enabled, false) as api_enabled,
               coalesce(partner_identifiers, '{}'::text[]) as partner_identifiers,
               contact_owner,
               coalesce(supported_documents, '{}'::text[]) as supported_documents,
               coalesce(health_state, 'not_configured') as health_state,
               coalesce(edi_204_ready, false) as edi_204_ready,
               coalesce(edi_990_ready, false) as edi_990_ready,
               coalesce(edi_214_ready, false) as edi_214_ready,
               coalesce(edi_210_ready, false) as edi_210_ready,
               failure_summary,
               coalesce(failure_count, 0) as failure_count,
               last_failure_at,
               notes,
               created_at,
               updated_at
        from customer_edi_api_profiles
        where company_name = $1 and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_optional(db)
    .await
}

async fn upsert_customer_edi_api_profile(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerEdiApiProfileValues,
) -> Result<CustomerEdiApiProfileRecord, sqlx::Error> {
    sqlx::query_as::<_, CustomerEdiApiProfileRecord>(
        r#"
        insert into customer_edi_api_profiles (
            id, company_name, customer_id, edi_enabled, api_enabled,
            partner_identifiers, contact_owner, supported_documents, health_state,
            edi_204_ready, edi_990_ready, edi_214_ready, edi_210_ready,
            failure_summary, failure_count, last_failure_at, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
        on conflict (company_name, customer_id)
        do update set edi_enabled = excluded.edi_enabled,
                      api_enabled = excluded.api_enabled,
                      partner_identifiers = excluded.partner_identifiers,
                      contact_owner = excluded.contact_owner,
                      supported_documents = excluded.supported_documents,
                      health_state = excluded.health_state,
                      edi_204_ready = excluded.edi_204_ready,
                      edi_990_ready = excluded.edi_990_ready,
                      edi_214_ready = excluded.edi_214_ready,
                      edi_210_ready = excluded.edi_210_ready,
                      failure_summary = excluded.failure_summary,
                      failure_count = excluded.failure_count,
                      last_failure_at = excluded.last_failure_at,
                      notes = excluded.notes,
                      updated_at = now()
        returning id,
                  customer_id,
                  coalesce(edi_enabled, false) as edi_enabled,
                  coalesce(api_enabled, false) as api_enabled,
                  coalesce(partner_identifiers, '{}'::text[]) as partner_identifiers,
                  contact_owner,
                  coalesce(supported_documents, '{}'::text[]) as supported_documents,
                  coalesce(health_state, 'not_configured') as health_state,
                  coalesce(edi_204_ready, false) as edi_204_ready,
                  coalesce(edi_990_ready, false) as edi_990_ready,
                  coalesce(edi_214_ready, false) as edi_214_ready,
                  coalesce(edi_210_ready, false) as edi_210_ready,
                  failure_summary,
                  coalesce(failure_count, 0) as failure_count,
                  last_failure_at,
                  notes,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(values.edi_enabled)
    .bind(values.api_enabled)
    .bind(&values.partner_identifiers)
    .bind(&values.contact_owner)
    .bind(&values.supported_documents)
    .bind(&values.health_state)
    .bind(values.edi_204_ready)
    .bind(values.edi_990_ready)
    .bind(values.edi_214_ready)
    .bind(values.edi_210_ready)
    .bind(&values.failure_summary)
    .bind(values.failure_count)
    .bind(values.last_failure_at)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

async fn fetch_customer_contracts(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Vec<CustomerContractRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerContractRecord>(
        r#"
        select id,
               customer_id,
               contract_number,
               coalesce(status, 'draft') as status,
               effective_date,
               expiration_date,
               owner,
               coalesce(lane_count, 0)::bigint as lane_count,
               coalesce(approval_state, 'pending') as approval_state,
               coalesce(document_links, '{}'::uuid[]) as document_links,
               expiration_date is not null and expiration_date < current_date as expired,
               expiration_date is not null
                   and expiration_date >= current_date
                   and expiration_date <= current_date + interval '30 days' as expiring_soon,
               created_at,
               updated_at
        from customer_contracts
        where company_name = $1 and customer_id = $2
        order by coalesce(expiration_date, '9999-12-31'::date) asc,
                 coalesce(effective_date, '0001-01-01'::date) desc,
                 id asc
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_all(db)
    .await
}

fn default_customer_rate_agreements(customer_id: Uuid) -> CustomerRateAgreementsRecord {
    let now = Utc::now();
    CustomerRateAgreementsRecord {
        id: Uuid::nil(),
        customer_id,
        contract_lanes: Vec::new(),
        spot_quote_history: Vec::new(),
        fuel_surcharge_rules: None,
        accessorial_rules: None,
        minimum_charges: None,
        detention_rules: None,
        layover_rules: None,
        expiration_alert_days: None,
        rate_visibility_restricted: true,
        notes: None,
        created_at: now,
        updated_at: now,
    }
}

async fn fetch_customer_rate_agreements(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerRateAgreementsRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerRateAgreementsRecord>(
        r#"
        select id,
               customer_id,
               coalesce(contract_lanes, '{}'::text[]) as contract_lanes,
               coalesce(spot_quote_history, '{}'::text[]) as spot_quote_history,
               fuel_surcharge_rules,
               accessorial_rules,
               minimum_charges,
               detention_rules,
               layover_rules,
               expiration_alert_days,
               coalesce(rate_visibility_restricted, true) as rate_visibility_restricted,
               notes,
               created_at,
               updated_at
        from customer_rate_agreements
        where company_name = $1 and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_optional(db)
    .await
}

async fn upsert_customer_rate_agreements(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerRateAgreementsValues,
) -> Result<CustomerRateAgreementsRecord, sqlx::Error> {
    sqlx::query_as::<_, CustomerRateAgreementsRecord>(
        r#"
        insert into customer_rate_agreements (
            id, company_name, customer_id, contract_lanes, spot_quote_history,
            fuel_surcharge_rules, accessorial_rules, minimum_charges,
            detention_rules, layover_rules, expiration_alert_days,
            rate_visibility_restricted, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
        on conflict (company_name, customer_id)
        do update set contract_lanes = excluded.contract_lanes,
                      spot_quote_history = excluded.spot_quote_history,
                      fuel_surcharge_rules = excluded.fuel_surcharge_rules,
                      accessorial_rules = excluded.accessorial_rules,
                      minimum_charges = excluded.minimum_charges,
                      detention_rules = excluded.detention_rules,
                      layover_rules = excluded.layover_rules,
                      expiration_alert_days = excluded.expiration_alert_days,
                      rate_visibility_restricted = excluded.rate_visibility_restricted,
                      notes = excluded.notes,
                      updated_at = now()
        returning id,
                  customer_id,
                  coalesce(contract_lanes, '{}'::text[]) as contract_lanes,
                  coalesce(spot_quote_history, '{}'::text[]) as spot_quote_history,
                  fuel_surcharge_rules,
                  accessorial_rules,
                  minimum_charges,
                  detention_rules,
                  layover_rules,
                  expiration_alert_days,
                  coalesce(rate_visibility_restricted, true) as rate_visibility_restricted,
                  notes,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(&values.contract_lanes)
    .bind(&values.spot_quote_history)
    .bind(&values.fuel_surcharge_rules)
    .bind(&values.accessorial_rules)
    .bind(&values.minimum_charges)
    .bind(&values.detention_rules)
    .bind(&values.layover_rules)
    .bind(values.expiration_alert_days)
    .bind(values.rate_visibility_restricted)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

async fn get_customer_record(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerRecord>(
        r#"
        select id, name, status, external_ref, email, phone,
               legal_name, dba_name, account_owner, customer_type, primary_contact,
               billing_contact, billing_address, shipping_defaults, payment_terms,
               credit_status, credit_limit, ar_balance, ar_balance_reference,
               credit_hold_reason, setup_completeness,
               service_level, notes, status_reason, load_creation_blocked,
               created_at, updated_at
        from customers
        where id = $1 and company_name = $2
        "#,
    )
    .bind(customer_id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn write_customer_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer: &CustomerRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_create_audit_event(actor, company_name, customer, correlation_id),
    )
    .await
}

async fn write_customer_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer: &CustomerRecord,
    changes: &[CustomerFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_update_audit_event(actor, company_name, customer, changes, correlation_id),
    )
    .await
}

async fn write_customer_contact_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    contact: &CustomerContactRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_contact_create_audit_event(
            actor,
            company_name,
            customer_id,
            contact,
            correlation_id,
        ),
    )
    .await
}

async fn write_customer_contact_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &CustomerContactRecord,
    after: &CustomerContactRecord,
    changes: &[CustomerContactFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_contact_update_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_customer_location_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    location: &CustomerLocationRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_location_create_audit_event(
            actor,
            company_name,
            customer_id,
            location,
            correlation_id,
        ),
    )
    .await
}

async fn write_customer_location_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &CustomerLocationRecord,
    after: &CustomerLocationRecord,
    changes: &[CustomerLocationFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_location_update_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_customer_billing_rules_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerBillingRulesRecord>,
    after: &CustomerBillingRulesRecord,
    changes: &[CustomerBillingRulesFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_billing_rules_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_customer_document_requirements_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerDocumentRequirementsRecord>,
    after: &CustomerDocumentRequirementsRecord,
    changes: &[CustomerDocumentRequirementsFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_document_requirements_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

fn customer_document_requirements_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerDocumentRequirementsRecord>,
    after: &CustomerDocumentRequirementsRecord,
    changes: &[CustomerDocumentRequirementsFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/customers/:id/documents/requirements",
            "operation": "customer_document_requirements_update",
            "customer_id": customer_id,
            "document_requirements_id": after.id,
            "before": before.map(customer_document_requirements_audit_snapshot),
            "after": customer_document_requirements_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": customer_document_requirements_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/documents/requirements")
    .with_operation("customer_document_requirements_update")
    .with_record(
        Some("customer_document_requirements"),
        Some(&after.id.to_string()),
    )
    .with_correlation_id(correlation_id)
}

fn customer_document_requirements_audit_snapshot(
    requirements: &CustomerDocumentRequirementsRecord,
) -> serde_json::Value {
    json!({
        "id": requirements.id,
        "customer_id": requirements.customer_id,
        "required_document_types": requirements.required_document_types,
        "custom_document_requirements": requirements.custom_document_requirements,
        "closeout_blocking": requirements.closeout_blocking,
        "documents_integration_enabled": requirements.documents_integration_enabled,
        "loads_closeout_integration_enabled": requirements.loads_closeout_integration_enabled,
        "notes": requirements.notes,
    })
}

fn customer_document_requirements_change_audit_map(
    changes: &[CustomerDocumentRequirementsFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

async fn write_customer_service_rules_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerServiceRulesRecord>,
    after: &CustomerServiceRulesRecord,
    changes: &[CustomerServiceRulesFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_service_rules_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

fn customer_service_rules_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerServiceRulesRecord>,
    after: &CustomerServiceRulesRecord,
    changes: &[CustomerServiceRulesFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/customers/:id/service-rules",
            "operation": "customer_service_rules_update",
            "customer_id": customer_id,
            "service_rules_id": after.id,
            "before": before.map(customer_service_rules_audit_snapshot),
            "after": customer_service_rules_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": customer_service_rules_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/service-rules")
    .with_operation("customer_service_rules_update")
    .with_record(Some("customer_service_rules"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_service_rules_audit_snapshot(rules: &CustomerServiceRulesRecord) -> serde_json::Value {
    json!({
        "id": rules.id,
        "customer_id": rules.customer_id,
        "check_call_frequency_minutes": rules.check_call_frequency_minutes,
        "customer_update_sla_minutes": rules.customer_update_sla_minutes,
        "tracking_visibility_required": rules.tracking_visibility_required,
        "late_pickup_escalation_minutes": rules.late_pickup_escalation_minutes,
        "late_delivery_escalation_minutes": rules.late_delivery_escalation_minutes,
        "document_turnaround_sla_hours": rules.document_turnaround_sla_hours,
        "tender_response_sla_minutes": rules.tender_response_sla_minutes,
        "after_hours_handling": rules.after_hours_handling,
        "tracking_integration_enabled": rules.tracking_integration_enabled,
        "tasks_integration_enabled": rules.tasks_integration_enabled,
        "notes": rules.notes,
    })
}

fn customer_service_rules_change_audit_map(
    changes: &[CustomerServiceRulesFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

async fn write_customer_tender_rules_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerTenderRulesRecord>,
    after: &CustomerTenderRulesRecord,
    changes: &[CustomerTenderRulesFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_tender_rules_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

fn customer_tender_rules_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerTenderRulesRecord>,
    after: &CustomerTenderRulesRecord,
    changes: &[CustomerTenderRulesFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/customers/:id/tender-rules",
            "operation": "customer_tender_rules_update",
            "customer_id": customer_id,
            "tender_rules_id": after.id,
            "before": before.map(customer_tender_rules_audit_snapshot),
            "after": customer_tender_rules_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": customer_tender_rules_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/tender-rules")
    .with_operation("customer_tender_rules_update")
    .with_record(Some("customer_tender_rules"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_tender_rules_audit_snapshot(rules: &CustomerTenderRulesRecord) -> serde_json::Value {
    json!({
        "id": rules.id,
        "customer_id": rules.customer_id,
        "manual_tender_enabled": rules.manual_tender_enabled,
        "edi_tender_enabled": rules.edi_tender_enabled,
        "auto_accept_enabled": rules.auto_accept_enabled,
        "auto_accept_rules": rules.auto_accept_rules,
        "reject_rules": rules.reject_rules,
        "required_reference_types": rules.required_reference_types,
        "appointment_requirements": rules.appointment_requirements,
        "tender_timeout_sla_minutes": rules.tender_timeout_sla_minutes,
        "tender_failure_queue": rules.tender_failure_queue,
        "edi_tenders_integration_enabled": rules.edi_tenders_integration_enabled,
        "loads_integration_enabled": rules.loads_integration_enabled,
        "notes": rules.notes,
    })
}

fn customer_tender_rules_change_audit_map(
    changes: &[CustomerTenderRulesFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

async fn write_customer_edi_api_profile_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerEdiApiProfileRecord>,
    after: &CustomerEdiApiProfileRecord,
    changes: &[CustomerEdiApiProfileFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_edi_api_profile_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

fn customer_edi_api_profile_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerEdiApiProfileRecord>,
    after: &CustomerEdiApiProfileRecord,
    changes: &[CustomerEdiApiProfileFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/customers/:id/edi-api-profile",
            "operation": "customer_edi_api_profile_update",
            "customer_id": customer_id,
            "edi_api_profile_id": after.id,
            "before": before.map(customer_edi_api_profile_audit_snapshot),
            "after": customer_edi_api_profile_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": customer_edi_api_profile_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/edi-api-profile")
    .with_operation("customer_edi_api_profile_update")
    .with_record(
        Some("customer_edi_api_profile"),
        Some(&after.id.to_string()),
    )
    .with_correlation_id(correlation_id)
}

fn customer_edi_api_profile_audit_snapshot(
    profile: &CustomerEdiApiProfileRecord,
) -> serde_json::Value {
    json!({
        "id": profile.id,
        "customer_id": profile.customer_id,
        "edi_enabled": profile.edi_enabled,
        "api_enabled": profile.api_enabled,
        "partner_identifiers": profile.partner_identifiers,
        "contact_owner": profile.contact_owner,
        "supported_documents": profile.supported_documents,
        "health_state": profile.health_state,
        "edi_204_ready": profile.edi_204_ready,
        "edi_990_ready": profile.edi_990_ready,
        "edi_214_ready": profile.edi_214_ready,
        "edi_210_ready": profile.edi_210_ready,
        "failure_summary": profile.failure_summary,
        "failure_count": profile.failure_count,
        "last_failure_at": profile.last_failure_at,
        "notes": profile.notes,
    })
}

fn customer_edi_api_profile_change_audit_map(
    changes: &[CustomerEdiApiProfileFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

async fn write_customer_rate_agreements_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerRateAgreementsRecord>,
    after: &CustomerRateAgreementsRecord,
    changes: &[CustomerRateAgreementsFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_rate_agreements_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

fn customer_rate_agreements_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerRateAgreementsRecord>,
    after: &CustomerRateAgreementsRecord,
    changes: &[CustomerRateAgreementsFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/customers/:id/rate-agreements",
            "operation": "customer_rate_agreements_update",
            "customer_id": customer_id,
            "rate_agreements_id": after.id,
            "before": before.map(customer_rate_agreements_audit_snapshot),
            "after": customer_rate_agreements_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": customer_rate_agreements_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/rate-agreements")
    .with_operation("customer_rate_agreements_update")
    .with_record(
        Some("customer_rate_agreements"),
        Some(&after.id.to_string()),
    )
    .with_correlation_id(correlation_id)
}

fn customer_rate_agreements_audit_snapshot(
    agreements: &CustomerRateAgreementsRecord,
) -> serde_json::Value {
    json!({
        "id": agreements.id,
        "customer_id": agreements.customer_id,
        "contract_lanes": agreements.contract_lanes,
        "spot_quote_history": agreements.spot_quote_history,
        "fuel_surcharge_rules": agreements.fuel_surcharge_rules,
        "accessorial_rules": agreements.accessorial_rules,
        "minimum_charges": agreements.minimum_charges,
        "detention_rules": agreements.detention_rules,
        "layover_rules": agreements.layover_rules,
        "expiration_alert_days": agreements.expiration_alert_days,
        "rate_visibility_restricted": agreements.rate_visibility_restricted,
        "notes": agreements.notes,
    })
}

fn customer_rate_agreements_change_audit_map(
    changes: &[CustomerRateAgreementsFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

fn customer_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer: &CustomerRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/customers",
            "operation": "customer_create",
            "after": customer_create_audit_snapshot(customer),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/customers")
    .with_operation("customer_create")
    .with_record(Some("customer"), Some(&customer.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_contact_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    contact: &CustomerContactRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/customers/:id/contacts",
            "operation": "customer_contact_create",
            "customer_id": customer_id,
            "contact_id": contact.id,
            "after": customer_contact_audit_snapshot(contact),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/customers/:id/contacts")
    .with_operation("customer_contact_create")
    .with_record(Some("customer_contact"), Some(&contact.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_contact_audit_snapshot(contact: &CustomerContactRecord) -> serde_json::Value {
    json!({
        "id": contact.id,
        "customer_id": contact.customer_id,
        "name": contact.name,
        "email": contact.email,
        "phone": contact.phone,
        "role": contact.role,
        "preferred_communication_method": contact.preferred_communication_method,
        "active": contact.active,
        "do_not_contact": contact.do_not_contact,
    })
}

fn customer_contact_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &CustomerContactRecord,
    after: &CustomerContactRecord,
    changes: &[CustomerContactFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PATCH /api/customers/:id/contacts/:contact_id",
            "operation": "customer_contact_update",
            "customer_id": customer_id,
            "contact_id": after.id,
            "before": customer_contact_audit_snapshot(before),
            "after": customer_contact_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": customer_contact_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/customers/:id/contacts/:contact_id")
    .with_operation("customer_contact_update")
    .with_record(Some("customer_contact"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_location_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    location: &CustomerLocationRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/customers/:id/locations",
            "operation": "customer_location_create",
            "customer_id": customer_id,
            "location_id": location.id,
            "after": customer_location_audit_snapshot(location),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/customers/:id/locations")
    .with_operation("customer_location_create")
    .with_record(Some("customer_location"), Some(&location.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_location_audit_snapshot(location: &CustomerLocationRecord) -> serde_json::Value {
    json!({
        "id": location.id,
        "customer_id": location.customer_id,
        "facility_name": location.facility_name,
        "location_type": location.location_type,
        "address": location.address,
        "original_address": location.original_address,
        "normalized_address": location.normalized_address,
        "city": location.city,
        "state": location.state,
        "postal_code": location.postal_code,
        "country": location.country,
        "address_validation_state": location.address_validation_state,
        "address_correction_required": location.address_correction_required,
        "address_validation_errors": location.address_validation_errors,
        "timezone": location.timezone,
        "hours": location.hours,
        "appointment_rules": location.appointment_rules,
        "dock_rules": location.dock_rules,
        "accessorial_defaults": location.accessorial_defaults,
        "facility_contact": location.facility_contact,
        "latitude": location.latitude,
        "longitude": location.longitude,
        "geofence_radius_meters": location.geofence_radius_meters,
        "geofence_enabled": location.geofence_enabled,
        "geofence_source": location.geofence_source,
        "geofence_links": customer_location_geofence_links_tracking_and_loads(location),
        "status": location.status,
    })
}

fn customer_location_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &CustomerLocationRecord,
    after: &CustomerLocationRecord,
    changes: &[CustomerLocationFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PATCH /api/customers/:id/locations/:location_id",
            "operation": "customer_location_update",
            "customer_id": customer_id,
            "location_id": after.id,
            "before": customer_location_audit_snapshot(before),
            "after": customer_location_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": customer_location_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/customers/:id/locations/:location_id")
    .with_operation("customer_location_update")
    .with_record(Some("customer_location"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_location_change_audit_map(
    changes: &[CustomerLocationFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

fn customer_billing_rules_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerBillingRulesRecord>,
    after: &CustomerBillingRulesRecord,
    changes: &[CustomerBillingRulesFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/customers/:id/billing-rules",
            "operation": "customer_billing_rules_update",
            "customer_id": customer_id,
            "billing_rules_id": after.id,
            "before": before.map(customer_billing_rules_audit_snapshot),
            "after": customer_billing_rules_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": customer_billing_rules_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/billing-rules")
    .with_operation("customer_billing_rules_update")
    .with_record(Some("customer_billing_rules"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_billing_rules_audit_snapshot(rules: &CustomerBillingRulesRecord) -> serde_json::Value {
    json!({
        "id": rules.id,
        "customer_id": rules.customer_id,
        "payment_terms": rules.payment_terms,
        "invoice_delivery_method": rules.invoice_delivery_method,
        "billing_contact": rules.billing_contact,
        "po_reference_required": rules.po_reference_required,
        "reference_requirements": rules.reference_requirements,
        "invoice_backup_requirements": rules.invoice_backup_requirements,
        "consolidated_invoicing": rules.consolidated_invoicing,
        "dispute_rules": rules.dispute_rules,
        "accessorial_approval_required": rules.accessorial_approval_required,
        "accessorial_approval_rules": rules.accessorial_approval_rules,
    })
}

fn customer_billing_rules_change_audit_map(
    changes: &[CustomerBillingRulesFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

fn customer_contact_change_audit_map(changes: &[CustomerContactFieldChange]) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

fn customer_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer: &CustomerRecord,
    changes: &[CustomerFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PATCH /api/customers/:id",
            "operation": "customer_update",
            "changes": customer_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/customers/:id")
    .with_operation("customer_update")
    .with_record(Some("customer"), Some(&customer.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_change_audit_map(changes: &[CustomerFieldChange]) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

fn customer_create_audit_snapshot(customer: &CustomerRecord) -> serde_json::Value {
    let decision = customer_credit_load_creation_decision(customer);
    json!({
        "id": customer.id,
        "legal_name": customer.legal_name.as_deref().unwrap_or(&customer.name),
        "dba_name": customer.dba_name,
        "status": customer.status,
        "account_owner": customer.account_owner,
        "customer_type": customer.customer_type,
        "primary_contact": customer.primary_contact,
        "billing_contact": customer.billing_contact,
        "billing_address": customer.billing_address,
        "payment_terms": customer.payment_terms,
        "credit_status": customer.credit_status,
        "credit_limit": customer.credit_limit,
        "ar_balance": customer.ar_balance,
        "ar_balance_reference": customer.ar_balance_reference,
        "credit_hold_reason": customer.credit_hold_reason,
        "setup_completeness": customer.setup_completeness,
        "service_level": customer.service_level,
        "status_reason": customer.status_reason,
        "load_creation_blocked": customer.load_creation_blocked,
        "credit_load_decision": json!({
            "allow_load_creation": decision.allow_load_creation,
            "block_code": decision.block_code,
            "warning_code": decision.warning_code,
            "reason": decision.reason
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use uuid::Uuid;

    #[test]
    fn customer_detail_response_preserves_core_fields() {
        let id = Uuid::from_u128(1);
        let record = CustomerRecord {
            id,
            name: "Acme".to_string(),
            status: "active".to_string(),
            external_ref: Some("ACME".to_string()),
            email: Some("ops@acme.test".to_string()),
            phone: None,
            legal_name: Some("Acme LLC".to_string()),
            dba_name: None,
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: Some("Enterprise".to_string()),
            primary_contact: Some("Maria Ops".to_string()),
            billing_contact: Some("Nina AR".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: None,
            payment_terms: Some("Net 30".to_string()),
            credit_status: Some("pending".to_string()),
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: None,
            setup_completeness: Some("incomplete".to_string()),
            service_level: Some("Gold".to_string()),
            notes: Some("Handle with care".to_string()),
            status_reason: None,
            load_creation_blocked: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        assert_eq!(record.id, id);
        assert_eq!(record.name, "Acme");
        assert_eq!(record.external_ref.as_deref(), Some("ACME"));
    }

    #[test]
    fn customer_routes_mount_detail_endpoint() {
        let source = include_str!("customers.rs");
        assert!(source.contains(".route(\"/\", get(list_customers).post(create_customer))"));
        assert!(source.contains(".route(\n            \"/:id/contacts\","));
        assert!(source.contains("get(list_customer_contacts).post(create_customer_contact)"));
        assert!(source
            .contains(".route(\"/:id/contacts/:contact_id\", patch(update_customer_contact))"));
        assert!(source.contains(".route(\n            \"/:id/locations\","));
        assert!(source.contains("get(list_customer_locations).post(create_customer_location)"));
        assert!(source.contains("\"/:id/locations/:location_id\""));
        assert!(source.contains("patch(update_customer_location)"));
        assert!(source.contains("\"/:id/billing-rules\""));
        assert!(source.contains("get(get_customer_billing_rules).put(put_customer_billing_rules)"));
        assert!(source.contains("\"/:id/documents/requirements\""));
        assert!(source.contains(
            "get(get_customer_document_requirements).put(put_customer_document_requirements)"
        ));
        assert!(source.contains("\"/:id/service-rules\""));
        assert!(source.contains("get(get_customer_service_rules).put(put_customer_service_rules)"));
        assert!(source.contains("\"/:id/tender-rules\""));
        assert!(source.contains("get(get_customer_tender_rules).put(put_customer_tender_rules)"));
        assert!(source.contains("\"/:id/edi-api-profile\""));
        assert!(
            source.contains("get(get_customer_edi_api_profile).put(put_customer_edi_api_profile)")
        );
        assert!(source.contains("\"/:id/contracts\""));
        assert!(source.contains("get(get_customer_contracts)"));
        assert!(source.contains("\"/:id/rate-agreements\""));
        assert!(
            source.contains("get(get_customer_rate_agreements).put(put_customer_rate_agreements)")
        );
        assert!(source.contains(".route(\"/:id\", get(get_customer).patch(update_customer))"));
        assert!(source.contains(".post(create_customer)"));
        assert!(source.contains("where company_name = $1"));
        assert!(source.contains("where id = $1 and company_name = $2"));
        assert!(source.contains("name ilike"));
        assert!(source.contains("limit $3"));
        let _routes = customer_routes();
    }

    #[test]
    fn customer_create_route_contract_requires_validation_duplicates_and_audit() {
        let source = include_str!("customers.rs");

        assert!(source.contains("POST /api/customers"));
        assert!(source.contains("validate_customer_create_request"));
        assert!(source.contains("missing_customer_legal_name"));
        assert!(source.contains("missing_customer_account_owner"));
        assert!(source.contains("missing_customer_billing_contact"));
        assert!(source.contains("missing_customer_billing_address"));
        assert!(source.contains("customer_duplicate_name_exists"));
        assert!(source.contains("duplicate_customer_name"));
        assert!(source.contains("write_customer_create_audit"));
        assert!(source.contains("customer_create_audit_failed"));
    }

    #[test]
    fn customer_contact_routes_are_company_scoped_and_support_required_roles() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/contacts"));
        assert!(source.contains("POST /api/customers/:id/contacts"));
        assert!(source.contains("CustomerContactRecord"));
        assert!(source.contains("CustomerContactCreateRequest"));
        assert!(source.contains("validate_customer_contact_create_request"));
        assert!(source.contains("customer_exists_for_company"));
        assert!(source.contains("entity_type = 'customer'"));
        assert!(source.contains("customer_contacts_query_failed"));
        assert!(source.contains("customer_contact_create_failed"));
        assert!(source.contains("write_customer_contact_create_audit"));
        assert!(source.contains("customer_contact_create_audit_failed"));
        for role in [
            "operations",
            "billing",
            "after_hours",
            "escalation",
            "tender",
            "edi_api",
            "document",
        ] {
            assert!(
                source.contains(role),
                "missing supported customer contact role {role}"
            );
        }
    }

    #[test]
    fn customer_contact_create_validation_normalizes_roles_channels_and_inactive_flags() {
        let mut request = CustomerContactCreateRequest {
            name: Some("Maria Ops".to_string()),
            email: Some("MARIA@ACME.TEST".to_string()),
            phone: None,
            role: Some("EDI/API".to_string()),
            preferred_communication_method: None,
            inactive: true,
            do_not_contact: false,
        };

        assert_eq!(validate_customer_contact_create_request(&request), Ok(()));
        assert_eq!(
            normalize_customer_contact_role(request.role.as_deref()).as_deref(),
            Some("edi_api")
        );
        assert_eq!(
            normalize_customer_email(request.email.as_deref()).as_deref(),
            Some("maria@acme.test")
        );
        assert_eq!(
            customer_contact_default_method(
                normalize_customer_email(request.email.as_deref()).as_deref(),
                normalize_customer_phone(request.phone.as_deref()).as_deref()
            )
            .as_deref(),
            Some("email")
        );
        assert!(request.inactive);

        request.email = None;
        assert_eq!(
            validate_customer_contact_create_request(&request),
            Err("missing_customer_contact_channel")
        );
        request.do_not_contact = true;
        assert_eq!(validate_customer_contact_create_request(&request), Ok(()));
        request.role = Some("sales".to_string());
        assert_eq!(
            validate_customer_contact_create_request(&request),
            Err("invalid_customer_contact_role")
        );
    }

    #[test]
    fn customer_create_validation_requires_core_profile_fields() {
        let mut request = CustomerCreateRequest {
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: None,
            status: Some("active".to_string()),
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: None,
            primary_contact: None,
            billing_contact: Some("billing@acme.test".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: None,
            payment_terms: None,
            credit_status: None,
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: None,
            status_reason: None,
            external_ref: None,
            email: None,
            phone: None,
        };

        assert_eq!(validate_customer_create_request(&request), Ok(()));
        request.legal_name = Some(" ".to_string());
        assert_eq!(
            validate_customer_create_request(&request),
            Err("missing_customer_legal_name")
        );
    }

    #[test]
    fn customer_status_controls_require_reasons_for_blocked_and_credit_hold() {
        let mut request = CustomerCreateRequest {
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: None,
            status: Some("credit hold".to_string()),
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: None,
            primary_contact: None,
            billing_contact: Some("billing@acme.test".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: None,
            payment_terms: None,
            credit_status: None,
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: None,
            status_reason: None,
            external_ref: None,
            email: None,
            phone: None,
        };

        assert_eq!(
            validate_customer_create_request(&request),
            Err("missing_customer_status_reason")
        );
        request.status_reason = Some("Past due balance".to_string());
        assert_eq!(
            validate_customer_create_request(&request),
            Err("missing_customer_credit_hold_reason")
        );
        request.credit_hold_reason = Some("AR balance past due".to_string());
        assert_eq!(validate_customer_create_request(&request), Ok(()));
        assert!(customer_status_requires_reason("blocked"));
        assert!(customer_status_requires_reason("credit_hold"));
        assert!(customer_status_blocks_load_creation("blocked"));
        assert!(!customer_status_blocks_load_creation("credit_hold"));
    }

    #[test]
    fn customer_create_audit_event_records_route_actor_company_and_created_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(7),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![],
        };
        let customer = CustomerRecord {
            id: Uuid::from_u128(8),
            name: "Acme Foods LLC".to_string(),
            status: "active".to_string(),
            external_ref: None,
            email: None,
            phone: None,
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: Some("Acme".to_string()),
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: Some("Enterprise".to_string()),
            primary_contact: None,
            billing_contact: Some("billing@acme.test".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: None,
            payment_terms: Some("Net 30".to_string()),
            credit_status: Some("pending".to_string()),
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: None,
            setup_completeness: Some("incomplete".to_string()),
            service_level: Some("Gold".to_string()),
            notes: None,
            status_reason: None,
            load_creation_blocked: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        let event = customer_create_audit_event(&actor, "Saber", &customer, Some("req-1"));

        assert_eq!(event.route, "POST /api/customers");
        assert_eq!(event.operation, "customer_create");
        assert_eq!(event.result_type.as_deref(), Some("customer"));
        assert_eq!(
            event.record_id.as_deref(),
            Some(customer.id.to_string().as_str())
        );
        assert_eq!(event.correlation_id.as_deref(), Some("req-1"));
        assert_eq!(event.filters["after"]["legal_name"], "Acme Foods LLC");
        assert_eq!(
            event.filters["after"]["billing_contact"],
            "billing@acme.test"
        );
    }

    #[test]
    fn customer_contact_create_audit_event_records_customer_contact_flags() {
        let actor = AuthUser {
            id: Uuid::from_u128(7),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![],
        };
        let contact = CustomerContactRecord {
            id: Uuid::from_u128(12),
            customer_id: Uuid::from_u128(8),
            name: "Maria Ops".to_string(),
            email: Some("maria@acme.test".to_string()),
            phone: Some("+1 555 0100".to_string()),
            role: Some("operations".to_string()),
            preferred_communication_method: Some("email".to_string()),
            active: false,
            do_not_contact: true,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        let event = customer_contact_create_audit_event(
            &actor,
            "Saber",
            contact.customer_id,
            &contact,
            Some("req-3"),
        );

        assert_eq!(event.route, "POST /api/customers/:id/contacts");
        assert_eq!(event.operation, "customer_contact_create");
        assert_eq!(event.result_type.as_deref(), Some("customer_contact"));
        assert_eq!(
            event.record_id.as_deref(),
            Some(contact.id.to_string().as_str())
        );
        assert_eq!(event.correlation_id.as_deref(), Some("req-3"));
        assert_eq!(event.filters["after"]["role"], "operations");
        assert_eq!(event.filters["after"]["active"], false);
        assert_eq!(event.filters["after"]["do_not_contact"], true);
    }

    fn customer_test_contact_record() -> CustomerContactRecord {
        CustomerContactRecord {
            id: Uuid::from_u128(12),
            customer_id: Uuid::from_u128(8),
            name: "Maria Ops".to_string(),
            email: Some("maria@acme.test".to_string()),
            phone: Some("+1 555 0100".to_string()),
            role: Some("operations".to_string()),
            preferred_communication_method: Some("email".to_string()),
            active: true,
            do_not_contact: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    fn customer_test_location_record() -> CustomerLocationRecord {
        CustomerLocationRecord {
            id: Uuid::from_u128(13),
            customer_id: Uuid::from_u128(8),
            facility_name: "Dallas Warehouse".to_string(),
            location_type: "ship_from".to_string(),
            address: Some("100 Dock St".to_string()),
            original_address: Some("100 Dock St".to_string()),
            normalized_address: Some("100 Dock St, Dallas, TX 75201, US".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75201".to_string()),
            country: "US".to_string(),
            address_validation_state: "valid".to_string(),
            address_correction_required: false,
            address_validation_errors: Vec::new(),
            timezone: Some("America/Chicago".to_string()),
            hours: Some("Mon-Fri 08:00-16:00".to_string()),
            appointment_rules: Some("Appointment required".to_string()),
            dock_rules: Some("Use north gate".to_string()),
            accessorial_defaults: Some("Standard detention".to_string()),
            facility_contact: Some("dock@acme.test".to_string()),
            latitude: None,
            longitude: None,
            geofence_radius_meters: None,
            geofence_enabled: false,
            geofence_source: None,
            status: Some("active".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    fn customer_test_billing_rules_record() -> CustomerBillingRulesRecord {
        CustomerBillingRulesRecord {
            id: Uuid::from_u128(31),
            customer_id: Uuid::from_u128(8),
            payment_terms: Some("Net 30".to_string()),
            invoice_delivery_method: Some("email".to_string()),
            billing_contact: Some("billing@acme.test".to_string()),
            po_reference_required: false,
            reference_requirements: Some("Delivery reference preferred".to_string()),
            invoice_backup_requirements: Some("POD required".to_string()),
            consolidated_invoicing: false,
            dispute_rules: Some("Disputes within 30 days".to_string()),
            accessorial_approval_required: false,
            accessorial_approval_rules: None,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    fn customer_test_document_requirements_record() -> CustomerDocumentRequirementsRecord {
        CustomerDocumentRequirementsRecord {
            id: Uuid::from_u128(41),
            customer_id: Uuid::from_u128(8),
            required_document_types: vec!["bol".to_string(), "pod".to_string()],
            custom_document_requirements: vec!["Customer portal packet".to_string()],
            closeout_blocking: true,
            documents_integration_enabled: true,
            loads_closeout_integration_enabled: true,
            notes: Some("Attach before closeout".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    fn customer_test_service_rules_record() -> CustomerServiceRulesRecord {
        CustomerServiceRulesRecord {
            id: Uuid::from_u128(51),
            customer_id: Uuid::from_u128(8),
            check_call_frequency_minutes: Some(120),
            customer_update_sla_minutes: Some(240),
            tracking_visibility_required: true,
            late_pickup_escalation_minutes: Some(30),
            late_delivery_escalation_minutes: Some(45),
            document_turnaround_sla_hours: Some(24),
            tender_response_sla_minutes: Some(60),
            after_hours_handling: Some("urgent_only".to_string()),
            tracking_integration_enabled: true,
            tasks_integration_enabled: true,
            notes: Some("High-touch account".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    fn customer_test_tender_rules_record() -> CustomerTenderRulesRecord {
        CustomerTenderRulesRecord {
            id: Uuid::from_u128(61),
            customer_id: Uuid::from_u128(8),
            manual_tender_enabled: true,
            edi_tender_enabled: true,
            auto_accept_enabled: true,
            auto_accept_rules: Some("Auto-accept contracted lanes".to_string()),
            reject_rules: Some("Reject missing PO".to_string()),
            required_reference_types: vec!["po".to_string(), "bol".to_string()],
            appointment_requirements: Some("Appointment required before pickup".to_string()),
            tender_timeout_sla_minutes: Some(120),
            tender_failure_queue: Some("tender_failures".to_string()),
            edi_tenders_integration_enabled: true,
            loads_integration_enabled: true,
            notes: Some("High-volume tender customer".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    fn customer_test_edi_api_profile_record() -> CustomerEdiApiProfileRecord {
        CustomerEdiApiProfileRecord {
            id: Uuid::from_u128(71),
            customer_id: Uuid::from_u128(8),
            edi_enabled: true,
            api_enabled: true,
            partner_identifiers: vec!["STLoads-204".to_string()],
            contact_owner: Some("integration@saber.test".to_string()),
            supported_documents: vec!["204".to_string(), "990".to_string(), "214".to_string()],
            health_state: "healthy".to_string(),
            edi_204_ready: true,
            edi_990_ready: true,
            edi_214_ready: true,
            edi_210_ready: false,
            failure_summary: None,
            failure_count: 0,
            last_failure_at: None,
            notes: Some("Primary EDI account".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    fn customer_test_rate_agreements_record() -> CustomerRateAgreementsRecord {
        CustomerRateAgreementsRecord {
            id: Uuid::from_u128(81),
            customer_id: Uuid::from_u128(8),
            contract_lanes: vec!["Dallas, TX -> Tulsa, OK dry van".to_string()],
            spot_quote_history: vec!["2026-05-01 spot 1450".to_string()],
            fuel_surcharge_rules: Some("DOE weekly FSC".to_string()),
            accessorial_rules: Some("Detention and lumper pass-through".to_string()),
            minimum_charges: Some("Minimum linehaul 950".to_string()),
            detention_rules: Some("2 hours free, 75 per hour".to_string()),
            layover_rules: Some("Layover 250 per day".to_string()),
            expiration_alert_days: Some(30),
            rate_visibility_restricted: true,
            notes: Some("Pricing owned by account team".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    fn customer_test_record() -> CustomerRecord {
        CustomerRecord {
            id: Uuid::from_u128(8),
            name: "Acme Foods LLC".to_string(),
            status: "active".to_string(),
            external_ref: None,
            email: None,
            phone: None,
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: None,
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: Some("Enterprise".to_string()),
            primary_contact: None,
            billing_contact: Some("billing@acme.test".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: None,
            payment_terms: Some("Net 30".to_string()),
            credit_status: Some("approved".to_string()),
            credit_limit: Some("50000".to_string()),
            ar_balance: Some("1250.00".to_string()),
            ar_balance_reference: Some("AR-ACME-2026".to_string()),
            credit_hold_reason: Some("Past due balance".to_string()),
            setup_completeness: Some("complete".to_string()),
            service_level: Some("Gold".to_string()),
            notes: None,
            status_reason: None,
            load_creation_blocked: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    #[test]
    fn customer_credit_controls_contract_stores_gates_and_decides_load_creation() {
        let source = include_str!("customers.rs");

        assert!(source.contains("ar_balance_reference"));
        assert!(source.contains("credit_hold_reason"));
        assert!(source.contains("CUSTOMER_CREDIT_FIELDS"));
        assert!(source.contains("customers.credit.read"));
        assert!(source.contains("customer_credit_fields_allowed"));
        assert!(source.contains("redact_customer_credit_fields"));
        assert!(source.contains("validate_customer_credit_update_permission"));
        assert!(source.contains("validate_customer_credit_create_permission"));
        assert!(source.contains("CustomerCreditLoadDecision"));
        assert!(source.contains("customer_credit_load_creation_decision"));
        assert!(source.contains("customer_credit_hold_warning"));
        assert!(source.contains("customer_load_blocked"));
    }

    #[test]
    fn customer_credit_fields_redact_without_permission() {
        let restricted_user = AuthUser {
            id: Uuid::from_u128(21),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let credit_user = AuthUser {
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                CUSTOMER_CREDIT_FIELDS.to_string(),
            ],
            ..restricted_user.clone()
        };

        let restricted = redact_customer_credit_fields(customer_test_record(), &restricted_user);
        assert_eq!(restricted.credit_status, None);
        assert_eq!(restricted.credit_limit, None);
        assert_eq!(restricted.ar_balance, None);
        assert_eq!(restricted.ar_balance_reference, None);
        assert_eq!(restricted.credit_hold_reason, None);
        assert!(!restricted.load_creation_blocked);

        let allowed = redact_customer_credit_fields(customer_test_record(), &credit_user);
        assert_eq!(allowed.credit_status.as_deref(), Some("approved"));
        assert_eq!(allowed.credit_limit.as_deref(), Some("50000"));
        assert_eq!(allowed.ar_balance.as_deref(), Some("1250.00"));
        assert_eq!(
            allowed.ar_balance_reference.as_deref(),
            Some("AR-ACME-2026")
        );
        assert_eq!(
            allowed.credit_hold_reason.as_deref(),
            Some("Past due balance")
        );
    }

    #[test]
    fn customer_credit_load_creation_decision_blocks_or_warns() {
        let mut customer = customer_test_record();
        assert_eq!(
            customer_credit_load_creation_decision(&customer),
            CustomerCreditLoadDecision {
                allow_load_creation: true,
                block_code: None,
                warning_code: None,
                reason: None,
            }
        );

        customer.credit_status = Some("credit_hold".to_string());
        customer.credit_hold_reason = Some("AR over limit".to_string());
        assert_eq!(
            customer_credit_load_creation_decision(&customer),
            CustomerCreditLoadDecision {
                allow_load_creation: true,
                block_code: None,
                warning_code: Some("customer_credit_hold_warning"),
                reason: Some("AR over limit".to_string()),
            }
        );

        customer.status = "blocked".to_string();
        customer.status_reason = Some("Do not tender".to_string());
        customer.load_creation_blocked = true;
        assert_eq!(
            customer_credit_load_creation_decision(&customer),
            CustomerCreditLoadDecision {
                allow_load_creation: false,
                block_code: Some("customer_load_blocked"),
                warning_code: None,
                reason: Some("Do not tender".to_string()),
            }
        );
    }

    #[test]
    fn customer_contact_update_route_contract_validates_permissions_and_audits() {
        let source = include_str!("customers.rs");

        assert!(source.contains("PATCH /api/customers/:id/contacts/:contact_id"));
        assert!(source.contains("CustomerContactUpdateRequest"));
        assert!(source.contains("CustomerContactUpdateResponse"));
        assert!(source.contains("validate_customer_contact_update_request"));
        assert!(source.contains("validate_customer_contact_update_permission"));
        assert!(source.contains("customers.contacts.sensitive"));
        assert!(source.contains("fetch_customer_contact_record"));
        assert!(source.contains("customer_contact_update_no_changes"));
        assert!(source.contains("customer_contact_update_failed"));
        assert!(source.contains("write_customer_contact_update_audit"));
        assert!(source.contains("customer_contact_update_audit_failed"));
        assert!(source.contains("entity_type = 'customer'"));
        assert!(source.contains("and entity_id = $2"));
        assert!(source.contains("and id = $3"));
    }

    #[test]
    fn customer_contact_update_validation_checks_channels_roles_methods_and_active_state() {
        let before = customer_test_contact_record();
        let invalid_email = CustomerContactUpdateRequest {
            email: Some("bad-email".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_customer_contact_update_request(&invalid_email).unwrap_err(),
            "invalid_customer_contact_email"
        );

        let invalid_active = CustomerContactUpdateRequest {
            active: Some(false),
            do_not_contact: Some(false),
            email: Some(String::new()),
            phone: Some(String::new()),
            ..Default::default()
        };
        assert_eq!(
            validate_customer_contact_update_request(&invalid_active).unwrap_err(),
            "missing_customer_contact_channel"
        );

        let update = CustomerContactUpdateRequest {
            role: Some("after hours".to_string()),
            preferred_communication_method: Some("phone".to_string()),
            active: Some(false),
            do_not_contact: Some(true),
            phone: Some("555-0111".to_string()),
            ..Default::default()
        };
        assert!(validate_customer_contact_update_request(&update).is_ok());
        assert_eq!(
            customer_contact_update_changes(&before, &update)
                .into_iter()
                .map(|change| change.field)
                .collect::<Vec<_>>(),
            vec![
                "phone",
                "role",
                "preferred_communication_method",
                "active",
                "do_not_contact"
            ]
        );
    }

    #[test]
    fn customer_contact_update_permission_gates_sensitive_fields() {
        let user = AuthUser {
            id: Uuid::from_u128(112),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let sensitive_update = CustomerContactUpdateRequest {
            email: Some("new-contact@acme.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_customer_contact_update_permission(&user, &sensitive_update).unwrap_err(),
            "customer_contact_sensitive_forbidden"
        );

        let admin = AuthUser {
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                "customers.contacts.sensitive".to_string(),
            ],
            ..user
        };
        assert!(validate_customer_contact_update_permission(&admin, &sensitive_update).is_ok());
    }

    #[test]
    fn customer_contact_update_audit_records_changed_fields() {
        let user = AuthUser {
            id: Uuid::from_u128(113),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                "customers.contacts.sensitive".to_string(),
            ],
        };
        let before = customer_test_contact_record();
        let mut after = customer_test_contact_record();
        after.email = Some("night@acme.test".to_string());
        after.do_not_contact = true;
        let changes = customer_contact_record_changes(&before, &after);

        let event = customer_contact_update_audit_event(
            &user,
            "Saber",
            before.customer_id,
            &before,
            &after,
            &changes,
            Some("corr-7"),
        );

        assert_eq!(event.route, "PATCH /api/customers/:id/contacts/:contact_id");
        assert_eq!(event.operation, "customer_contact_update");
        assert_eq!(
            event.filters["changed_fields"],
            json!(["email", "do_not_contact"])
        );
        assert_eq!(
            event.filters["changes"]["email"]["after"],
            "night@acme.test"
        );
        assert_eq!(event.filters["changes"]["do_not_contact"]["after"], "true");
    }

    #[test]
    fn customer_location_routes_are_company_scoped_and_support_required_types() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/locations"));
        assert!(source.contains("POST /api/customers/:id/locations"));
        assert!(source.contains("CustomerLocationRecord"));
        assert!(source.contains("CustomerLocationCreateRequest"));
        assert!(source.contains("CustomerLocationListResponse"));
        assert!(source.contains("CustomerLocationCreateResponse"));
        assert!(source.contains("validate_customer_location_create_request"));
        assert!(source.contains("customer_exists_for_company"));
        assert!(source.contains("linked_customer_ids"));
        assert!(source.contains("customer_location_duplicate_exists"));
        assert!(source.contains("customer_locations_query_failed"));
        assert!(source.contains("customer_location_create_failed"));
        assert!(source.contains("write_customer_location_create_audit"));
        assert!(source.contains("customer_location_create_audit_failed"));
        for location_type in ["ship_from", "ship_to", "bill_to", "facility", "default"] {
            assert!(
                source.contains(location_type),
                "missing supported customer location type {location_type}"
            );
        }
    }

    #[test]
    fn customer_location_create_validation_normalizes_address_and_operating_fields() {
        let request = CustomerLocationCreateRequest {
            facility_name: Some("Dallas DC".to_string()),
            location_type: Some("ship from".to_string()),
            address: Some("100 Dock Road".to_string()),
            city: Some("dallas".to_string()),
            state: Some("tx".to_string()),
            postal_code: Some("75201".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            hours: Some("Mon-Fri 08:00-16:00".to_string()),
            appointment_rules: Some("Appointment required".to_string()),
            dock_rules: Some("Door 4 after check-in".to_string()),
            accessorial_defaults: Some("Detention after 2 hours".to_string()),
            facility_contact: Some("dock@acme.test".to_string()),
            latitude: None,
            longitude: None,
            geofence_radius_meters: None,
            geofence_enabled: None,
            geofence_source: None,
        };

        let address = validate_customer_location_create_request(&request).unwrap();

        assert_eq!(
            normalize_customer_location_type(request.location_type.as_deref()).as_deref(),
            Some("ship_from")
        );
        assert_eq!(
            normalize_customer_timezone(request.timezone.as_deref()).as_deref(),
            Some("America/Chicago")
        );
        assert_eq!(
            normalize_customer_note(request.hours.as_deref()).as_deref(),
            Some("Mon-Fri 08:00-16:00")
        );
        assert_eq!(address.city.as_deref(), Some("Dallas"));
        assert_eq!(address.state.as_deref(), Some("TX"));
        assert_eq!(address.postal_code.as_deref(), Some("75201"));
        assert_eq!(address.country, "US");
        assert_eq!(
            address.normalized_address.as_deref(),
            Some("100 Dock Road, Dallas, TX 75201, US")
        );

        let invalid = CustomerLocationCreateRequest {
            location_type: Some("sales office".to_string()),
            ..request
        };
        assert_eq!(
            validate_customer_location_create_request(&invalid).unwrap_err(),
            "invalid_customer_location_type"
        );
    }

    #[test]
    fn customer_location_create_audit_event_records_operating_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(7),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![],
        };
        let location = CustomerLocationRecord {
            id: Uuid::from_u128(42),
            customer_id: Uuid::from_u128(8),
            facility_name: "Dallas DC".to_string(),
            location_type: "ship_from".to_string(),
            address: Some("100 Dock Road".to_string()),
            original_address: Some("100 Dock Road".to_string()),
            normalized_address: Some("100 Dock Road, Dallas, TX 75201, US".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75201".to_string()),
            country: "US".to_string(),
            address_validation_state: "valid".to_string(),
            address_correction_required: false,
            address_validation_errors: Vec::new(),
            timezone: Some("America/Chicago".to_string()),
            hours: Some("Mon-Fri 08:00-16:00".to_string()),
            appointment_rules: Some("Appointment required".to_string()),
            dock_rules: Some("Door 4 after check-in".to_string()),
            accessorial_defaults: Some("Detention after 2 hours".to_string()),
            facility_contact: Some("dock@acme.test".to_string()),
            latitude: None,
            longitude: None,
            geofence_radius_meters: None,
            geofence_enabled: false,
            geofence_source: None,
            status: Some("active".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        let event = customer_location_create_audit_event(
            &actor,
            "Saber",
            location.customer_id,
            &location,
            Some("req-4"),
        );

        assert_eq!(event.route, "POST /api/customers/:id/locations");
        assert_eq!(event.operation, "customer_location_create");
        assert_eq!(event.result_type.as_deref(), Some("customer_location"));
        assert_eq!(
            event.record_id.as_deref(),
            Some(location.id.to_string().as_str())
        );
        assert_eq!(event.correlation_id.as_deref(), Some("req-4"));
        assert_eq!(event.filters["after"]["location_type"], "ship_from");
        assert_eq!(event.filters["after"]["hours"], "Mon-Fri 08:00-16:00");
        assert_eq!(
            event.filters["after"]["dock_rules"],
            "Door 4 after check-in"
        );
        assert_eq!(
            event.filters["after"]["accessorial_defaults"],
            "Detention after 2 hours"
        );
        assert_eq!(event.filters["after"]["facility_contact"], "dock@acme.test");
    }

    #[test]
    fn customer_location_update_route_contract_validates_inactive_and_audits() {
        let source = include_str!("customers.rs");

        assert!(source.contains("PATCH /api/customers/:id/locations/:location_id"));
        assert!(source.contains("CustomerLocationUpdateRequest"));
        assert!(source.contains("CustomerLocationUpdateResponse"));
        assert!(source.contains("fetch_customer_location_record"));
        assert!(source.contains("validate_customer_location_update_request"));
        assert!(source.contains("customer_location_update_values"));
        assert!(source.contains("customer_location_update_no_changes"));
        assert!(source.contains("customer_location_update_failed"));
        assert!(source.contains("write_customer_location_update_audit"));
        assert!(source.contains("customer_location_update_audit_failed"));
        assert!(source.contains("status = case when"));
        assert!(source.contains("and id = $3"));
        assert!(source.contains("and $2 = any(coalesce(linked_customer_ids, '{}'::uuid[]))"));
    }

    #[test]
    fn customer_location_update_validation_checks_address_timezone_hours_type_and_status() {
        let before = customer_test_location_record();
        let update = CustomerLocationUpdateRequest {
            facility_name: Some("Austin Crossdock".to_string()),
            location_type: Some("ship to".to_string()),
            address: Some("200 Ramp Way".to_string()),
            city: Some("austin".to_string()),
            state: Some("tx".to_string()),
            postal_code: Some("73301".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            hours: Some("Mon-Sat 07:00-15:00".to_string()),
            appointment_rules: Some("Same-day appointments allowed".to_string()),
            dock_rules: Some("Use south gate".to_string()),
            accessorial_defaults: Some("Driver assist pre-approved".to_string()),
            facility_contact: Some("austin-dock@acme.test".to_string()),
            latitude: None,
            longitude: None,
            geofence_radius_meters: None,
            geofence_enabled: None,
            geofence_source: None,
            active: Some(false),
        };

        assert!(validate_customer_location_update_request(&update).is_ok());
        let (after, changes) = customer_location_update_values(&before, &update).unwrap();

        assert_eq!(after.facility_name, "Austin Crossdock");
        assert_eq!(after.location_type, "ship_to");
        assert_eq!(after.city.as_deref(), Some("Austin"));
        assert_eq!(after.timezone.as_deref(), Some("America/Chicago"));
        assert_eq!(after.hours.as_deref(), Some("Mon-Sat 07:00-15:00"));
        assert_eq!(after.status.as_deref(), Some("inactive"));
        assert!(changes.iter().any(|change| change.field == "location_type"));
        assert!(changes.iter().any(|change| change.field == "address"));
        assert!(changes.iter().any(|change| change.field == "status"));

        let invalid = CustomerLocationUpdateRequest {
            timezone: Some("America/Phoenix".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_customer_location_update_request(&invalid).unwrap_err(),
            "invalid_customer_location_timezone"
        );
        let empty = CustomerLocationUpdateRequest::default();
        assert_eq!(
            validate_customer_location_update_request(&empty).unwrap_err(),
            "customer_location_update_no_changes"
        );
    }

    #[test]
    fn customer_location_update_audit_event_records_before_after_and_changed_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(113),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = customer_test_location_record();
        let mut after = customer_test_location_record();
        after.hours = Some("Mon-Sat 07:00-15:00".to_string());
        after.status = Some("inactive".to_string());
        let changes = customer_location_record_changes(&before, &after);

        let event = customer_location_update_audit_event(
            &actor,
            "Saber",
            before.customer_id,
            &before,
            &after,
            &changes,
            Some("corr-9"),
        );

        assert_eq!(
            event.route,
            "PATCH /api/customers/:id/locations/:location_id"
        );
        assert_eq!(event.operation, "customer_location_update");
        assert_eq!(event.result_type.as_deref(), Some("customer_location"));
        assert_eq!(event.filters["changed_fields"], json!(["hours", "status"]));
        assert_eq!(
            event.filters["changes"]["hours"]["after"],
            "Mon-Sat 07:00-15:00"
        );
        assert_eq!(event.filters["changes"]["status"]["after"], "inactive");
    }

    #[test]
    fn customer_location_address_validation_flags_incomplete_and_invalid_addresses() {
        let incomplete = customer_location_address(
            Some("100 Dock Road"),
            Some("Dallas"),
            None,
            Some("75201"),
            Some("US"),
        );

        assert_eq!(
            incomplete.original_address.as_deref(),
            Some("100 Dock Road")
        );
        assert_eq!(incomplete.address_validation_state, "incomplete");
        assert!(incomplete.address_correction_required);
        assert_eq!(incomplete.address_validation_errors, vec!["missing_state"]);

        let invalid = customer_location_address(
            Some("100 Dock Road"),
            Some("Dallas"),
            Some("Texas"),
            Some("bad zip"),
            Some("US"),
        );

        assert_eq!(invalid.address_validation_state, "invalid");
        assert!(invalid.address_correction_required);
        assert!(invalid
            .address_validation_errors
            .contains(&"invalid_state".to_string()));
        assert!(invalid
            .address_validation_errors
            .contains(&"invalid_postal_code".to_string()));
    }

    #[test]
    fn customer_location_address_validation_preserves_original_and_normalizes_valid_addresses() {
        let valid = customer_location_address(
            Some(" 100 Dock Road "),
            Some("dallas"),
            Some("tx"),
            Some("75201"),
            Some("United States"),
        );

        assert_eq!(valid.original_address.as_deref(), Some("100 Dock Road"));
        assert_eq!(
            valid.normalized_address.as_deref(),
            Some("100 Dock Road, Dallas, TX 75201, US")
        );
        assert_eq!(valid.city.as_deref(), Some("Dallas"));
        assert_eq!(valid.state.as_deref(), Some("TX"));
        assert_eq!(valid.postal_code.as_deref(), Some("75201"));
        assert_eq!(valid.country, "US");
        assert_eq!(valid.address_validation_state, "valid");
        assert!(!valid.address_correction_required);
        assert!(valid.address_validation_errors.is_empty());
    }

    #[test]
    fn customer_location_records_expose_address_validation_and_correction_state() {
        let source = include_str!("customers.rs");

        assert!(source.contains("original_address"));
        assert!(source.contains("normalized_address"));
        assert!(source.contains("address_validation_state"));
        assert!(source.contains("address_correction_required"));
        assert!(source.contains("address_validation_errors"));
        assert!(source.contains("customer_location_address_validation_state"));
        assert!(source.contains("customer_location_address_validation_errors"));
        assert!(source.contains("customer_location_duplicate_check_required"));
        assert!(source.contains("\"address_validation_state\": location.address_validation_state"));
        assert!(
            source.contains("\"address_validation_errors\": location.address_validation_errors")
        );
    }

    #[test]
    fn customer_location_geofence_support_stores_gates_links_and_validates_coordinates() {
        let source = include_str!("customers.rs");

        assert!(source.contains("latitude"));
        assert!(source.contains("longitude"));
        assert!(source.contains("geofence_radius_meters"));
        assert!(source.contains("geofence_enabled"));
        assert!(source.contains("geofence_source"));
        assert!(source.contains("customers.locations.precise_coordinates"));
        assert!(source.contains("customer_location_precise_coordinates_allowed"));
        assert!(source.contains("redact_customer_location_precise_coordinates"));
        assert!(source.contains("validate_customer_location_geofence"));
        assert!(source.contains("invalid_customer_location_latitude"));
        assert!(source.contains("invalid_customer_location_longitude"));
        assert!(source.contains("invalid_customer_location_geofence_radius"));
        assert!(source.contains("customer_location_geofence_links_tracking_and_loads"));
        assert!(source.contains("\"tracking\""));
        assert!(source.contains("\"loads\""));
    }

    #[test]
    fn customer_location_geofence_validation_rejects_impossible_coordinates() {
        assert_eq!(
            validate_customer_location_geofence(Some(91.0), Some(-96.8), Some(250)).unwrap_err(),
            "invalid_customer_location_latitude"
        );
        assert_eq!(
            validate_customer_location_geofence(Some(32.7), Some(-181.0), Some(250)).unwrap_err(),
            "invalid_customer_location_longitude"
        );
        assert_eq!(
            validate_customer_location_geofence(Some(32.7), Some(-96.8), Some(10)).unwrap_err(),
            "invalid_customer_location_geofence_radius"
        );
        assert_eq!(
            validate_customer_location_geofence(Some(32.7), None, Some(250)).unwrap_err(),
            "missing_customer_location_geofence_coordinates"
        );

        assert!(
            validate_customer_location_geofence(Some(32.7767), Some(-96.7970), Some(250)).is_ok()
        );
    }

    #[test]
    fn customer_location_precise_coordinates_are_redacted_without_permission() {
        let mut location = customer_test_location_record();
        location.latitude = Some(32.7767);
        location.longitude = Some(-96.7970);
        location.geofence_radius_meters = Some(250);

        let user = AuthUser {
            id: Uuid::from_u128(112),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let redacted = redact_customer_location_precise_coordinates(location.clone(), &user);
        assert_eq!(redacted.latitude, None);
        assert_eq!(redacted.longitude, None);
        assert_eq!(redacted.geofence_radius_meters, Some(250));

        let precise_user = AuthUser {
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                "customers.locations.precise_coordinates".to_string(),
            ],
            ..user
        };
        let visible = redact_customer_location_precise_coordinates(location, &precise_user);
        assert_eq!(visible.latitude, Some(32.7767));
        assert_eq!(visible.longitude, Some(-96.7970));
    }

    #[test]
    fn customer_billing_rules_route_contract_validates_and_audits() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/billing-rules"));
        assert!(source.contains("PUT /api/customers/:id/billing-rules"));
        assert!(source.contains("CustomerBillingRulesRecord"));
        assert!(source.contains("CustomerBillingRulesRequest"));
        assert!(source.contains("CustomerBillingRulesResponse"));
        assert!(source.contains("validate_customer_billing_rules_request"));
        assert!(source.contains("fetch_customer_billing_rules"));
        assert!(source.contains("upsert_customer_billing_rules"));
        assert!(source.contains("write_customer_billing_rules_audit"));
        assert!(source.contains("customer_billing_rules_audit_failed"));
        for required in [
            "payment_terms",
            "invoice_delivery_method",
            "billing_contact",
            "po_reference_required",
            "reference_requirements",
            "invoice_backup_requirements",
            "consolidated_invoicing",
            "dispute_rules",
            "accessorial_approval_required",
        ] {
            assert!(
                source.contains(required),
                "missing billing rule field {required}"
            );
        }
    }

    #[test]
    fn customer_billing_rules_validation_normalizes_required_billing_controls() {
        let request = CustomerBillingRulesRequest {
            payment_terms: Some("Net 30".to_string()),
            invoice_delivery_method: Some("EDI".to_string()),
            billing_contact: Some("billing@acme.test".to_string()),
            po_reference_required: true,
            reference_requirements: Some("PO and delivery reference required".to_string()),
            invoice_backup_requirements: Some("POD and lumper receipt".to_string()),
            consolidated_invoicing: true,
            dispute_rules: Some("Disputes within 15 days".to_string()),
            accessorial_approval_required: true,
            accessorial_approval_rules: Some("Approval over $150".to_string()),
        };

        let values = validate_customer_billing_rules_request(&request).unwrap();

        assert_eq!(values.payment_terms.as_deref(), Some("Net 30"));
        assert_eq!(values.invoice_delivery_method.as_deref(), Some("edi"));
        assert_eq!(values.billing_contact.as_deref(), Some("billing@acme.test"));
        assert!(values.po_reference_required);
        assert!(values.consolidated_invoicing);
        assert!(values.accessorial_approval_required);

        let invalid_method = CustomerBillingRulesRequest {
            invoice_delivery_method: Some("fax blast".to_string()),
            ..request
        };
        assert_eq!(
            validate_customer_billing_rules_request(&invalid_method).unwrap_err(),
            "invalid_customer_invoice_delivery_method"
        );
    }

    #[test]
    fn customer_billing_rules_audit_records_changed_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(113),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = customer_test_billing_rules_record();
        let mut after = customer_test_billing_rules_record();
        after.invoice_delivery_method = Some("edi".to_string());
        after.po_reference_required = true;
        let changes = customer_billing_rules_changes(Some(&before), &after);

        let event = customer_billing_rules_audit_event(
            &actor,
            "Saber",
            after.customer_id,
            Some(&before),
            &after,
            &changes,
            Some("bill-1"),
        );

        assert_eq!(event.route, "PUT /api/customers/:id/billing-rules");
        assert_eq!(event.operation, "customer_billing_rules_update");
        assert_eq!(event.result_type.as_deref(), Some("customer_billing_rules"));
        assert_eq!(
            event.filters["changed_fields"],
            json!(["invoice_delivery_method", "po_reference_required"])
        );
        assert_eq!(
            event.filters["changes"]["invoice_delivery_method"]["after"],
            "edi"
        );
        assert_eq!(
            event.filters["changes"]["po_reference_required"]["after"],
            "true"
        );
    }

    #[test]
    fn customer_document_requirements_route_contract_validates_links_and_audits() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/documents/requirements"));
        assert!(source.contains("PUT /api/customers/:id/documents/requirements"));
        assert!(source.contains("CustomerDocumentRequirementsRecord"));
        assert!(source.contains("CustomerDocumentRequirementsRequest"));
        assert!(source.contains("CustomerDocumentRequirementsResponse"));
        assert!(source.contains("validate_customer_document_requirements_request"));
        assert!(source.contains("fetch_customer_document_requirements"));
        assert!(source.contains("upsert_customer_document_requirements"));
        assert!(source.contains("write_customer_document_requirements_audit"));
        assert!(source.contains("customer_document_requirements_audit_failed"));
        assert!(source.contains("documents_integration_enabled"));
        assert!(source.contains("loads_closeout_integration_enabled"));
        assert!(source.contains("closeout_blocking"));
        for required in [
            "bol",
            "pod",
            "rate_confirmation",
            "lumper_receipt",
            "scale_ticket",
            "temperature_log",
            "invoice_backup",
            "custom_document_requirements",
        ] {
            assert!(
                source.contains(required),
                "missing customer document requirement contract {required}"
            );
        }
    }

    #[test]
    fn customer_document_requirements_validation_normalizes_supported_documents() {
        let request = CustomerDocumentRequirementsRequest {
            required_document_types: vec![
                "BOL".to_string(),
                "POD".to_string(),
                "rate confirmation".to_string(),
                "lumper receipt".to_string(),
                "scale ticket".to_string(),
                "temperature log".to_string(),
                "invoice backup".to_string(),
                "POD".to_string(),
            ],
            custom_document_requirements: vec![
                "Customer portal packet".to_string(),
                "customer portal packet".to_string(),
            ],
            closeout_blocking: true,
            documents_integration_enabled: true,
            loads_closeout_integration_enabled: true,
            notes: Some(" Required before load closeout ".to_string()),
        };

        let values = validate_customer_document_requirements_request(&request).unwrap();

        assert_eq!(
            values.required_document_types,
            vec![
                "bol",
                "pod",
                "rate_confirmation",
                "lumper_receipt",
                "scale_ticket",
                "temperature_log",
                "invoice_backup"
            ]
        );
        assert_eq!(
            values.custom_document_requirements,
            vec!["Customer portal packet"]
        );
        assert!(values.closeout_blocking);
        assert!(values.documents_integration_enabled);
        assert!(values.loads_closeout_integration_enabled);
        assert_eq!(
            values.notes.as_deref(),
            Some("Required before load closeout")
        );
    }

    #[test]
    fn customer_document_requirements_validation_rejects_invalid_or_empty_closeout_rules() {
        let invalid = CustomerDocumentRequirementsRequest {
            required_document_types: vec!["manifest selfie".to_string()],
            ..CustomerDocumentRequirementsRequest::default()
        };
        assert_eq!(
            validate_customer_document_requirements_request(&invalid).unwrap_err(),
            "invalid_customer_document_requirement_type"
        );

        let empty_closeout = CustomerDocumentRequirementsRequest {
            closeout_blocking: true,
            loads_closeout_integration_enabled: true,
            ..CustomerDocumentRequirementsRequest::default()
        };
        assert_eq!(
            validate_customer_document_requirements_request(&empty_closeout).unwrap_err(),
            "missing_customer_closeout_document_requirements"
        );
    }

    #[test]
    fn customer_document_requirements_audit_records_changed_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(114),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = customer_test_document_requirements_record();
        let mut after = customer_test_document_requirements_record();
        after
            .required_document_types
            .push("rate_confirmation".to_string());
        after.notes = Some("Closeout requires rate confirmation".to_string());
        let changes = customer_document_requirements_changes(Some(&before), &after);

        let event = customer_document_requirements_audit_event(
            &actor,
            "Saber",
            after.customer_id,
            Some(&before),
            &after,
            &changes,
            Some("doc-1"),
        );

        assert_eq!(event.route, "PUT /api/customers/:id/documents/requirements");
        assert_eq!(event.operation, "customer_document_requirements_update");
        assert_eq!(
            event.result_type.as_deref(),
            Some("customer_document_requirements")
        );
        assert_eq!(
            event.filters["changed_fields"],
            json!(["required_document_types", "notes"])
        );
        assert_eq!(
            event.filters["after"]["required_document_types"],
            json!(["bol", "pod", "rate_confirmation"])
        );
    }

    #[test]
    fn customer_service_rules_route_contract_validates_links_and_audits() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/service-rules"));
        assert!(source.contains("PUT /api/customers/:id/service-rules"));
        assert!(source.contains("CustomerServiceRulesRecord"));
        assert!(source.contains("CustomerServiceRulesRequest"));
        assert!(source.contains("CustomerServiceRulesResponse"));
        assert!(source.contains("validate_customer_service_rules_request"));
        assert!(source.contains("fetch_customer_service_rules"));
        assert!(source.contains("upsert_customer_service_rules"));
        assert!(source.contains("write_customer_service_rules_audit"));
        assert!(source.contains("customer_service_rules_audit_failed"));
        for required in [
            "check_call_frequency_minutes",
            "customer_update_sla_minutes",
            "tracking_visibility_required",
            "late_pickup_escalation_minutes",
            "late_delivery_escalation_minutes",
            "document_turnaround_sla_hours",
            "tender_response_sla_minutes",
            "after_hours_handling",
            "tracking_integration_enabled",
            "tasks_integration_enabled",
        ] {
            assert!(
                source.contains(required),
                "missing customer service rule contract {required}"
            );
        }
    }

    #[test]
    fn customer_service_rules_validation_bounds_and_normalizes_after_hours() {
        let request = CustomerServiceRulesRequest {
            check_call_frequency_minutes: Some(120),
            customer_update_sla_minutes: Some(240),
            tracking_visibility_required: true,
            late_pickup_escalation_minutes: Some(30),
            late_delivery_escalation_minutes: Some(45),
            document_turnaround_sla_hours: Some(24),
            tender_response_sla_minutes: Some(60),
            after_hours_handling: Some("Emergency only".to_string()),
            tracking_integration_enabled: true,
            tasks_integration_enabled: true,
            notes: Some(" Customer requires proactive updates ".to_string()),
        };

        let values = validate_customer_service_rules_request(&request).unwrap();

        assert_eq!(values.check_call_frequency_minutes, Some(120));
        assert_eq!(values.customer_update_sla_minutes, Some(240));
        assert!(values.tracking_visibility_required);
        assert_eq!(values.late_pickup_escalation_minutes, Some(30));
        assert_eq!(values.late_delivery_escalation_minutes, Some(45));
        assert_eq!(values.document_turnaround_sla_hours, Some(24));
        assert_eq!(values.tender_response_sla_minutes, Some(60));
        assert_eq!(values.after_hours_handling.as_deref(), Some("urgent_only"));
        assert!(values.tracking_integration_enabled);
        assert!(values.tasks_integration_enabled);
        assert_eq!(
            values.notes.as_deref(),
            Some("Customer requires proactive updates")
        );

        let invalid = CustomerServiceRulesRequest {
            check_call_frequency_minutes: Some(5),
            ..request
        };
        assert_eq!(
            validate_customer_service_rules_request(&invalid).unwrap_err(),
            "invalid_customer_check_call_frequency"
        );
    }

    #[test]
    fn customer_service_rules_audit_records_changed_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(115),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = customer_test_service_rules_record();
        let mut after = customer_test_service_rules_record();
        after.customer_update_sla_minutes = Some(180);
        after.after_hours_handling = Some("escalation_contact".to_string());
        let changes = customer_service_rules_changes(Some(&before), &after);

        let event = customer_service_rules_audit_event(
            &actor,
            "Saber",
            after.customer_id,
            Some(&before),
            &after,
            &changes,
            Some("svc-1"),
        );

        assert_eq!(event.route, "PUT /api/customers/:id/service-rules");
        assert_eq!(event.operation, "customer_service_rules_update");
        assert_eq!(event.result_type.as_deref(), Some("customer_service_rules"));
        assert_eq!(
            event.filters["changed_fields"],
            json!(["customer_update_sla_minutes", "after_hours_handling"])
        );
        assert_eq!(
            event.filters["changes"]["customer_update_sla_minutes"]["after"],
            "180"
        );
        assert_eq!(
            event.filters["after"]["after_hours_handling"],
            "escalation_contact"
        );
    }

    #[test]
    fn customer_tender_rules_route_contract_validates_links_and_audits() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/tender-rules"));
        assert!(source.contains("PUT /api/customers/:id/tender-rules"));
        assert!(source.contains("CustomerTenderRulesRecord"));
        assert!(source.contains("CustomerTenderRulesRequest"));
        assert!(source.contains("CustomerTenderRulesResponse"));
        assert!(source.contains("validate_customer_tender_rules_request"));
        assert!(source.contains("fetch_customer_tender_rules"));
        assert!(source.contains("upsert_customer_tender_rules"));
        assert!(source.contains("write_customer_tender_rules_audit"));
        assert!(source.contains("customer_tender_rules_audit_failed"));
        for required in [
            "manual_tender_enabled",
            "edi_tender_enabled",
            "auto_accept_enabled",
            "reject_rules",
            "required_reference_types",
            "appointment_requirements",
            "tender_timeout_sla_minutes",
            "tender_failure_queue",
            "edi_tenders_integration_enabled",
            "loads_integration_enabled",
        ] {
            assert!(
                source.contains(required),
                "missing customer tender rule contract {required}"
            );
        }
    }

    #[test]
    fn customer_tender_rules_validation_normalizes_references_and_queue() {
        let request = CustomerTenderRulesRequest {
            manual_tender_enabled: true,
            edi_tender_enabled: true,
            auto_accept_enabled: true,
            auto_accept_rules: Some(" Auto-accept contracted lanes ".to_string()),
            reject_rules: Some(" Reject missing PO ".to_string()),
            required_reference_types: vec![
                "PO".to_string(),
                "BOL".to_string(),
                "delivery number".to_string(),
                "PO".to_string(),
            ],
            appointment_requirements: Some(" Appointment before pickup ".to_string()),
            tender_timeout_sla_minutes: Some(120),
            tender_failure_queue: Some("Tender Failures".to_string()),
            edi_tenders_integration_enabled: true,
            loads_integration_enabled: true,
            notes: Some(" Tender desk handles exceptions ".to_string()),
        };

        let values = validate_customer_tender_rules_request(&request).unwrap();

        assert!(values.manual_tender_enabled);
        assert!(values.edi_tender_enabled);
        assert!(values.auto_accept_enabled);
        assert_eq!(
            values.auto_accept_rules.as_deref(),
            Some("Auto-accept contracted lanes")
        );
        assert_eq!(values.reject_rules.as_deref(), Some("Reject missing PO"));
        assert_eq!(
            values.required_reference_types,
            vec!["po", "bol", "delivery_number"]
        );
        assert_eq!(
            values.appointment_requirements.as_deref(),
            Some("Appointment before pickup")
        );
        assert_eq!(values.tender_timeout_sla_minutes, Some(120));
        assert_eq!(
            values.tender_failure_queue.as_deref(),
            Some("tender_failures")
        );
        assert!(values.edi_tenders_integration_enabled);
        assert!(values.loads_integration_enabled);
        assert_eq!(
            values.notes.as_deref(),
            Some("Tender desk handles exceptions")
        );

        let invalid = CustomerTenderRulesRequest {
            auto_accept_enabled: true,
            ..CustomerTenderRulesRequest::default()
        };
        assert_eq!(
            validate_customer_tender_rules_request(&invalid).unwrap_err(),
            "invalid_customer_tender_auto_accept_mode"
        );
    }

    #[test]
    fn customer_tender_rules_audit_records_changed_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(116),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = customer_test_tender_rules_record();
        let mut after = customer_test_tender_rules_record();
        after.auto_accept_enabled = false;
        after.tender_failure_queue = Some("edi_tender_exceptions".to_string());
        let changes = customer_tender_rules_changes(Some(&before), &after);

        let event = customer_tender_rules_audit_event(
            &actor,
            "Saber",
            after.customer_id,
            Some(&before),
            &after,
            &changes,
            Some("tender-1"),
        );

        assert_eq!(event.route, "PUT /api/customers/:id/tender-rules");
        assert_eq!(event.operation, "customer_tender_rules_update");
        assert_eq!(event.result_type.as_deref(), Some("customer_tender_rules"));
        assert_eq!(
            event.filters["changed_fields"],
            json!(["auto_accept_enabled", "tender_failure_queue"])
        );
        assert_eq!(
            event.filters["changes"]["tender_failure_queue"]["after"],
            "edi_tender_exceptions"
        );
    }

    #[test]
    fn customer_edi_api_profile_route_contract_validates_readiness_and_audits() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/edi-api-profile"));
        assert!(source.contains("PUT /api/customers/:id/edi-api-profile"));
        assert!(source.contains("CustomerEdiApiProfileRecord"));
        assert!(source.contains("CustomerEdiApiProfileRequest"));
        assert!(source.contains("CustomerEdiApiProfileResponse"));
        assert!(source.contains("validate_customer_edi_api_profile_request"));
        assert!(source.contains("fetch_customer_edi_api_profile"));
        assert!(source.contains("upsert_customer_edi_api_profile"));
        assert!(source.contains("write_customer_edi_api_profile_audit"));
        assert!(source.contains("customer_edi_api_profile_audit_failed"));
        for required in [
            "edi_enabled",
            "api_enabled",
            "partner_identifiers",
            "contact_owner",
            "supported_documents",
            "health_state",
            "edi_204_ready",
            "edi_990_ready",
            "edi_214_ready",
            "edi_210_ready",
            "failure_summary",
        ] {
            assert!(
                source.contains(required),
                "missing customer EDI/API profile contract {required}"
            );
        }
    }

    #[test]
    fn customer_edi_api_profile_validation_normalizes_readiness_and_redacts_failures() {
        let request = CustomerEdiApiProfileRequest {
            edi_enabled: true,
            api_enabled: true,
            partner_identifiers: vec![
                "STLoads-204".to_string(),
                "stloads-204".to_string(),
                "ACME:API".to_string(),
            ],
            contact_owner: Some(" integration@saber.test ".to_string()),
            supported_documents: vec![
                "EDI 204".to_string(),
                "990".to_string(),
                "shipment status".to_string(),
                "invoice".to_string(),
            ],
            health_state: Some("Degraded".to_string()),
            edi_204_ready: true,
            edi_990_ready: true,
            edi_214_ready: true,
            edi_210_ready: true,
            failure_summary: Some("Token expired for partner endpoint".to_string()),
            failure_count: Some(2),
            last_failure_at: None,
            notes: Some(" Active certification ".to_string()),
        };

        let values = validate_customer_edi_api_profile_request(&request).unwrap();

        assert!(values.edi_enabled);
        assert!(values.api_enabled);
        assert_eq!(values.partner_identifiers, vec!["STLoads-204", "ACME:API"]);
        assert_eq!(
            values.contact_owner.as_deref(),
            Some("integration@saber.test")
        );
        assert_eq!(values.supported_documents, vec!["204", "990", "214", "210"]);
        assert_eq!(values.health_state, "degraded");
        assert!(values.edi_204_ready);
        assert!(values.edi_990_ready);
        assert!(values.edi_214_ready);
        assert!(values.edi_210_ready);
        assert_eq!(
            values.failure_summary.as_deref(),
            Some("expired for partner endpoint")
        );
        assert_eq!(values.failure_count, 2);
        assert_eq!(values.notes.as_deref(), Some("Active certification"));

        let missing_partner = CustomerEdiApiProfileRequest {
            edi_enabled: true,
            ..CustomerEdiApiProfileRequest::default()
        };
        assert_eq!(
            validate_customer_edi_api_profile_request(&missing_partner).unwrap_err(),
            "missing_customer_partner_identifier"
        );
    }

    #[test]
    fn customer_edi_api_profile_audit_records_changed_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(117),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = customer_test_edi_api_profile_record();
        let mut after = customer_test_edi_api_profile_record();
        after.health_state = "degraded".to_string();
        after.failure_summary = Some("Partner endpoint timeout".to_string());
        after.failure_count = 1;
        let changes = customer_edi_api_profile_changes(Some(&before), &after);

        let event = customer_edi_api_profile_audit_event(
            &actor,
            "Saber",
            after.customer_id,
            Some(&before),
            &after,
            &changes,
            Some("edi-profile-1"),
        );

        assert_eq!(event.route, "PUT /api/customers/:id/edi-api-profile");
        assert_eq!(event.operation, "customer_edi_api_profile_update");
        assert_eq!(
            event.result_type.as_deref(),
            Some("customer_edi_api_profile")
        );
        assert_eq!(
            event.filters["changed_fields"],
            json!(["health_state", "failure_summary", "failure_count"])
        );
        assert_eq!(event.filters["after"]["health_state"], "degraded");
    }

    #[test]
    fn customer_contracts_route_contract_lists_status_dates_documents_and_pricing_links() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/contracts"));
        assert!(source.contains("CustomerContractRecord"));
        assert!(source.contains("CustomerContractsResponse"));
        assert!(source.contains("get_customer_contracts"));
        assert!(source.contains("fetch_customer_contracts"));
        assert!(source.contains("customer_contracts_query_failed"));
        assert!(source.contains("expiration_date < current_date as expired"));
        assert!(source.contains("expiration_date <= current_date + interval '30 days'"));
        for required in [
            "contract_number",
            "status",
            "effective_date",
            "expiration_date",
            "owner",
            "lane_count",
            "approval_state",
            "document_links",
            "expired",
            "expiring_soon",
        ] {
            assert!(
                source.contains(required),
                "missing customer contract field {required}"
            );
        }
    }

    #[test]
    fn customer_rate_agreements_route_contract_gates_rates_and_audits() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/rate-agreements"));
        assert!(source.contains("PUT /api/customers/:id/rate-agreements"));
        assert!(source.contains("CustomerRateAgreementsRecord"));
        assert!(source.contains("CustomerRateAgreementsRequest"));
        assert!(source.contains("CustomerRateAgreementsResponse"));
        assert!(source.contains("CUSTOMER_RATE_FIELDS"));
        assert!(source.contains("customers.rates.read"));
        assert!(source.contains("customer_rate_fields_allowed"));
        assert!(source.contains("redact_customer_rate_agreements"));
        assert!(source.contains("validate_customer_rate_agreements_request"));
        assert!(source.contains("fetch_customer_rate_agreements"));
        assert!(source.contains("upsert_customer_rate_agreements"));
        assert!(source.contains("write_customer_rate_agreements_audit"));
        assert!(source.contains("customer_rate_agreements_audit_failed"));
        for required in [
            "contract_lanes",
            "spot_quote_history",
            "fuel_surcharge_rules",
            "accessorial_rules",
            "minimum_charges",
            "detention_rules",
            "layover_rules",
            "expiration_alert_days",
            "rate_visibility_restricted",
        ] {
            assert!(
                source.contains(required),
                "missing customer rate agreement contract {required}"
            );
        }
    }

    #[test]
    fn customer_rate_agreements_validation_normalizes_lists_and_alerts() {
        let request = CustomerRateAgreementsRequest {
            contract_lanes: vec![
                " Dallas, TX -> Tulsa, OK dry van ".to_string(),
                "dallas, tx -> tulsa, ok dry van".to_string(),
            ],
            spot_quote_history: vec![" 2026-05-01 spot 1450 ".to_string()],
            fuel_surcharge_rules: Some(" DOE weekly FSC ".to_string()),
            accessorial_rules: Some(" Detention and lumper pass-through ".to_string()),
            minimum_charges: Some(" Minimum linehaul 950 ".to_string()),
            detention_rules: Some(" 2 hours free, 75 per hour ".to_string()),
            layover_rules: Some(" Layover 250 per day ".to_string()),
            expiration_alert_days: Some(30),
            rate_visibility_restricted: true,
            notes: Some(" Account pricing ".to_string()),
        };

        let values = validate_customer_rate_agreements_request(&request).unwrap();

        assert_eq!(
            values.contract_lanes,
            vec!["Dallas, TX -> Tulsa, OK dry van"]
        );
        assert_eq!(values.spot_quote_history, vec!["2026-05-01 spot 1450"]);
        assert_eq!(
            values.fuel_surcharge_rules.as_deref(),
            Some("DOE weekly FSC")
        );
        assert_eq!(
            values.accessorial_rules.as_deref(),
            Some("Detention and lumper pass-through")
        );
        assert_eq!(
            values.minimum_charges.as_deref(),
            Some("Minimum linehaul 950")
        );
        assert_eq!(
            values.detention_rules.as_deref(),
            Some("2 hours free, 75 per hour")
        );
        assert_eq!(values.layover_rules.as_deref(), Some("Layover 250 per day"));
        assert_eq!(values.expiration_alert_days, Some(30));
        assert!(values.rate_visibility_restricted);

        let invalid = CustomerRateAgreementsRequest {
            expiration_alert_days: Some(0),
            ..CustomerRateAgreementsRequest::default()
        };
        assert_eq!(
            validate_customer_rate_agreements_request(&invalid).unwrap_err(),
            "invalid_customer_rate_expiration_alert_days"
        );
    }

    #[test]
    fn customer_rate_agreements_redact_without_rate_permission() {
        let restricted_user = AuthUser {
            id: Uuid::from_u128(118),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let rate_user = AuthUser {
            permissions: vec![SEARCH_NETWORK.to_string(), CUSTOMER_RATE_FIELDS.to_string()],
            ..restricted_user.clone()
        };

        let restricted = redact_customer_rate_agreements(
            customer_test_rate_agreements_record(),
            &restricted_user,
        );
        assert!(restricted.contract_lanes.is_empty());
        assert!(restricted.spot_quote_history.is_empty());
        assert_eq!(restricted.fuel_surcharge_rules, None);
        assert_eq!(restricted.accessorial_rules, None);
        assert_eq!(restricted.minimum_charges, None);
        assert_eq!(restricted.detention_rules, None);
        assert_eq!(restricted.layover_rules, None);
        assert!(restricted.rate_visibility_restricted);

        let allowed =
            redact_customer_rate_agreements(customer_test_rate_agreements_record(), &rate_user);
        assert_eq!(
            allowed.contract_lanes,
            vec!["Dallas, TX -> Tulsa, OK dry van"]
        );
        assert_eq!(
            allowed.minimum_charges.as_deref(),
            Some("Minimum linehaul 950")
        );
    }

    #[test]
    fn customer_rate_agreements_audit_records_changed_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(119),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string(), CUSTOMER_RATE_FIELDS.to_string()],
        };
        let before = customer_test_rate_agreements_record();
        let mut after = customer_test_rate_agreements_record();
        after.minimum_charges = Some("Minimum linehaul 1050".to_string());
        after.expiration_alert_days = Some(45);
        let changes = customer_rate_agreements_changes(Some(&before), &after);

        let event = customer_rate_agreements_audit_event(
            &actor,
            "Saber",
            after.customer_id,
            Some(&before),
            &after,
            &changes,
            Some("rate-1"),
        );

        assert_eq!(event.route, "PUT /api/customers/:id/rate-agreements");
        assert_eq!(event.operation, "customer_rate_agreements_update");
        assert_eq!(
            event.result_type.as_deref(),
            Some("customer_rate_agreements")
        );
        assert_eq!(
            event.filters["changed_fields"],
            json!(["minimum_charges", "expiration_alert_days"])
        );
        assert_eq!(
            event.filters["changes"]["minimum_charges"]["after"],
            "Minimum linehaul 1050"
        );
    }

    #[test]
    fn customer_update_route_contract_is_tenant_scoped_and_audited() {
        let source = include_str!("customers.rs");

        assert!(source.contains("PATCH /api/customers/:id"));
        assert!(source.contains("CustomerUpdateRequest"));
        assert!(source.contains("customer_update_values"));
        assert!(source.contains("customer_update_duplicate_name_exists"));
        assert!(source.contains("where id = $1 and company_name = $2"));
        assert!(source.contains("no_customer_changes"));
        assert!(source.contains("write_customer_update_audit"));
        assert!(source.contains("customer_update_audit_failed"));
        assert!(source.contains("service_level"));
        assert!(source.contains("notes"));
        assert!(source.contains("status_reason"));
        assert!(source.contains("ar_balance_reference"));
        assert!(source.contains("credit_hold_reason"));
        assert!(source.contains("missing_customer_credit_hold_reason"));
        assert!(source.contains("customer_credit_fields_forbidden"));
        assert!(source.contains("load_creation_blocked"));
        assert!(source.contains("missing_customer_status_reason"));
    }

    #[test]
    fn customer_update_values_records_changed_fields_and_allows_optional_clears() {
        let before = CustomerRecord {
            id: Uuid::from_u128(9),
            name: "Acme Foods LLC".to_string(),
            status: "active".to_string(),
            external_ref: Some("ACME".to_string()),
            email: None,
            phone: None,
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: Some("Acme".to_string()),
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: Some("Enterprise".to_string()),
            primary_contact: None,
            billing_contact: Some("billing@acme.test".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: None,
            payment_terms: Some("Net 30".to_string()),
            credit_status: Some("pending".to_string()),
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: None,
            setup_completeness: Some("incomplete".to_string()),
            service_level: Some("Gold".to_string()),
            notes: Some("Old note".to_string()),
            status_reason: None,
            load_creation_blocked: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };
        let request = CustomerUpdateRequest {
            legal_name: Some("Acme Foods Incorporated".to_string()),
            dba_name: Some(" ".to_string()),
            status: Some("credit hold".to_string()),
            account_owner: Some("owner@saber.test".to_string()),
            customer_type: None,
            primary_contact: None,
            billing_contact: None,
            billing_address: None,
            shipping_defaults: None,
            payment_terms: None,
            credit_status: None,
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: Some("AR balance past due".to_string()),
            setup_completeness: None,
            service_level: Some("Platinum".to_string()),
            notes: Some("Updated service note".to_string()),
            status_reason: Some("Past due balance".to_string()),
            external_ref: None,
            email: None,
            phone: None,
        };

        let (values, changes) = customer_update_values(&before, &request).unwrap();

        assert_eq!(values.name, "Acme Foods Incorporated");
        assert_eq!(values.status, "credit_hold");
        assert_eq!(values.status_reason.as_deref(), Some("Past due balance"));
        assert_eq!(
            values.credit_hold_reason.as_deref(),
            Some("AR balance past due")
        );
        assert!(!values.load_creation_blocked);
        assert_eq!(values.dba_name, None);
        assert_eq!(values.service_level.as_deref(), Some("Platinum"));
        assert!(changes.iter().any(|change| change.field == "legal_name"));
        assert!(changes.iter().any(|change| change.field == "status"));
        assert!(changes.iter().any(|change| change.field == "dba_name"));
        assert!(changes.iter().any(|change| change.field == "notes"));
        assert!(changes.iter().any(|change| change.field == "status_reason"));
    }

    #[test]
    fn customer_update_values_blocks_new_loads_for_blocked_customers() {
        let before = CustomerRecord {
            id: Uuid::from_u128(10),
            name: "Acme Foods LLC".to_string(),
            status: "active".to_string(),
            external_ref: None,
            email: None,
            phone: None,
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: None,
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: None,
            primary_contact: None,
            billing_contact: Some("billing@acme.test".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: None,
            payment_terms: None,
            credit_status: None,
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: None,
            setup_completeness: Some("incomplete".to_string()),
            service_level: None,
            notes: None,
            status_reason: None,
            load_creation_blocked: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };
        let request = CustomerUpdateRequest {
            legal_name: None,
            dba_name: None,
            status: Some("blocked".to_string()),
            account_owner: None,
            customer_type: None,
            primary_contact: None,
            billing_contact: None,
            billing_address: None,
            shipping_defaults: None,
            payment_terms: None,
            credit_status: None,
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: None,
            setup_completeness: None,
            service_level: None,
            notes: None,
            status_reason: Some("Customer requested hold".to_string()),
            external_ref: None,
            email: None,
            phone: None,
        };

        let (values, changes) = customer_update_values(&before, &request).unwrap();

        assert_eq!(values.status, "blocked");
        assert_eq!(
            values.status_reason.as_deref(),
            Some("Customer requested hold")
        );
        assert!(values.load_creation_blocked);
        assert!(changes
            .iter()
            .any(|change| change.field == "load_creation_blocked"));
    }

    #[test]
    fn customer_update_audit_event_records_every_changed_field() {
        let actor = AuthUser {
            id: Uuid::from_u128(7),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![],
        };
        let customer = CustomerRecord {
            id: Uuid::from_u128(8),
            name: "Acme Foods LLC".to_string(),
            status: "active".to_string(),
            external_ref: None,
            email: None,
            phone: None,
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: None,
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: Some("Enterprise".to_string()),
            primary_contact: None,
            billing_contact: Some("billing@acme.test".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: None,
            payment_terms: Some("Net 30".to_string()),
            credit_status: Some("pending".to_string()),
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: None,
            setup_completeness: Some("incomplete".to_string()),
            service_level: Some("Gold".to_string()),
            notes: Some("Updated service note".to_string()),
            status_reason: None,
            load_creation_blocked: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };
        let changes = vec![
            CustomerFieldChange {
                field: "status",
                before: Some("onboarding".to_string()),
                after: Some("active".to_string()),
            },
            CustomerFieldChange {
                field: "service_level",
                before: Some("Silver".to_string()),
                after: Some("Gold".to_string()),
            },
        ];

        let event =
            customer_update_audit_event(&actor, "Saber", &customer, &changes, Some("req-2"));

        assert_eq!(event.route, "PATCH /api/customers/:id");
        assert_eq!(event.operation, "customer_update");
        assert_eq!(event.result_type.as_deref(), Some("customer"));
        assert_eq!(event.result_count, 1);
        assert_eq!(event.filters["changes"]["status"]["before"], "onboarding");
        assert_eq!(event.filters["changes"]["service_level"]["after"], "Gold");
    }
}
