use leptos::*;
use leptos_router::use_query_map;
use serde::{Deserialize, Serialize};

const LTL_ORDER_INTAKE_BROWSER_ROUTE: &str = "/ltl-orders/new";
const LTL_ORDER_INTAKE_CREATE_ROUTE: &str = "/api/ltl/orders";
const LTL_ORDER_RATING_ROUTE: &str = "/api/ltl/orders/rates";
const LTL_ORDER_CARRIER_SELECTION_ROUTE_SUFFIX: &str = "carrier-selection";
const LTL_ORDER_TENDER_ROUTE_SUFFIX: &str = "tenders";
const LTL_VALID_FREIGHT_CLASSES: &[&str] = &[
    "50", "55", "60", "65", "70", "77.5", "85", "92.5", "100", "110", "125", "150", "175", "200",
    "250", "300", "400", "500",
];
const LTL_VALID_PACKAGE_TYPES: &[&str] = &[
    "bag", "box", "bundle", "carton", "crate", "drum", "pallet", "roll", "skid", "tote",
];

const TABS: &[&str] = &["Orders", "Quotes", "Pickup", "In Transit", "Exceptions"];
const INSPECTOR: &[&str] = &[
    "Order",
    "Status",
    "Customer",
    "Shipper",
    "Consignee",
    "Pickup",
    "Delivery",
    "Carrier",
    "PRO",
    "Margin",
    "Exception",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LtlOrderColumn {
    label: &'static str,
    sort_key: Option<&'static str>,
    numeric: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlOrderIntakeDraft {
    customer: String,
    shipper: String,
    consignee: String,
    pickup_date: String,
    pickup_window: String,
    delivery_date: String,
    delivery_window: String,
    pieces: String,
    weight: String,
    freight_class: String,
    commodity: String,
    accessorials: String,
    #[serde(default)]
    accessorial_codes: Vec<String>,
    references: String,
    billing_terms: String,
    special_instructions: String,
    freight_lines: Vec<LtlFreightLineItem>,
    #[serde(default)]
    rating_request: Option<LtlRatingRequestDraft>,
    #[serde(default)]
    carrier_selection: Option<LtlCarrierSelectionDraft>,
    #[serde(default)]
    tender: Option<LtlTenderDraft>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlFreightLineItem {
    pieces: String,
    package_type: String,
    weight: String,
    length: String,
    width: String,
    height: String,
    nmfc: String,
    freight_class: String,
    commodity: String,
    stackable: bool,
    hazardous: bool,
    temperature: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LtlFreightLineError {
    line_index: usize,
    code: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LtlAccessorialOption {
    code: &'static str,
    label: &'static str,
    applies_to_rating: bool,
    applies_to_billing: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LtlRatingSourceOption {
    code: &'static str,
    label: &'static str,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlRatingSourceResponse {
    source: String,
    state: String,
    quote_id: Option<String>,
    rate_id: Option<String>,
    expires_at: Option<String>,
    failure_code: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlRatingRequestDraft {
    state: String,
    quote_id: Option<String>,
    rate_id: Option<String>,
    expires_at: Option<String>,
    source_responses: Vec<LtlRatingSourceResponse>,
    #[serde(default)]
    rate_options: Vec<LtlRateComparisonOption>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlRateComparisonOption {
    carrier: String,
    service_level: String,
    transit_days: i32,
    cost_cents: i64,
    fuel_cents: i64,
    accessorial_cents: i64,
    liability_limit_cents: i64,
    reliability_score: i32,
    quote_id: String,
    rate_id: String,
    expires_at: String,
    valid: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LtlRateComparisonRow {
    carrier: String,
    service_level: String,
    transit_days: i32,
    cost_cents: i64,
    fuel_cents: i64,
    accessorial_cents: i64,
    total_cents: i64,
    liability_limit_cents: i64,
    reliability_score: i32,
    quote_id: String,
    rate_id: String,
    expires_at: String,
    selection_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlCarrierSelectionDraft {
    carrier: String,
    reason: String,
    quote_id: String,
    rate_id: String,
    service_level: String,
    expires_at: String,
    override_required: bool,
    override_reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct LtlTenderDraft {
    tender_id: Option<String>,
    carrier: String,
    status: String,
    confirmation: Option<String>,
    sent_at: String,
    actor: String,
    provider_response: String,
    quote_id: String,
    rate_id: String,
    service_level: String,
    retry_of: Option<String>,
}

impl LtlFreightLineError {
    fn new(line_index: usize, code: &'static str) -> Self {
        Self { line_index, code }
    }
}

const LTL_ACCESSORIAL_OPTIONS: &[LtlAccessorialOption] = &[
    LtlAccessorialOption {
        code: "liftgate",
        label: "Liftgate",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "residential",
        label: "Residential",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "inside_pickup",
        label: "Inside Pickup",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "inside_delivery",
        label: "Inside Delivery",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "limited_access",
        label: "Limited Access",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "appointment",
        label: "Appointment",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "notify_before_delivery",
        label: "Notify Before Delivery",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "hazardous",
        label: "Hazardous",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "sort_and_segregation",
        label: "Sort and Segregation",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "freeze_protection",
        label: "Freeze Protection",
        applies_to_rating: true,
        applies_to_billing: true,
    },
    LtlAccessorialOption {
        code: "detention",
        label: "Detention",
        applies_to_rating: true,
        applies_to_billing: true,
    },
];

const LTL_RATING_SOURCE_OPTIONS: &[LtlRatingSourceOption] = &[
    LtlRatingSourceOption {
        code: "contracted_carriers",
        label: "Contracted Carriers",
    },
    LtlRatingSourceOption {
        code: "carrier_apis",
        label: "Carrier APIs",
    },
    LtlRatingSourceOption {
        code: "tariffs",
        label: "Tariffs",
    },
    LtlRatingSourceOption {
        code: "internal_rate_tables",
        label: "Internal Rate Tables",
    },
];

const LTL_ORDER_COLUMNS: &[LtlOrderColumn] = &[
    LtlOrderColumn {
        label: "Order",
        sort_key: None,
        numeric: false,
    },
    LtlOrderColumn {
        label: "Status",
        sort_key: Some("status"),
        numeric: false,
    },
    LtlOrderColumn {
        label: "Customer",
        sort_key: Some("customer"),
        numeric: false,
    },
    LtlOrderColumn {
        label: "Shipper",
        sort_key: None,
        numeric: false,
    },
    LtlOrderColumn {
        label: "Consignee",
        sort_key: None,
        numeric: false,
    },
    LtlOrderColumn {
        label: "Pickup",
        sort_key: Some("pickup"),
        numeric: false,
    },
    LtlOrderColumn {
        label: "Delivery ETA",
        sort_key: Some("delivery_eta"),
        numeric: false,
    },
    LtlOrderColumn {
        label: "Carrier",
        sort_key: Some("carrier"),
        numeric: false,
    },
    LtlOrderColumn {
        label: "PRO",
        sort_key: None,
        numeric: false,
    },
    LtlOrderColumn {
        label: "Pieces",
        sort_key: None,
        numeric: true,
    },
    LtlOrderColumn {
        label: "Weight",
        sort_key: None,
        numeric: true,
    },
    LtlOrderColumn {
        label: "Class",
        sort_key: None,
        numeric: true,
    },
    LtlOrderColumn {
        label: "Revenue",
        sort_key: None,
        numeric: true,
    },
    LtlOrderColumn {
        label: "Cost",
        sort_key: None,
        numeric: true,
    },
    LtlOrderColumn {
        label: "Margin",
        sort_key: Some("margin"),
        numeric: true,
    },
    LtlOrderColumn {
        label: "Exception",
        sort_key: Some("exception"),
        numeric: false,
    },
];

fn ltl_order_column_labels() -> Vec<&'static str> {
    LTL_ORDER_COLUMNS
        .iter()
        .map(|column| column.label)
        .collect()
}

fn ltl_sortable_column_labels() -> Vec<&'static str> {
    LTL_ORDER_COLUMNS
        .iter()
        .filter(|column| column.sort_key.is_some())
        .map(|column| column.label)
        .collect()
}

fn ltl_sortable_tokens() -> Vec<String> {
    LTL_ORDER_COLUMNS
        .iter()
        .filter_map(|column| column.sort_key)
        .flat_map(|sort_key| [format!("{sort_key}_asc"), format!("{sort_key}_desc")])
        .collect()
}

fn ltl_sort_href(sort_key: &str) -> String {
    format!("/ltl-orders?sort={sort_key}_asc")
}

fn ltl_next_sort_href(sort_key: &str, current_sort: &str) -> String {
    let ascending = format!("{sort_key}_asc");
    let descending = format!("{sort_key}_desc");
    if current_sort == ascending {
        format!("/ltl-orders?sort={descending}")
    } else {
        format!("/ltl-orders?sort={ascending}")
    }
}

fn ltl_sort_aria(sort_key: &str, current_sort: &str) -> &'static str {
    if current_sort == format!("{sort_key}_asc") {
        "ascending"
    } else if current_sort == format!("{sort_key}_desc") {
        "descending"
    } else {
        "none"
    }
}

fn ltl_order_intake_create_route() -> &'static str {
    LTL_ORDER_INTAKE_CREATE_ROUTE
}

fn ltl_order_rating_route() -> &'static str {
    LTL_ORDER_RATING_ROUTE
}

fn ltl_order_carrier_selection_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_CARRIER_SELECTION_ROUTE_SUFFIX
    )
}

fn ltl_order_tender_route(order_id: &str) -> String {
    format!(
        "/api/ltl/orders/{}/{}",
        order_id.trim_matches('/'),
        LTL_ORDER_TENDER_ROUTE_SUFFIX
    )
}

fn ltl_order_tender_retry_route(order_id: &str, tender_id: &str) -> String {
    format!(
        "{}/{}/retry",
        ltl_order_tender_route(order_id),
        tender_id.trim_matches('/')
    )
}

fn ltl_rating_source_options() -> &'static [LtlRatingSourceOption] {
    LTL_RATING_SOURCE_OPTIONS
}

fn ltl_order_intake_storage_key(user_email: Option<&str>) -> String {
    let user = user_email
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .unwrap_or_else(|| "workspace".to_string());
    format!("sabertms.ltl-orders.intake-draft.{user}")
}

fn encode_ltl_order_intake_draft(draft: &LtlOrderIntakeDraft) -> String {
    serde_json::to_string(draft).unwrap_or_else(|_| "{}".to_string())
}

fn decode_ltl_order_intake_draft(raw: &str) -> Option<LtlOrderIntakeDraft> {
    serde_json::from_str::<LtlOrderIntakeDraft>(raw).ok()
}

fn ltl_accessorial_options() -> &'static [LtlAccessorialOption] {
    LTL_ACCESSORIAL_OPTIONS
}

fn ltl_accessorial_index(code: &str) -> Option<usize> {
    LTL_ACCESSORIAL_OPTIONS
        .iter()
        .position(|option| option.code == code)
}

fn ltl_valid_accessorial_code(code: &str) -> bool {
    ltl_accessorial_index(code).is_some()
}

fn ltl_order_intake_set_accessorial(
    draft: &mut LtlOrderIntakeDraft,
    code: &'static str,
    selected: bool,
) {
    if !ltl_valid_accessorial_code(code) {
        return;
    }

    if selected {
        if !draft
            .accessorial_codes
            .iter()
            .any(|selected_code| selected_code == code)
        {
            draft.accessorial_codes.push(code.to_string());
        }
    } else {
        draft
            .accessorial_codes
            .retain(|selected_code| selected_code != code);
    }

    draft
        .accessorial_codes
        .retain(|selected_code| ltl_valid_accessorial_code(selected_code));
    draft
        .accessorial_codes
        .sort_by_key(|selected_code| ltl_accessorial_index(selected_code).unwrap_or(usize::MAX));
}

fn ltl_accessorial_codes_for(
    draft: &LtlOrderIntakeDraft,
    predicate: fn(&LtlAccessorialOption) -> bool,
) -> Vec<String> {
    LTL_ACCESSORIAL_OPTIONS
        .iter()
        .filter(|option| predicate(option))
        .filter(|option| {
            draft
                .accessorial_codes
                .iter()
                .any(|selected_code| selected_code == option.code)
        })
        .map(|option| option.code.to_string())
        .collect()
}

fn ltl_order_intake_accessorial_payload(draft: &LtlOrderIntakeDraft) -> Vec<String> {
    ltl_accessorial_codes_for(draft, |_| true)
}

fn ltl_accessorial_rating_codes(draft: &LtlOrderIntakeDraft) -> Vec<String> {
    ltl_accessorial_codes_for(draft, |option| option.applies_to_rating)
}

fn ltl_accessorial_billing_codes(draft: &LtlOrderIntakeDraft) -> Vec<String> {
    ltl_accessorial_codes_for(draft, |option| option.applies_to_billing)
}

fn ltl_accessorial_audit_changes(before: &[String], after: &[String]) -> Vec<String> {
    let mut changes = Vec::new();

    for option in LTL_ACCESSORIAL_OPTIONS {
        if after.iter().any(|code| code == option.code)
            && !before.iter().any(|code| code == option.code)
        {
            changes.push(format!("accessorial_added:{}", option.code));
        }
    }
    for option in LTL_ACCESSORIAL_OPTIONS {
        if before.iter().any(|code| code == option.code)
            && !after.iter().any(|code| code == option.code)
        {
            changes.push(format!("accessorial_removed:{}", option.code));
        }
    }

    changes
}

fn ltl_order_intake_prepare_rating_request(draft: &LtlOrderIntakeDraft) -> LtlRatingRequestDraft {
    let mut request = LtlRatingRequestDraft {
        state: "requested".to_string(),
        quote_id: None,
        rate_id: None,
        expires_at: None,
        source_responses: LTL_RATING_SOURCE_OPTIONS
            .iter()
            .map(|source| LtlRatingSourceResponse {
                source: source.code.to_string(),
                state: "pending".to_string(),
                quote_id: None,
                rate_id: None,
                expires_at: None,
                failure_code: None,
            })
            .collect(),
        rate_options: Vec::new(),
    };

    if !ltl_order_intake_required_errors(draft).is_empty()
        || !ltl_order_intake_freight_errors(draft).is_empty()
    {
        request.state = "blocked".to_string();
    }

    request
}

fn ltl_order_rating_source_response_mut<'a>(
    request: &'a mut LtlRatingRequestDraft,
    source: &str,
) -> Option<&'a mut LtlRatingSourceResponse> {
    request
        .source_responses
        .iter_mut()
        .find(|response| response.source == source)
}

