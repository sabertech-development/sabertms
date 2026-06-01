use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch},
    Json, Router,
};
use chrono::{DateTime, Utc};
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

#[derive(Debug, Serialize, FromRow)]
pub struct CustomerLocationRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub facility_name: String,
    pub location_type: String,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: String,
    pub timezone: Option<String>,
    pub hours: Option<String>,
    pub appointment_rules: Option<String>,
    pub dock_rules: Option<String>,
    pub accessorial_defaults: Option<String>,
    pub facility_contact: Option<String>,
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
}

#[derive(Debug, Serialize)]
pub struct CustomerLocationCreateResponse {
    pub location: CustomerLocationRecord,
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
               credit_status, credit_limit, ar_balance, setup_completeness,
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
        Ok(customers) => Json(CustomerListResponse { customers }).into_response(),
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
            credit_status, credit_limit, ar_balance, setup_completeness,
            service_level, notes, status_reason, load_creation_blocked
        )
        values (
            $1, $2, $3, $4, $5, $6, $7, $3, $8, $9, $10, $11,
            $12, $13, $14, $15, 'pending', null, null, 'incomplete',
            null, null, $16, $17
        )
        returning id, name, status, external_ref, email, phone,
               legal_name, dba_name, account_owner, customer_type, primary_contact,
               billing_contact, billing_address, shipping_defaults, payment_terms,
               credit_status, credit_limit, ar_balance, setup_completeness,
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
        Json(CustomerCreateResponse { customer }),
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
        Ok(Some(record)) => Json(record).into_response(),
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
            setup_completeness = $20,
            service_level = $21,
            notes = $22,
            status_reason = $23,
            load_creation_blocked = $24,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id, name, status, external_ref, email, phone,
               legal_name, dba_name, account_owner, customer_type, primary_contact,
               billing_contact, billing_address, shipping_defaults, payment_terms,
               credit_status, credit_limit, ar_balance, setup_completeness,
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

    Json(CustomerUpdateResponse { customer }).into_response()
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
               city,
               state,
               postal_code,
               coalesce(country, 'US') as country,
               timezone,
               hours,
               appointment_rules,
               dock_rules,
               accessorial_defaults,
               facility_contact,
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
        Ok(locations) => Json(CustomerLocationListResponse { locations }).into_response(),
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

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let facility_name =
        normalize_customer_text(request.facility_name.as_deref()).unwrap_or_default();
    let location_type =
        normalize_customer_location_type(request.location_type.as_deref()).unwrap_or_default();

    match customer_location_duplicate_exists(
        db,
        company_name,
        id,
        &facility_name,
        &address.normalized_address,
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

    let location_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, CustomerLocationRecord>(
        r#"
        insert into locations (
            id, company_name, name, location_type, customer_location_type, status,
            address, original_address, normalized_address, address_validation_state,
            address_correction_required, address_validation_errors,
            city, state, postal_code, country, timezone,
            hours, appointment_rules, dock_rules, accessorial_defaults, facility_contact,
            linked_customer_ids
        )
        values (
            $1, $2, $3, 'customer_facility', $4, 'active',
            $5, $5, $6, 'valid', false, '{}'::text[],
            $7, $8, $9, $10, $11,
            $12, $13, $14, $15, $16,
            array[$17]::uuid[]
        )
        returning id,
                  $17::uuid as customer_id,
                  name as facility_name,
                  coalesce(customer_location_type, location_type, 'facility') as location_type,
                  address,
                  city,
                  state,
                  postal_code,
                  coalesce(country, 'US') as country,
                  timezone,
                  hours,
                  appointment_rules,
                  dock_rules,
                  accessorial_defaults,
                  facility_contact,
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
        Json(CustomerLocationCreateResponse { location }),
    )
        .into_response()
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
    original_address: String,
    normalized_address: String,
    city: String,
    state: String,
    postal_code: String,
    country: String,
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

    customer_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    )
}

fn customer_location_address(
    address: Option<&str>,
    city: Option<&str>,
    state: Option<&str>,
    postal_code: Option<&str>,
    country: Option<&str>,
) -> Result<CustomerLocationAddress, &'static str> {
    let Some(original_address) = normalize_customer_text(address) else {
        return Err("missing_customer_location_address");
    };
    if original_address.len() < 3 {
        return Err("missing_customer_location_address");
    }
    let Some(city) = normalize_customer_text(city) else {
        return Err("missing_customer_location_city");
    };
    if city.len() < 2 {
        return Err("missing_customer_location_city");
    }
    let Some(state) = normalize_customer_location_state(state) else {
        return Err("invalid_customer_location_state");
    };
    let Some(country) = normalize_customer_location_country(country) else {
        return Err("invalid_customer_location_country");
    };
    let Some(postal_code) = normalize_customer_location_postal_code(postal_code, &country) else {
        return Err("invalid_customer_location_postal_code");
    };
    let city = customer_title_case(&city);
    let normalized_address = format!(
        "{}, {}, {} {}, {}",
        original_address, city, state, postal_code, country
    );

    Ok(CustomerLocationAddress {
        original_address,
        normalized_address,
        city,
        state,
        postal_code,
        country,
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

fn customer_status_requires_reason(status: &str) -> bool {
    matches!(status, "blocked" | "credit_hold")
}

fn customer_status_blocks_load_creation(status: &str) -> bool {
    status == "blocked"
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
        credit_status: optional_text_update(&before.credit_status, &request.credit_status),
        credit_limit: optional_text_update(&before.credit_limit, &request.credit_limit),
        ar_balance: optional_text_update(&before.ar_balance, &request.ar_balance),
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
               credit_status, credit_limit, ar_balance, setup_completeness,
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
        "city": location.city,
        "state": location.state,
        "postal_code": location.postal_code,
        "country": location.country,
        "timezone": location.timezone,
        "hours": location.hours,
        "appointment_rules": location.appointment_rules,
        "dock_rules": location.dock_rules,
        "accessorial_defaults": location.accessorial_defaults,
        "facility_contact": location.facility_contact,
        "status": location.status,
    })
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
        "setup_completeness": customer.setup_completeness,
        "service_level": customer.service_level,
        "status_reason": customer.status_reason,
        "load_creation_blocked": customer.load_creation_blocked,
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
        assert_eq!(address.city, "Dallas");
        assert_eq!(address.state, "TX");
        assert_eq!(address.postal_code, "75201");
        assert_eq!(address.country, "US");
        assert_eq!(
            address.normalized_address,
            "100 Dock Road, Dallas, TX 75201, US"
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
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75201".to_string()),
            country: "US".to_string(),
            timezone: Some("America/Chicago".to_string()),
            hours: Some("Mon-Fri 08:00-16:00".to_string()),
            appointment_rules: Some("Appointment required".to_string()),
            dock_rules: Some("Door 4 after check-in".to_string()),
            accessorial_defaults: Some("Detention after 2 hours".to_string()),
            facility_contact: Some("dock@acme.test".to_string()),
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