fn ltl_order_rating_refresh_state(request: &mut LtlRatingRequestDraft) {
    let has_available = request
        .source_responses
        .iter()
        .any(|response| response.state == "available");
    let has_pending = request
        .source_responses
        .iter()
        .any(|response| response.state == "pending");
    let has_failed_or_unavailable = request
        .source_responses
        .iter()
        .any(|response| response.state == "failed" || response.state == "unavailable");

    request.state = if has_available && !has_pending && !has_failed_or_unavailable {
        "rated".to_string()
    } else if has_available {
        "partial".to_string()
    } else if has_pending {
        "requested".to_string()
    } else {
        "unavailable".to_string()
    };
}

fn ltl_order_rating_record_available(
    request: &mut LtlRatingRequestDraft,
    source: &str,
    quote_id: &str,
    rate_id: &str,
    expires_at: &str,
) {
    if let Some(response) = ltl_order_rating_source_response_mut(request, source) {
        response.state = "available".to_string();
        response.quote_id = Some(quote_id.to_string());
        response.rate_id = Some(rate_id.to_string());
        response.expires_at = Some(expires_at.to_string());
        response.failure_code = None;
    }
    request.quote_id = Some(quote_id.to_string());
    request.rate_id = Some(rate_id.to_string());
    request.expires_at = Some(expires_at.to_string());
    ltl_order_rating_refresh_state(request);
}

fn ltl_order_rating_record_unavailable(
    request: &mut LtlRatingRequestDraft,
    source: &str,
    failure_code: &str,
) {
    if let Some(response) = ltl_order_rating_source_response_mut(request, source) {
        response.state = "unavailable".to_string();
        response.failure_code = Some(failure_code.to_string());
    }
    ltl_order_rating_refresh_state(request);
}

fn ltl_order_rating_record_failed(
    request: &mut LtlRatingRequestDraft,
    source: &str,
    failure_code: &str,
) {
    if let Some(response) = ltl_order_rating_source_response_mut(request, source) {
        response.state = "failed".to_string();
        response.failure_code = Some(failure_code.to_string());
    }
    ltl_order_rating_refresh_state(request);
}

fn ltl_order_rating_response_state<'a>(
    request: &'a LtlRatingRequestDraft,
    source: &str,
) -> Option<&'a str> {
    request
        .source_responses
        .iter()
        .find(|response| response.source == source)
        .map(|response| response.state.as_str())
}

fn ltl_compare_rate_options(
    rates: &[LtlRateComparisonOption],
    now: &str,
) -> Vec<LtlRateComparisonRow> {
    let mut rows = rates
        .iter()
        .map(|rate| {
            let total_cents = rate.cost_cents + rate.fuel_cents + rate.accessorial_cents;
            let expired = !rate.expires_at.trim().is_empty() && rate.expires_at.as_str() <= now;
            let selection_state = if !rate.valid {
                "invalid"
            } else if expired {
                "expired"
            } else {
                "selectable"
            };

            LtlRateComparisonRow {
                carrier: rate.carrier.clone(),
                service_level: rate.service_level.clone(),
                transit_days: rate.transit_days,
                cost_cents: rate.cost_cents,
                fuel_cents: rate.fuel_cents,
                accessorial_cents: rate.accessorial_cents,
                total_cents,
                liability_limit_cents: rate.liability_limit_cents,
                reliability_score: rate.reliability_score,
                quote_id: rate.quote_id.clone(),
                rate_id: rate.rate_id.clone(),
                expires_at: rate.expires_at.clone(),
                selection_state: selection_state.to_string(),
            }
        })
        .collect::<Vec<_>>();

    rows.sort_by_key(|row| {
        (
            !ltl_rate_selection_allowed(row),
            row.total_cents,
            row.transit_days,
        )
    });
    rows
}

fn ltl_rate_comparison_highlight(row: &LtlRateComparisonRow) -> Option<&'static str> {
    match row.selection_state.as_str() {
        "expired" => Some("expired"),
        "invalid" => Some("invalid"),
        _ => None,
    }
}

fn ltl_rate_selection_allowed(row: &LtlRateComparisonRow) -> bool {
    row.selection_state == "selectable"
}

fn ltl_lowest_cost_rate_id(rows: &[LtlRateComparisonRow]) -> Option<&str> {
    rows.iter()
        .filter(|row| ltl_rate_selection_allowed(row))
        .min_by_key(|row| row.total_cents)
        .map(|row| row.rate_id.as_str())
}

fn ltl_select_carrier_from_rate(
    rows: &[LtlRateComparisonRow],
    rate_id: &str,
    required_basis: &str,
    reason: &str,
    has_override_permission: bool,
    override_reason: &str,
) -> Result<LtlCarrierSelectionDraft, &'static str> {
    let selected = rows
        .iter()
        .find(|row| row.rate_id == rate_id)
        .ok_or("carrier_selection_rate_not_found")?;

    if !ltl_rate_selection_allowed(selected) {
        return Err("carrier_selection_rate_invalid");
    }

    let lowest_rate_id = ltl_lowest_cost_rate_id(rows);
    let override_required = match required_basis {
        "lowest_cost" => lowest_rate_id != Some(selected.rate_id.as_str()),
        "routing_guide" => reason != "routing_guide",
        _ => false,
    };
    let normalized_override_reason = override_reason.trim();

    if override_required && !has_override_permission {
        return Err("carrier_selection_override_permission_required");
    }
    if override_required && normalized_override_reason.is_empty() {
        return Err("carrier_selection_override_reason_required");
    }

    Ok(LtlCarrierSelectionDraft {
        carrier: selected.carrier.clone(),
        reason: reason.trim().to_string(),
        quote_id: selected.quote_id.clone(),
        rate_id: selected.rate_id.clone(),
        service_level: selected.service_level.clone(),
        expires_at: selected.expires_at.clone(),
        override_required,
        override_reason: override_required.then(|| normalized_override_reason.to_string()),
    })
}

fn ltl_carrier_selection_audit_event(selection: &LtlCarrierSelectionDraft) -> String {
    let override_state = if selection.override_required {
        "override"
    } else {
        "standard"
    };
    format!(
        "carrier_selected:{}:{}:{}:{}",
        selection.carrier, selection.quote_id, selection.rate_id, override_state
    )
}

fn ltl_prepare_carrier_tender(
    selection: &LtlCarrierSelectionDraft,
    actor: &str,
    sent_at: &str,
    provider_response: &str,
) -> Result<LtlTenderDraft, &'static str> {
    if selection.carrier.trim().is_empty()
        || selection.quote_id.trim().is_empty()
        || selection.rate_id.trim().is_empty()
    {
        return Err("ltl_tender_carrier_selection_required");
    }

    Ok(LtlTenderDraft {
        tender_id: Some(format!("tender-{}", selection.rate_id)),
        carrier: selection.carrier.clone(),
        status: "sent".to_string(),
        confirmation: None,
        sent_at: sent_at.trim().to_string(),
        actor: actor.trim().to_string(),
        provider_response: provider_response.trim().to_string(),
        quote_id: selection.quote_id.clone(),
        rate_id: selection.rate_id.clone(),
        service_level: selection.service_level.clone(),
        retry_of: None,
    })
}

fn ltl_record_tender_response(
    tender: &mut LtlTenderDraft,
    status: &str,
    confirmation: Option<&str>,
    provider_response: &str,
) {
    tender.status = status.trim().to_string();
    tender.confirmation = confirmation
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    tender.provider_response = provider_response.trim().to_string();
}

fn ltl_retry_failed_tender(
    tender: &LtlTenderDraft,
    has_retry_permission: bool,
    actor: &str,
    sent_at: &str,
) -> Result<LtlTenderDraft, &'static str> {
    if tender.status != "failed" {
        return Err("ltl_tender_retry_requires_failed_status");
    }
    if !has_retry_permission {
        return Err("ltl_tender_retry_not_permitted");
    }

    Ok(LtlTenderDraft {
        tender_id: Some(format!(
            "{}-retry",
            tender
                .tender_id
                .as_deref()
                .filter(|value| !value.is_empty())
                .unwrap_or("tender")
        )),
        carrier: tender.carrier.clone(),
        status: "retry_pending".to_string(),
        confirmation: None,
        sent_at: sent_at.trim().to_string(),
        actor: actor.trim().to_string(),
        provider_response: "retry prepared".to_string(),
        quote_id: tender.quote_id.clone(),
        rate_id: tender.rate_id.clone(),
        service_level: tender.service_level.clone(),
        retry_of: tender.tender_id.clone(),
    })
}

fn ltl_tender_audit_event(tender: &LtlTenderDraft) -> String {
    format!(
        "tender_sent:{}:{}:{}:{}",
        tender.carrier, tender.quote_id, tender.rate_id, tender.actor
    )
}

fn ltl_format_cents(cents: i64) -> String {
    format!("${:.2}", cents as f64 / 100.0)
}

fn ltl_order_intake_draft_is_empty(draft: &LtlOrderIntakeDraft) -> bool {
    [
        &draft.customer,
        &draft.shipper,
        &draft.consignee,
        &draft.pickup_date,
        &draft.pickup_window,
        &draft.delivery_date,
        &draft.delivery_window,
        &draft.pieces,
        &draft.weight,
        &draft.freight_class,
        &draft.commodity,
        &draft.accessorials,
        &draft.references,
        &draft.billing_terms,
        &draft.special_instructions,
    ]
    .iter()
    .all(|value| value.trim().is_empty())
        && draft.accessorial_codes.is_empty()
        && draft.freight_lines.iter().all(ltl_freight_line_is_empty)
        && draft.rating_request.is_none()
        && draft.carrier_selection.is_none()
        && draft.tender.is_none()
}

fn ltl_order_intake_required_errors(draft: &LtlOrderIntakeDraft) -> Vec<&'static str> {
    let mut errors = Vec::new();
    for (field, value) in [
        ("customer_required", &draft.customer),
        ("shipper_required", &draft.shipper),
        ("consignee_required", &draft.consignee),
        ("pickup_date_required", &draft.pickup_date),
        ("delivery_date_required", &draft.delivery_date),
        ("pieces_required", &draft.pieces),
        ("weight_required", &draft.weight),
        ("freight_class_required", &draft.freight_class),
        ("billing_terms_required", &draft.billing_terms),
    ] {
        if value.trim().is_empty() {
            errors.push(field);
        }
    }
    errors
}

fn ltl_freight_line_is_empty(line: &LtlFreightLineItem) -> bool {
    [
        &line.pieces,
        &line.package_type,
        &line.weight,
        &line.length,
        &line.width,
        &line.height,
        &line.nmfc,
        &line.freight_class,
        &line.commodity,
    ]
    .iter()
    .all(|value| value.trim().is_empty())
        && !line.stackable
        && !line.hazardous
        && !line.temperature
}

fn ltl_freight_line_validation_errors(
    line: &LtlFreightLineItem,
    line_index: usize,
) -> Vec<LtlFreightLineError> {
    let mut errors = Vec::new();
    for (code, value) in [
        ("pieces_required", &line.pieces),
        ("package_type_required", &line.package_type),
        ("weight_required", &line.weight),
    ] {
        if value.trim().is_empty() {
            errors.push(LtlFreightLineError::new(line_index, code));
        }
    }
    if line.length.trim().is_empty()
        || line.width.trim().is_empty()
        || line.height.trim().is_empty()
    {
        errors.push(LtlFreightLineError::new(line_index, "dimensions_required"));
    }
    if !line.package_type.trim().is_empty() && !ltl_valid_package_type(&line.package_type) {
        errors.push(LtlFreightLineError::new(line_index, "invalid_package_type"));
    }
    if !line.weight.trim().is_empty() && ltl_parse_positive_f64(&line.weight).is_none() {
        errors.push(LtlFreightLineError::new(line_index, "invalid_weight"));
    }
    if !line.length.trim().is_empty()
        && !line.width.trim().is_empty()
        && !line.height.trim().is_empty()
        && ltl_freight_cube_cubic_feet(line).is_none()
    {
        errors.push(LtlFreightLineError::new(line_index, "invalid_dimensions"));
    }
    for (code, value) in [
        ("nmfc_required", &line.nmfc),
        ("freight_class_required", &line.freight_class),
        ("commodity_required", &line.commodity),
    ] {
        if value.trim().is_empty() {
            errors.push(LtlFreightLineError::new(line_index, code));
        }
    }
    if !line.nmfc.trim().is_empty() && !ltl_valid_nmfc(&line.nmfc) {
        errors.push(LtlFreightLineError::new(line_index, "invalid_nmfc"));
    }
    if !line.freight_class.trim().is_empty() && !ltl_valid_freight_class(&line.freight_class) {
        errors.push(LtlFreightLineError::new(
            line_index,
            "invalid_freight_class",
        ));
    }
    if let (Some(density), Some(entered_class)) = (
        ltl_freight_density_pcf(line),
        ltl_normalized_freight_class(&line.freight_class),
    ) {
        if ltl_density_suggested_class(density) != Some(entered_class) {
            errors.push(LtlFreightLineError::new(
                line_index,
                "class_density_mismatch",
            ));
        }
    }
    errors
}

fn ltl_valid_package_type(value: &str) -> bool {
    let normalized = value.trim().to_ascii_lowercase();
    LTL_VALID_PACKAGE_TYPES.contains(&normalized.as_str())
}

fn ltl_valid_nmfc(value: &str) -> bool {
    let normalized = value.trim();
    (4..=6).contains(&normalized.len())
        && normalized
            .chars()
            .all(|character| character.is_ascii_digit())
}

fn ltl_normalized_freight_class(value: &str) -> Option<&'static str> {
    let normalized = value.trim();
    LTL_VALID_FREIGHT_CLASSES
        .iter()
        .copied()
        .find(|candidate| *candidate == normalized)
}

fn ltl_valid_freight_class(value: &str) -> bool {
    ltl_normalized_freight_class(value).is_some()
}

fn ltl_parse_positive_f64(value: &str) -> Option<f64> {
    value
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|parsed| parsed.is_finite() && *parsed > 0.0)
}

fn ltl_freight_cube_cubic_feet(line: &LtlFreightLineItem) -> Option<f64> {
    let length = ltl_parse_positive_f64(&line.length)?;
    let width = ltl_parse_positive_f64(&line.width)?;
    let height = ltl_parse_positive_f64(&line.height)?;
    Some((length * width * height) / 1728.0)
}

fn ltl_freight_density_pcf(line: &LtlFreightLineItem) -> Option<f64> {
    let weight = ltl_parse_positive_f64(&line.weight)?;
    let cube = ltl_freight_cube_cubic_feet(line)?;
    if cube <= 0.0 {
        return None;
    }
    let density = weight / cube;
    Some((density * 10.0).round() / 10.0)
}

fn ltl_density_suggested_class(density: f64) -> Option<&'static str> {
    if !density.is_finite() || density <= 0.0 {
        None
    } else if density >= 50.0 {
        Some("50")
    } else if density >= 35.0 {
        Some("55")
    } else if density >= 30.0 {
        Some("60")
    } else if density >= 22.5 {
        Some("65")
    } else if density >= 15.0 {
        Some("70")
    } else if density >= 13.5 {
        Some("77.5")
    } else if density >= 12.0 {
        Some("85")
    } else if density >= 10.0 {
        Some("92.5")
    } else if density >= 8.0 {
        Some("100")
    } else if density >= 7.0 {
        Some("110")
    } else if density >= 6.0 {
        Some("125")
    } else if density >= 5.0 {
        Some("150")
    } else if density >= 4.0 {
        Some("175")
    } else if density >= 3.0 {
        Some("200")
    } else if density >= 2.0 {
        Some("250")
    } else if density >= 1.0 {
        Some("400")
    } else {
        Some("500")
    }
}

fn ltl_order_intake_add_freight_line(draft: &mut LtlOrderIntakeDraft) {
    draft.freight_lines.push(LtlFreightLineItem::default());
}

fn ltl_order_intake_remove_freight_line(draft: &mut LtlOrderIntakeDraft, index: usize) {
    if index < draft.freight_lines.len() {
        draft.freight_lines.remove(index);
    }
}

fn ltl_order_intake_update_freight_line(
    draft: &mut LtlOrderIntakeDraft,
    index: usize,
    field: &'static str,
    value: String,
) {
    let Some(line) = draft.freight_lines.get_mut(index) else {
        return;
    };
    match field {
        "pieces" => line.pieces = value,
        "package_type" => line.package_type = value,
        "weight" => line.weight = value,
        "length" => line.length = value,
        "width" => line.width = value,
        "height" => line.height = value,
        "nmfc" => line.nmfc = value,
        "freight_class" => line.freight_class = value,
        "commodity" => line.commodity = value,
        _ => {}
    }
}

fn ltl_order_intake_set_freight_line_flag(
    draft: &mut LtlOrderIntakeDraft,
    index: usize,
    field: &'static str,
    value: bool,
) {
    let Some(line) = draft.freight_lines.get_mut(index) else {
        return;
    };
    match field {
        "stackable" => line.stackable = value,
        "hazardous" => line.hazardous = value,
        "temperature" => line.temperature = value,
        _ => {}
    }
}

fn ltl_order_intake_freight_errors(draft: &LtlOrderIntakeDraft) -> Vec<LtlFreightLineError> {
    draft
        .freight_lines
        .iter()
        .enumerate()
        .flat_map(|(index, line)| ltl_freight_line_validation_errors(line, index))
        .collect()
}

fn ltl_order_intake_error_label(error: &str) -> &'static str {
    match error {
        "customer_required" => "Customer is required",
        "shipper_required" => "Shipper is required",
        "consignee_required" => "Consignee is required",
        "pickup_date_required" => "Pickup date is required",
        "delivery_date_required" => "Delivery date is required",
        "pieces_required" => "Pieces are required",
        "weight_required" => "Weight is required",
        "freight_class_required" => "Class is required",
        "billing_terms_required" => "Billing terms are required",
        _ => "Required field is missing",
    }
}

fn ltl_order_intake_draft_state_label(draft: &LtlOrderIntakeDraft) -> &'static str {
    if ltl_order_intake_draft_is_empty(draft) {
        "No local draft"
    } else {
        "Local draft saved"
    }
}

fn ltl_order_intake_update_field(
    draft: RwSignal<LtlOrderIntakeDraft>,
    field: &'static str,
    value: String,
) {
    draft.update(|draft| match field {
        "customer" => draft.customer = value,
        "shipper" => draft.shipper = value,
        "consignee" => draft.consignee = value,
        "pickup_date" => draft.pickup_date = value,
        "pickup_window" => draft.pickup_window = value,
        "delivery_date" => draft.delivery_date = value,
        "delivery_window" => draft.delivery_window = value,
        "pieces" => draft.pieces = value,
        "weight" => draft.weight = value,
        "freight_class" => draft.freight_class = value,
        "commodity" => draft.commodity = value,
        "accessorials" => draft.accessorials = value,
        "references" => draft.references = value,
        "billing_terms" => draft.billing_terms = value,
        "special_instructions" => draft.special_instructions = value,
        _ => {}
    });
}

fn ltl_order_intake_update_line_signal(
    draft: RwSignal<LtlOrderIntakeDraft>,
    index: usize,
    field: &'static str,
    value: String,
) {
    draft.update(|draft| ltl_order_intake_update_freight_line(draft, index, field, value));
}

fn ltl_order_intake_update_line_flag_signal(
    draft: RwSignal<LtlOrderIntakeDraft>,
    index: usize,
    field: &'static str,
    value: bool,
) {
    draft.update(|draft| ltl_order_intake_set_freight_line_flag(draft, index, field, value));
}

fn ltl_order_intake_update_accessorial_signal(
    draft: RwSignal<LtlOrderIntakeDraft>,
    code: &'static str,
    selected: bool,
) {
    draft.update(|draft| ltl_order_intake_set_accessorial(draft, code, selected));
}

fn ltl_order_intake_prepare_rating_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let rating_request = ltl_order_intake_prepare_rating_request(draft);
        draft.rating_request = Some(rating_request);
    });
}

fn ltl_order_intake_select_carrier_signal(draft: RwSignal<LtlOrderIntakeDraft>, rate_id: String) {
    draft.update(|draft| {
        let Some(rating_request) = draft.rating_request.as_ref() else {
            return;
        };
        let rows = ltl_compare_rate_options(&rating_request.rate_options, "2026-05-28T00:00:00Z");
        if let Ok(selection) =
            ltl_select_carrier_from_rate(&rows, &rate_id, "lowest_cost", "lowest_cost", false, "")
        {
            draft.carrier_selection = Some(selection);
        }
    });
}

fn ltl_order_intake_prepare_tender_signal(draft: RwSignal<LtlOrderIntakeDraft>) {
    draft.update(|draft| {
        let Some(selection) = draft.carrier_selection.as_ref() else {
            return;
        };
        if let Ok(tender) = ltl_prepare_carrier_tender(
            selection,
            "workspace",
            "2026-05-28T00:00:00Z",
            "pending provider response",
        ) {
            draft.tender = Some(tender);
        }
    });
}

fn ltl_freight_line_error_label(error: &LtlFreightLineError) -> String {
    let label = match error.code {
        "pieces_required" => "pieces",
        "package_type_required" => "package type",
        "weight_required" => "weight",
        "dimensions_required" => "dimensions",
        "nmfc_required" => "NMFC",
        "freight_class_required" => "class",
        "commodity_required" => "commodity",
        "invalid_package_type" => "valid package type",
        "invalid_weight" => "valid weight",
        "invalid_dimensions" => "valid dimensions",
        "invalid_nmfc" => "valid NMFC",
        "invalid_freight_class" => "valid class",
        "class_density_mismatch" => "class/density review",
        _ => "field",
    };
    format!("Line {} {label} required", error.line_index + 1)
}

#[cfg(target_arch = "wasm32")]
fn read_ltl_order_intake_draft(key: &str) -> Option<LtlOrderIntakeDraft> {
    web_sys::window()
        .and_then(|window| window.session_storage().ok().flatten())
        .and_then(|storage| storage.get_item(key).ok().flatten())
        .and_then(|raw| decode_ltl_order_intake_draft(&raw))
}

#[cfg(not(target_arch = "wasm32"))]
fn read_ltl_order_intake_draft(_key: &str) -> Option<LtlOrderIntakeDraft> {
    None
}

#[cfg(target_arch = "wasm32")]
fn write_ltl_order_intake_draft(key: &str, draft: &LtlOrderIntakeDraft) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.session_storage().ok().flatten())
    {
        if ltl_order_intake_draft_is_empty(draft) {
            let _ = storage.remove_item(key);
        } else {
            let _ = storage.set_item(key, &encode_ltl_order_intake_draft(draft));
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_ltl_order_intake_draft(_key: &str, draft: &LtlOrderIntakeDraft) {
    let _ = encode_ltl_order_intake_draft(draft);
}

#[component]
pub fn LtlOrdersPage() -> impl IntoView {
    let query = use_query_map();
    let current_sort: Memo<String> = create_memo(move |_| {
        let sort = query.get().get("sort").cloned().unwrap_or_default();
        if ltl_sortable_tokens().iter().any(|allowed| allowed == &sort) {
            sort
        } else {
            String::new()
        }
    });

    view! {
        <section class="feature-page ltl-orders-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"LTL Orders"</h1>
                </div>
                <a class="primary-action" href=LTL_ORDER_INTAKE_BROWSER_ROUTE>"New Order"</a>
            </header>

            <section class="feature-layout ltl-orders-layout">
                <section class="work-area ltl-orders-work-area">
                    <nav class="queue-tabs" aria-label="LTL order queues">
                        {TABS.iter().enumerate().map(|(index, tab)| view! {
                            <button type="button" class:active=move || index == 0>{*tab}</button>
                        }).collect_view()}
                    </nav>

                    <div class="grid-header">
                        <div>
                            <h2>"LTL Orders"</h2>
                            <p class="ltl-orders-route-note">"Table route: /ltl-orders"</p>
                        </div>
                        <div class="grid-tools">
                            <button type="button">"Columns"</button>
                            <button type="button">"Export"</button>
                        </div>
                    </div>

                    <div class="table-wrap ltl-orders-table-wrap" aria-label="LTL order table">
                        <table class="ltl-orders-table">
                            <thead>
                                <tr>
                                    {LTL_ORDER_COLUMNS.iter().map(|column| view! {
                                        <th
                                            class:ltl-orders-numeric-column=column.numeric
                                            aria-sort=move || column.sort_key.map(|sort_key| ltl_sort_aria(sort_key, &current_sort.get())).unwrap_or("other")
                                        >
                                            {match column.sort_key {
                                                Some(sort_key) => view! {
                                                    <a class="ltl-orders-sort-header" href=move || ltl_next_sort_href(sort_key, &current_sort.get())>
                                                        {column.label}
                                                    </a>
                                                }.into_view(),
                                                None => view! { <span>{column.label}</span> }.into_view(),
                                            }}
                                        </th>
                                    }).collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                <tr>
                                    <td colspan=LTL_ORDER_COLUMNS.len().to_string() class="empty-row ltl-orders-empty-row">
                                        "No LTL orders returned"
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                </section>

                <aside class="inspector ltl-orders-inspector" aria-label="LTL order inspector">
                    <div class="inspector-header">
                        <div>
                            <p class="eyebrow">"Inspector"</p>
                            <h2>"No selection"</h2>
                        </div>
                    </div>
                    <dl class="inspector-list">
                        {INSPECTOR.iter().map(|field| view! {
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

#[component]
pub fn LtlOrderIntakePage() -> impl IntoView {
    let storage_key = ltl_order_intake_storage_key(None);
    let draft = create_rw_signal(read_ltl_order_intake_draft(&storage_key).unwrap_or_default());
    let validation_errors = create_rw_signal(Vec::<&'static str>::new());
    let freight_validation_errors = create_rw_signal(Vec::<LtlFreightLineError>::new());
    let save_state = create_rw_signal(ltl_order_intake_draft_state_label(&draft.get_untracked()));

    create_effect(move |_| {
        let current = draft.get();
        write_ltl_order_intake_draft(&storage_key, &current);
        save_state.set(ltl_order_intake_draft_state_label(&current));
    });

    view! {
        <section class="feature-page ltl-orders-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"New LTL Order"</h1>
                </div>
                <a class="primary-action" href="/ltl-orders">"Orders"</a>
            </header>

            <section class="work-area ltl-intake-shell">
                <div class="grid-header">
                    <div>
                        <h2>"Order Intake"</h2>
                        <p class="ltl-orders-route-note">{move || format!("Create route: {}", ltl_order_intake_create_route())}</p>
                    </div>
                    <div class="grid-tools">
                        <span class="ltl-intake-save-state">{move || save_state.get()}</span>
                        <button
                            type="button"
                            on:click=move |_| {
                                let current = draft.get_untracked();
                                validation_errors.set(ltl_order_intake_required_errors(&current));
                                freight_validation_errors.set(ltl_order_intake_freight_errors(&current));
                            }
                        >
                            "Validate"
                        </button>
                    </div>
                </div>

                {move || {
                    let errors = validation_errors.get();
                    let freight_errors = freight_validation_errors.get();
                    if errors.is_empty() && freight_errors.is_empty() {
                        view! { <div class="ltl-intake-validation" role="status">"Ready"</div> }.into_view()
                    } else {
                        view! {
                            <div class="ltl-intake-validation ltl-intake-validation-error" role="alert">
                                {errors.into_iter().map(|error| view! {
                                    <span>{ltl_order_intake_error_label(error)}</span>
                                }).collect_view()}
                                {freight_errors.into_iter().map(|error| view! {
                                    <span>{ltl_freight_line_error_label(&error)}</span>
                                }).collect_view()}
                            </div>
                        }.into_view()
                    }
                }}

                <div class="ltl-intake-grid">
                    <label>
                        <span>"Customer"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().customer
                            on:input=move |event| ltl_order_intake_update_field(draft, "customer", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Shipper"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().shipper
                            on:input=move |event| ltl_order_intake_update_field(draft, "shipper", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Consignee"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().consignee
                            on:input=move |event| ltl_order_intake_update_field(draft, "consignee", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Pickup Date"</span>
                        <input
                            type="date"
                            prop:value=move || draft.get().pickup_date
                            on:input=move |event| ltl_order_intake_update_field(draft, "pickup_date", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Pickup Window"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().pickup_window
                            on:input=move |event| ltl_order_intake_update_field(draft, "pickup_window", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Delivery Date"</span>
                        <input
                            type="date"
                            prop:value=move || draft.get().delivery_date
                            on:input=move |event| ltl_order_intake_update_field(draft, "delivery_date", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Delivery Window"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().delivery_window
                            on:input=move |event| ltl_order_intake_update_field(draft, "delivery_window", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Pieces"</span>
                        <input
                            type="number"
                            min="0"
                            prop:value=move || draft.get().pieces
                            on:input=move |event| ltl_order_intake_update_field(draft, "pieces", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Weight"</span>
                        <input
                            type="number"
                            min="0"
                            prop:value=move || draft.get().weight
                            on:input=move |event| ltl_order_intake_update_field(draft, "weight", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Class"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().freight_class
                            on:input=move |event| ltl_order_intake_update_field(draft, "freight_class", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Commodity"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().commodity
                            on:input=move |event| ltl_order_intake_update_field(draft, "commodity", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"Billing Terms"</span>
                        <select
                            prop:value=move || draft.get().billing_terms
                            on:change=move |event| ltl_order_intake_update_field(draft, "billing_terms", event_target_value(&event))
                        >
                            <option value="">""</option>
                            <option value="prepaid">"Prepaid"</option>
                            <option value="collect">"Collect"</option>
                            <option value="third_party">"Third Party"</option>
                        </select>
                    </label>
                    <label>
                        <span>"Accessorial Notes"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().accessorials
                            on:input=move |event| ltl_order_intake_update_field(draft, "accessorials", event_target_value(&event))
                        />
                    </label>
                    <label>
                        <span>"References"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().references
                            on:input=move |event| ltl_order_intake_update_field(draft, "references", event_target_value(&event))
                        />
                    </label>
                    <label class="ltl-intake-wide">
                        <span>"Instructions"</span>
                        <input
                            type="text"
                            prop:value=move || draft.get().special_instructions
                            on:input=move |event| ltl_order_intake_update_field(draft, "special_instructions", event_target_value(&event))
                        />
                    </label>
                </div>

                <section class="ltl-accessorials" aria-label="Accessorial selection">
                    <div class="ltl-accessorials-header">
                        <h3>"Accessorials"</h3>
                        <span>{move || {
                            let count = draft.get().accessorial_codes.len();
                            format!("{count} selected")
                        }}</span>
                    </div>
                    <div class="ltl-accessorial-grid">
                        {ltl_accessorial_options().iter().map(|option| {
                            let code = option.code;
                            let label = option.label;
                            let selected = move || draft.get().accessorial_codes.iter().any(|selected_code| selected_code == code);
                            view! {
                                <label class="ltl-accessorial-option" class:active=selected>
                                    <input
                                        type="checkbox"
                                        prop:checked=selected
                                        on:change=move |event| {
                                            ltl_order_intake_update_accessorial_signal(draft, code, event_target_checked(&event))
                                        }
                                    />
                                    <span>{label}</span>
                                </label>
                            }
                        }).collect_view()}
                    </div>
                </section>

                <section class="ltl-rating-workflow" aria-label="LTL rating workflow">
                    <div class="ltl-rating-header">
                        <div>
                            <h3>"Rating"</h3>
                            <span>{move || format!("Route: {}", ltl_order_rating_route())}</span>
                        </div>
                        <button
                            type="button"
                            on:click=move |_| ltl_order_intake_prepare_rating_signal(draft)
                        >
                            "Prepare Rates"
                        </button>
                    </div>
                    {move || {
                        let current = draft.get().rating_request;
                        match current {
                            Some(request) => view! {
                                <div class="ltl-rating-status">
                                    <div class="ltl-rating-summary">
                                        <span>{format!("State: {}", request.state)}</span>
                                        <span>{format!("Quote: {}", request.quote_id.unwrap_or_else(|| "-".to_string()))}</span>
                                        <span>{format!("Rate: {}", request.rate_id.unwrap_or_else(|| "-".to_string()))}</span>
                                        <span>{format!("Expires: {}", request.expires_at.unwrap_or_else(|| "-".to_string()))}</span>
                                    </div>
                                    <div class="ltl-rating-sources">
                                        {request.source_responses.into_iter().map(|response| {
                                            let label = ltl_rating_source_options()
                                                .iter()
                                                .find(|source| source.code == response.source)
                                                .map(|source| source.label)
                                                .unwrap_or("Source");
                                            view! {
                                                <div class="ltl-rating-source">
                                                    <span>{label}</span>
                                                    <strong>{response.state}</strong>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                    <div class="ltl-rate-comparison" aria-label="Rate comparison">
                                        <h4>"Rate Comparison"</h4>
                                        {if request.rate_options.is_empty() {
                                            view! {
                                                <div class="ltl-rate-comparison-empty">"No rates returned"</div>
                                            }.into_view()
                                        } else {
                                            let rows = ltl_compare_rate_options(&request.rate_options, "2026-05-28T00:00:00Z");
                                            view! {
                                                <div class="ltl-rate-comparison-grid">
                                                    {rows.into_iter().map(|row| {
                                                        let highlight = ltl_rate_comparison_highlight(&row).unwrap_or("selectable");
                                                        let blocked = !ltl_rate_selection_allowed(&row);
                                                        let rate_id = row.rate_id.clone();
                                                        view! {
                                                            <div class="ltl-rate-option" class:blocked=move || blocked>
                                                                <span>{row.carrier}</span>
                                                                <span>{row.service_level}</span>
                                                                <span>{format!("{} days", row.transit_days)}</span>
                                                                <span>{ltl_format_cents(row.cost_cents)}</span>
                                                                <span>{ltl_format_cents(row.fuel_cents)}</span>
                                                                <span>{ltl_format_cents(row.accessorial_cents)}</span>
                                                                <span>{ltl_format_cents(row.total_cents)}</span>
                                                                <span>{ltl_format_cents(row.liability_limit_cents)}</span>
                                                                <span>{format!("{}%", row.reliability_score)}</span>
                                                                <strong>{highlight}</strong>
                                                                <button
                                                                    type="button"
                                                                    prop:disabled=blocked
                                                                    on:click=move |_| ltl_order_intake_select_carrier_signal(draft, rate_id.clone())
                                                                >
                                                                    "Select"
                                                                </button>
                                                            </div>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            }.into_view()
                                        }}
                                    </div>
                                    {move || {
                                        draft.get().carrier_selection.map(|selection| view! {
                                            <div class="ltl-carrier-selection-summary" aria-label="Selected carrier">
                                                <span>{format!("Selected: {}", selection.carrier)}</span>
                                                <span>{format!("Service: {}", selection.service_level)}</span>
                                                <span>{format!("Quote: {}", selection.quote_id)}</span>
                                                <span>{format!("Rate: {}", selection.rate_id)}</span>
                                                <span>{format!("Expires: {}", selection.expires_at)}</span>
                                                <button
                                                    type="button"
                                                    on:click=move |_| ltl_order_intake_prepare_tender_signal(draft)
                                                >
                                                    "Tender"
                                                </button>
                                            </div>
                                        })
                                    }}
                                    {move || {
                                        draft.get().tender.map(|tender| view! {
                                            <div class="ltl-tender-summary" aria-label="LTL tender">
                                                <span>{format!("Tender: {}", tender.status)}</span>
                                                <span>{format!("Carrier: {}", tender.carrier)}</span>
                                                <span>{format!("Sent: {}", tender.sent_at)}</span>
                                                <span>{format!("Actor: {}", tender.actor)}</span>
                                                <span>{format!("Confirmation: {}", tender.confirmation.unwrap_or_else(|| "-".to_string()))}</span>
                                                <span>{format!("Response: {}", tender.provider_response)}</span>
                                            </div>
                                        })
                                    }}
                                </div>
                            }.into_view(),
                            None => view! {
                                <div class="ltl-rating-empty">
                                    {ltl_rating_source_options().iter().map(|source| view! {
                                        <span>{source.label}</span>
                                    }).collect_view()}
                                </div>
                            }.into_view(),
                        }
                    }}
                </section>

                <section class="ltl-freight-lines" aria-label="Freight line items">
                    <div class="ltl-freight-lines-header">
                        <h3>"Freight Lines"</h3>
                        <button
                            type="button"
                            on:click=move |_| draft.update(ltl_order_intake_add_freight_line)
                        >
                            "Add Freight Line"
                        </button>
                    </div>
                    {move || {
                        let lines = draft.get().freight_lines;
                        if lines.is_empty() {
                            view! {
                                <div class="ltl-freight-lines-empty">"No freight lines"</div>
                            }.into_view()
                        } else {
                            view! {
                                <div class="ltl-freight-line-list">
                                    {lines.into_iter().enumerate().map(|(index, line)| {
                                        let line_number = index + 1;
                                        view! {
                                            <section class="ltl-freight-line" aria-label=format!("Freight line {line_number}")>
                                                <header>
                                                    <h4>{format!("Line {line_number}")}</h4>
                                                    <button
                                                        type="button"
                                                        on:click=move |_| draft.update(|draft| ltl_order_intake_remove_freight_line(draft, index))
                                                    >
                                                        "Remove"
                                                    </button>
                                                </header>
                                                <div class="ltl-freight-line-grid">
                                                    <label>
                                                        <span>"Pieces"</span>
                                                        <input
                                                            type="number"
                                                            min="0"
                                                            prop:value=line.pieces
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "pieces", event_target_value(&event))
                                                        />
                                                    </label>
                                                    <label>
                                                        <span>"Package"</span>
                                                        <input
                                                            type="text"
                                                            prop:value=line.package_type
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "package_type", event_target_value(&event))
                                                        />
                                                    </label>
                                                    <label>
                                                        <span>"Weight"</span>
                                                        <input
                                                            type="number"
                                                            min="0"
                                                            prop:value=line.weight
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "weight", event_target_value(&event))
                                                        />
                                                    </label>
                                                    <label>
                                                        <span>"Length"</span>
                                                        <input
                                                            type="number"
                                                            min="0"
                                                            prop:value=line.length
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "length", event_target_value(&event))
                                                        />
                                                    </label>
                                                    <label>
                                                        <span>"Width"</span>
                                                        <input
                                                            type="number"
                                                            min="0"
                                                            prop:value=line.width
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "width", event_target_value(&event))
                                                        />
                                                    </label>
                                                    <label>
                                                        <span>"Height"</span>
                                                        <input
                                                            type="number"
                                                            min="0"
                                                            prop:value=line.height
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "height", event_target_value(&event))
                                                        />
                                                    </label>
                                                    <label>
                                                        <span>"NMFC"</span>
                                                        <input
                                                            type="text"
                                                            prop:value=line.nmfc
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "nmfc", event_target_value(&event))
                                                        />
                                                    </label>
                                                    <label>
                                                        <span>"Class"</span>
                                                        <input
                                                            type="text"
                                                            prop:value=line.freight_class
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "freight_class", event_target_value(&event))
                                                        />
                                                    </label>
                                                    <label>
                                                        <span>"Commodity"</span>
                                                        <input
                                                            type="text"
                                                            prop:value=line.commodity
                                                            on:input=move |event| ltl_order_intake_update_line_signal(draft, index, "commodity", event_target_value(&event))
                                                        />
                                                    </label>
                                                </div>
                                                <div class="ltl-freight-line-flags">
                                                    <label>
                                                        <input
                                                            type="checkbox"
                                                            prop:checked=line.stackable
                                                            on:change=move |event| ltl_order_intake_update_line_flag_signal(draft, index, "stackable", event_target_checked(&event))
                                                        />
                                                        <span>"Stackable"</span>
                                                    </label>
                                                    <label>
                                                        <input
                                                            type="checkbox"
                                                            prop:checked=line.hazardous
                                                            on:change=move |event| ltl_order_intake_update_line_flag_signal(draft, index, "hazardous", event_target_checked(&event))
                                                        />
                                                        <span>"Hazardous"</span>
                                                    </label>
                                                    <label>
                                                        <input
                                                            type="checkbox"
                                                            prop:checked=line.temperature
                                                            on:change=move |event| ltl_order_intake_update_line_flag_signal(draft, index, "temperature", event_target_checked(&event))
                                                        />
                                                        <span>"Temperature"</span>
                                                    </label>
                                                </div>
                                            </section>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_view()
                        }
                    }}
                </section>
            </section>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ltl_order_table_contract_covers_task_one_columns_and_sorts() {
        assert_eq!(
            ltl_order_column_labels(),
            vec![
                "Order",
                "Status",
                "Customer",
                "Shipper",
                "Consignee",
                "Pickup",
                "Delivery ETA",
                "Carrier",
                "PRO",
                "Pieces",
                "Weight",
                "Class",
                "Revenue",
                "Cost",
                "Margin",
                "Exception",
            ]
        );

        assert_eq!(
            ltl_sortable_column_labels(),
            vec![
                "Status",
                "Customer",
                "Pickup",
                "Delivery ETA",
                "Carrier",
                "Margin",
                "Exception",
            ]
        );
    }

    #[test]
    fn ltl_order_sort_links_route_to_ltl_orders_query() {
        assert_eq!(ltl_sort_href("status"), "/ltl-orders?sort=status_asc");
        assert_eq!(
            ltl_sort_href("delivery_eta"),
            "/ltl-orders?sort=delivery_eta_asc"
        );
        assert_eq!(
            ltl_next_sort_href("status", "status_asc"),
            "/ltl-orders?sort=status_desc"
        );
        assert_eq!(
            ltl_next_sort_href("status", "carrier_desc"),
            "/ltl-orders?sort=status_asc"
        );
        assert_eq!(ltl_sort_aria("status", "status_asc"), "ascending");
        assert_eq!(ltl_sort_aria("status", "status_desc"), "descending");
        assert_eq!(ltl_sort_aria("status", "carrier_desc"), "none");
    }

    #[test]
    fn ltl_order_intake_validates_required_fields_and_preserves_drafts() {
        let mut draft = LtlOrderIntakeDraft {
            customer: "Saber Customer".to_string(),
            shipper: "Dallas Dock".to_string(),
            consignee: "Austin Receiver".to_string(),
            pickup_date: "2026-06-01".to_string(),
            delivery_date: "2026-06-03".to_string(),
            pieces: "4".to_string(),
            weight: "1800".to_string(),
            freight_class: "70".to_string(),
            billing_terms: "prepaid".to_string(),
            ..Default::default()
        };

        assert!(ltl_order_intake_required_errors(&draft).is_empty());

        draft.customer.clear();
        assert_eq!(
            ltl_order_intake_required_errors(&draft),
            vec!["customer_required"]
        );

        let saved = encode_ltl_order_intake_draft(&draft);
        let recovered = decode_ltl_order_intake_draft(&saved).expect("draft should recover");
        assert_eq!(recovered.shipper, "Dallas Dock");
        assert_eq!(
            ltl_order_intake_storage_key(Some(" Operator@SaberTechLogistics.com ")),
            "sabertms.ltl-orders.intake-draft.operator@sabertechlogistics.com"
        );
        assert_eq!(
            ltl_order_intake_storage_key(None),
            "sabertms.ltl-orders.intake-draft.workspace"
        );
        assert_eq!(ltl_order_intake_create_route(), "/api/ltl/orders");
    }

    #[test]
    fn ltl_freight_line_items_support_multiple_handling_units_and_independent_validation() {
        let mut draft = LtlOrderIntakeDraft::default();
        ltl_order_intake_add_freight_line(&mut draft);
        ltl_order_intake_add_freight_line(&mut draft);

        ltl_order_intake_update_freight_line(&mut draft, 0, "pieces", "2".to_string());
        ltl_order_intake_update_freight_line(&mut draft, 0, "package_type", "Pallet".to_string());
        ltl_order_intake_update_freight_line(&mut draft, 0, "weight", "900".to_string());
        ltl_order_intake_update_freight_line(&mut draft, 0, "length", "48".to_string());
        ltl_order_intake_update_freight_line(&mut draft, 0, "width", "40".to_string());
        ltl_order_intake_update_freight_line(&mut draft, 0, "height", "52".to_string());
        ltl_order_intake_update_freight_line(&mut draft, 0, "nmfc", "123456".to_string());
        ltl_order_intake_update_freight_line(&mut draft, 0, "freight_class", "70".to_string());
        ltl_order_intake_update_freight_line(&mut draft, 0, "commodity", "Machinery".to_string());
        ltl_order_intake_set_freight_line_flag(&mut draft, 0, "stackable", true);
        ltl_order_intake_set_freight_line_flag(&mut draft, 0, "hazardous", true);
        ltl_order_intake_set_freight_line_flag(&mut draft, 0, "temperature", true);

        assert_eq!(draft.freight_lines.len(), 2);
        assert!(draft.freight_lines[0].stackable);
        assert!(draft.freight_lines[0].hazardous);
        assert!(draft.freight_lines[0].temperature);

        assert_eq!(
            ltl_freight_line_validation_errors(&draft.freight_lines[0], 0),
            Vec::<LtlFreightLineError>::new()
        );
        assert_eq!(
            ltl_freight_line_validation_errors(&draft.freight_lines[1], 1),
            vec![
                LtlFreightLineError::new(1, "pieces_required"),
                LtlFreightLineError::new(1, "package_type_required"),
                LtlFreightLineError::new(1, "weight_required"),
                LtlFreightLineError::new(1, "dimensions_required"),
                LtlFreightLineError::new(1, "nmfc_required"),
                LtlFreightLineError::new(1, "freight_class_required"),
                LtlFreightLineError::new(1, "commodity_required"),
            ]
        );

        let recovered = decode_ltl_order_intake_draft(&encode_ltl_order_intake_draft(&draft))
            .expect("freight lines should recover");
        assert_eq!(recovered.freight_lines.len(), 2);
        assert_eq!(recovered.freight_lines[0].nmfc, "123456");
    }

    #[test]
    fn ltl_class_nmfc_density_validation_flags_invalid_values_and_boundaries() {
        let mut line = LtlFreightLineItem {
            pieces: "1".to_string(),
            package_type: "Pallet".to_string(),
            weight: "50".to_string(),
            length: "48".to_string(),
            width: "40".to_string(),
            height: "45".to_string(),
            nmfc: "123456".to_string(),
            freight_class: "150".to_string(),
            commodity: "Fixtures".to_string(),
            ..Default::default()
        };

        assert_eq!(ltl_freight_density_pcf(&line), Some(1.0));
        assert_eq!(ltl_density_suggested_class(1.0), Some("400"));
        assert!(ltl_freight_line_validation_errors(&line, 0)
            .contains(&LtlFreightLineError::new(0, "class_density_mismatch")));

        line.freight_class = "400".to_string();
        assert!(!ltl_freight_line_validation_errors(&line, 0)
            .contains(&LtlFreightLineError::new(0, "class_density_mismatch")));

        line.freight_class = "42".to_string();
        line.nmfc = "12-A".to_string();
        line.length = "0".to_string();
        line.package_type = "Loose".to_string();
        let errors = ltl_freight_line_validation_errors(&line, 0);
        assert!(errors.contains(&LtlFreightLineError::new(0, "invalid_freight_class")));
        assert!(errors.contains(&LtlFreightLineError::new(0, "invalid_nmfc")));
        assert!(errors.contains(&LtlFreightLineError::new(0, "invalid_dimensions")));
        assert!(errors.contains(&LtlFreightLineError::new(0, "invalid_package_type")));

        assert_eq!(ltl_density_suggested_class(50.0), Some("50"));
        assert_eq!(ltl_density_suggested_class(35.0), Some("55"));
        assert_eq!(ltl_density_suggested_class(22.5), Some("65"));
        assert_eq!(ltl_density_suggested_class(15.0), Some("70"));
        assert_eq!(ltl_density_suggested_class(12.0), Some("85"));
        assert_eq!(ltl_density_suggested_class(10.0), Some("92.5"));
        assert_eq!(ltl_density_suggested_class(8.0), Some("100"));
        assert_eq!(ltl_density_suggested_class(6.0), Some("125"));
        assert_eq!(ltl_density_suggested_class(4.0), Some("175"));
        assert_eq!(ltl_density_suggested_class(2.0), Some("250"));
        assert_eq!(ltl_density_suggested_class(1.0), Some("400"));
        assert_eq!(ltl_density_suggested_class(0.5), Some("500"));
    }

    #[test]
    fn ltl_accessorial_selection_uses_stable_codes_for_rating_billing_and_audit() {
        assert_eq!(
            ltl_accessorial_options()
                .iter()
                .map(|option| (option.code, option.label))
                .collect::<Vec<_>>(),
            vec![
                ("liftgate", "Liftgate"),
                ("residential", "Residential"),
                ("inside_pickup", "Inside Pickup"),
                ("inside_delivery", "Inside Delivery"),
                ("limited_access", "Limited Access"),
                ("appointment", "Appointment"),
                ("notify_before_delivery", "Notify Before Delivery"),
                ("hazardous", "Hazardous"),
                ("sort_and_segregation", "Sort and Segregation"),
                ("freeze_protection", "Freeze Protection"),
                ("detention", "Detention"),
            ]
        );

        let mut draft = LtlOrderIntakeDraft::default();
        ltl_order_intake_set_accessorial(&mut draft, "hazardous", true);
        ltl_order_intake_set_accessorial(&mut draft, "liftgate", true);
        ltl_order_intake_set_accessorial(&mut draft, "not_supported", true);

        assert_eq!(draft.accessorial_codes, vec!["liftgate", "hazardous"]);
        assert_eq!(
            ltl_order_intake_accessorial_payload(&draft),
            vec!["liftgate", "hazardous"]
        );
        assert_eq!(
            ltl_accessorial_rating_codes(&draft),
            vec!["liftgate", "hazardous"]
        );
        assert_eq!(
            ltl_accessorial_billing_codes(&draft),
            vec!["liftgate", "hazardous"]
        );
        assert_eq!(
            ltl_accessorial_audit_changes(&[], &draft.accessorial_codes),
            vec![
                "accessorial_added:liftgate".to_string(),
                "accessorial_added:hazardous".to_string()
            ]
        );

        let before = draft.accessorial_codes.clone();
        ltl_order_intake_set_accessorial(&mut draft, "liftgate", false);
        ltl_order_intake_set_accessorial(&mut draft, "detention", true);

        assert_eq!(draft.accessorial_codes, vec!["hazardous", "detention"]);
        assert_eq!(
            ltl_accessorial_audit_changes(&before, &draft.accessorial_codes),
            vec![
                "accessorial_added:detention".to_string(),
                "accessorial_removed:liftgate".to_string()
            ]
        );
    }

    #[test]
    fn ltl_rating_workflow_tracks_sources_responses_quotes_rates_and_expiration() {
        assert_eq!(ltl_order_rating_route(), "/api/ltl/orders/rates");
        assert_eq!(
            ltl_rating_source_options()
                .iter()
                .map(|source| (source.code, source.label))
                .collect::<Vec<_>>(),
            vec![
                ("contracted_carriers", "Contracted Carriers"),
                ("carrier_apis", "Carrier APIs"),
                ("tariffs", "Tariffs"),
                ("internal_rate_tables", "Internal Rate Tables"),
            ]
        );

        let draft = LtlOrderIntakeDraft {
            customer: "Saber Customer".to_string(),
            shipper: "Dallas Dock".to_string(),
            consignee: "Austin Receiver".to_string(),
            pickup_date: "2026-06-01".to_string(),
            delivery_date: "2026-06-03".to_string(),
            pieces: "4".to_string(),
            weight: "1800".to_string(),
            freight_class: "70".to_string(),
            commodity: "Fixtures".to_string(),
            billing_terms: "prepaid".to_string(),
            ..Default::default()
        };
        let mut rating_request = ltl_order_intake_prepare_rating_request(&draft);

        assert_eq!(rating_request.state, "requested");
        assert_eq!(
            rating_request
                .source_responses
                .iter()
                .map(|response| (response.source.as_str(), response.state.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("contracted_carriers", "pending"),
                ("carrier_apis", "pending"),
                ("tariffs", "pending"),
                ("internal_rate_tables", "pending"),
            ]
        );

        ltl_order_rating_record_available(
            &mut rating_request,
            "contracted_carriers",
            "quote-100",
            "rate-200",
            "2026-06-02T12:00:00Z",
        );
        ltl_order_rating_record_unavailable(
            &mut rating_request,
            "carrier_apis",
            "provider_timeout",
        );
        ltl_order_rating_record_failed(&mut rating_request, "tariffs", "tariff_lookup_failed");

        assert_eq!(rating_request.state, "partial");
        assert_eq!(rating_request.quote_id.as_deref(), Some("quote-100"));
        assert_eq!(rating_request.rate_id.as_deref(), Some("rate-200"));
        assert_eq!(
            rating_request.expires_at.as_deref(),
            Some("2026-06-02T12:00:00Z")
        );
        assert_eq!(
            ltl_order_rating_response_state(&rating_request, "carrier_apis"),
            Some("unavailable")
        );
        assert_eq!(
            ltl_order_rating_response_state(&rating_request, "tariffs"),
            Some("failed")
        );
    }

    #[test]
    fn ltl_rate_comparison_ranks_costs_flags_expired_and_blocks_invalid_selection() {
        let rates = vec![
            LtlRateComparisonOption {
                carrier: "Carrier B".to_string(),
                service_level: "Economy".to_string(),
                transit_days: 4,
                cost_cents: 98000,
                fuel_cents: 16000,
                accessorial_cents: 9000,
                liability_limit_cents: 500000,
                reliability_score: 82,
                quote_id: "quote-b".to_string(),
                rate_id: "rate-b".to_string(),
                expires_at: "2026-06-02T12:00:00Z".to_string(),
                valid: true,
            },
            LtlRateComparisonOption {
                carrier: "Carrier A".to_string(),
                service_level: "Priority".to_string(),
                transit_days: 2,
                cost_cents: 105000,
                fuel_cents: 14000,
                accessorial_cents: 7000,
                liability_limit_cents: 750000,
                reliability_score: 94,
                quote_id: "quote-a".to_string(),
                rate_id: "rate-a".to_string(),
                expires_at: "2026-06-04T12:00:00Z".to_string(),
                valid: true,
            },
            LtlRateComparisonOption {
                carrier: "Carrier C".to_string(),
                service_level: "Standard".to_string(),
                transit_days: 3,
                cost_cents: 87000,
                fuel_cents: 11000,
                accessorial_cents: 5000,
                liability_limit_cents: 300000,
                reliability_score: 76,
                quote_id: "quote-c".to_string(),
                rate_id: "rate-c".to_string(),
                expires_at: "2026-05-01T12:00:00Z".to_string(),
                valid: true,
            },
        ];

        let comparison = ltl_compare_rate_options(&rates, "2026-06-01T00:00:00Z");

        assert_eq!(
            comparison
                .iter()
                .map(|row| (
                    row.carrier.as_str(),
                    row.service_level.as_str(),
                    row.total_cents,
                    row.transit_days,
                    row.liability_limit_cents,
                    row.reliability_score,
                    row.selection_state.as_str(),
                ))
                .collect::<Vec<_>>(),
            vec![
                ("Carrier B", "Economy", 123000, 4, 500000, 82, "selectable"),
                ("Carrier A", "Priority", 126000, 2, 750000, 94, "selectable"),
                ("Carrier C", "Standard", 103000, 3, 300000, 76, "expired"),
            ]
        );

        assert_eq!(
            ltl_rate_comparison_highlight(&comparison[2]),
            Some("expired")
        );
        assert!(ltl_rate_selection_allowed(&comparison[0]));
        assert!(!ltl_rate_selection_allowed(&comparison[2]));
    }

    #[test]
    fn ltl_carrier_selection_requires_valid_rate_override_permission_reason_and_audit() {
        assert_eq!(
            ltl_order_carrier_selection_route(":order_id"),
            "/api/ltl/orders/:order_id/carrier-selection"
        );

        let lowest = LtlRateComparisonRow {
            carrier: "Carrier B".to_string(),
            service_level: "Economy".to_string(),
            transit_days: 4,
            cost_cents: 98000,
            fuel_cents: 16000,
            accessorial_cents: 9000,
            total_cents: 123000,
            liability_limit_cents: 500000,
            reliability_score: 82,
            quote_id: "quote-b".to_string(),
            rate_id: "rate-b".to_string(),
            expires_at: "2026-06-02T12:00:00Z".to_string(),
            selection_state: "selectable".to_string(),
        };
        let preferred = LtlRateComparisonRow {
            carrier: "Carrier A".to_string(),
            service_level: "Priority".to_string(),
            transit_days: 2,
            cost_cents: 105000,
            fuel_cents: 14000,
            accessorial_cents: 7000,
            total_cents: 126000,
            liability_limit_cents: 750000,
            reliability_score: 94,
            quote_id: "quote-a".to_string(),
            rate_id: "rate-a".to_string(),
            expires_at: "2026-06-04T12:00:00Z".to_string(),
            selection_state: "selectable".to_string(),
        };
        let expired = LtlRateComparisonRow {
            carrier: "Carrier C".to_string(),
            service_level: "Standard".to_string(),
            transit_days: 3,
            cost_cents: 87000,
            fuel_cents: 11000,
            accessorial_cents: 5000,
            total_cents: 103000,
            liability_limit_cents: 300000,
            reliability_score: 76,
            quote_id: "quote-c".to_string(),
            rate_id: "rate-c".to_string(),
            expires_at: "2026-05-01T12:00:00Z".to_string(),
            selection_state: "expired".to_string(),
        };
        let rows = vec![lowest.clone(), preferred.clone(), expired.clone()];

        assert_eq!(
            ltl_select_carrier_from_rate(
                &rows,
                "rate-b",
                "lowest_cost",
                "routing_guide",
                false,
                "",
            )
            .expect("lowest cost should select")
            .carrier,
            "Carrier B"
        );
        assert_eq!(
            ltl_select_carrier_from_rate(
                &rows,
                "rate-a",
                "lowest_cost",
                "routing_guide",
                false,
                "Expedite customer request",
            )
            .unwrap_err(),
            "carrier_selection_override_permission_required"
        );
        assert_eq!(
            ltl_select_carrier_from_rate(
                &rows,
                "rate-a",
                "lowest_cost",
                "routing_guide",
                true,
                "",
            )
            .unwrap_err(),
            "carrier_selection_override_reason_required"
        );
        assert_eq!(
            ltl_select_carrier_from_rate(
                &rows,
                "rate-c",
                "lowest_cost",
                "routing_guide",
                true,
                "Testing expired",
            )
            .unwrap_err(),
            "carrier_selection_rate_invalid"
        );

        let selection = ltl_select_carrier_from_rate(
            &rows,
            "rate-a",
            "lowest_cost",
            "routing_guide",
            true,
            "Expedite customer request",
        )
        .expect("permitted override should select");

        assert_eq!(selection.carrier, "Carrier A");
        assert_eq!(selection.quote_id, "quote-a");
        assert_eq!(selection.rate_id, "rate-a");
        assert_eq!(selection.service_level, "Priority");
        assert_eq!(selection.expires_at, "2026-06-04T12:00:00Z");
        assert_eq!(
            selection.override_reason.as_deref(),
            Some("Expedite customer request")
        );
        assert_eq!(
            ltl_carrier_selection_audit_event(&selection),
            "carrier_selected:Carrier A:quote-a:rate-a:override"
        );
    }

    #[test]
    fn ltl_tender_workflow_records_status_confirmation_actor_response_and_retry_rules() {
        assert_eq!(
            ltl_order_tender_route(":order_id"),
            "/api/ltl/orders/:order_id/tenders"
        );
        assert_eq!(
            ltl_order_tender_retry_route(":order_id", ":tender_id"),
            "/api/ltl/orders/:order_id/tenders/:tender_id/retry"
        );

        let selection = LtlCarrierSelectionDraft {
            carrier: "Carrier A".to_string(),
            reason: "lowest_cost".to_string(),
            quote_id: "quote-a".to_string(),
            rate_id: "rate-a".to_string(),
            service_level: "Priority".to_string(),
            expires_at: "2026-06-04T12:00:00Z".to_string(),
            override_required: false,
            override_reason: None,
        };

        let mut tender = ltl_prepare_carrier_tender(
            &selection,
            "operator@saber.example",
            "2026-06-01T14:00:00Z",
            "provider-request-1",
        )
        .expect("selected carrier should tender");

        assert_eq!(tender.status, "sent");
        assert_eq!(tender.carrier, "Carrier A");
        assert_eq!(tender.confirmation.as_deref(), None);
        assert_eq!(tender.sent_at, "2026-06-01T14:00:00Z");
        assert_eq!(tender.actor, "operator@saber.example");
        assert_eq!(tender.provider_response, "provider-request-1");
        assert_eq!(
            ltl_tender_audit_event(&tender),
            "tender_sent:Carrier A:quote-a:rate-a:operator@saber.example"
        );

        ltl_record_tender_response(
            &mut tender,
            "accepted",
            Some("CONF-123"),
            "accepted by provider",
        );
        assert_eq!(tender.status, "accepted");
        assert_eq!(tender.confirmation.as_deref(), Some("CONF-123"));
        assert_eq!(tender.provider_response, "accepted by provider");

        ltl_record_tender_response(&mut tender, "failed", None, "provider timeout");
        assert_eq!(
            ltl_retry_failed_tender(
                &tender,
                false,
                "operator@saber.example",
                "2026-06-01T14:05:00Z",
            )
            .unwrap_err(),
            "ltl_tender_retry_not_permitted"
        );

        let retry = ltl_retry_failed_tender(
            &tender,
            true,
            "operator@saber.example",
            "2026-06-01T14:05:00Z",
        )
        .expect("permitted failed tender retry should be prepared");
        assert_eq!(retry.status, "retry_pending");
        assert_eq!(retry.retry_of.as_deref(), tender.tender_id.as_deref());
        assert_eq!(retry.actor, "operator@saber.example");
        assert_eq!(retry.sent_at, "2026-06-01T14:05:00Z");

        tender.status = "accepted".to_string();
        assert_eq!(
            ltl_retry_failed_tender(
                &tender,
                true,
                "operator@saber.example",
                "2026-06-01T14:10:00Z",
            )
            .unwrap_err(),
            "ltl_tender_retry_requires_failed_status"
        );
    }
}
