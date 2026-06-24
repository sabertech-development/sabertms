use crate::browser_time::browser_utc_now;
use chrono::{DateTime, Utc};
#[cfg(test)]
use chrono::{Datelike, Duration, FixedOffset, Timelike};
use gloo_net::http::Request;
use gloo_timers::callback::Timeout;
use leptos::*;
use leptos_router::{use_navigate, use_query_map};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

const EDI_TENDER_TABLE_ROUTE: &str = "/api/loadboard/loads/tenders";
const EDI_TENDER_EXPORT_ROUTE: &str = "/api/loadboard/loads/tenders/export";
const EDI_TENDER_BULK_ROUTE: &str = "/api/loadboard/loads/tenders/bulk";
const EDI_TENDER_TASK_CREATE_ROUTE: &str = "/api/dashboard/actions/create-task";
const EDI_SESSION_ROUTE: &str = "/api/auth/session";
const EDI_USER_PREFERENCES_ROUTE: &str = "/api/users/me/preferences/edi-tenders";
const EDI_TENDER_ACCEPT_ROUTE_CONTRACT: &str =
    "POST /api/loadboard/loads/tenders/:tender_id/accept";
const EDI_TENDER_REJECT_ROUTE_CONTRACT: &str =
    "POST /api/loadboard/loads/tenders/:tender_id/reject";
const EDI_TENDER_CSRF_HEADER: &str = "x-sabertms-csrf: loads.v1";
const EDI_TENDER_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const EDI_TENDER_DEGRADATION_POLICY: &str = "Keep unaffected tender workflows usable";
const EDI_SEARCH_DEBOUNCE_MS: u32 = 350;
const EDI_BROAD_EMPTY_SEARCH_ROW_LIMIT: usize = 250;
const EDI_DEFAULT_PAGE_LIMIT: usize = 50;

const EDI_TENDER_TABS: &[&str] = &[
    "Incoming",
    "Pending Review",
    "Accepted",
    "Rejected",
    "Response Issues",
];

const EDI_WORKSPACE_SCOPE: &str = "workspace";

#[cfg(test)]
const EDI_COMMAND_CONTROLS: &[EdiCommandControl] = &[
    EdiCommandControl::filter("q", "Search"),
    EdiCommandControl::filter("lifecycle", "Status"),
    EdiCommandControl::filter("customer", "Customer"),
    EdiCommandControl::filter("partner", "Partner"),
    EdiCommandControl::filter("date_range", "Date"),
    EdiCommandControl::filter("deadline", "Deadline"),
    EdiCommandControl::filter("lane", "Lane"),
    EdiCommandControl::filter("mode", "Mode"),
    EdiCommandControl::filter("exception", "Exception"),
    EdiCommandControl::action("refresh", "Refresh"),
    EdiCommandControl::action("export", "Export"),
    EdiCommandControl::action("bulk", "Bulk"),
    EdiCommandControl::action("create_task", "Task"),
];

const EDI_TENDER_TABLE_COLUMNS: &[EdiTenderTableColumn] = &[
    EdiTenderTableColumn::open("tender_id", "Tender", 150),
    EdiTenderTableColumn::open("customer", "Customer", 190),
    EdiTenderTableColumn::open("partner", "Partner", 150),
    EdiTenderTableColumn::open("status", "Status", 125),
    EdiTenderTableColumn::open("response_deadline", "Deadline", 150),
    EdiTenderTableColumn::open("time_remaining", "Time Left", 125),
    EdiTenderTableColumn::open("origin", "Origin", 180),
    EdiTenderTableColumn::open("destination", "Destination", 180),
    EdiTenderTableColumn::open("equipment", "Equipment", 130),
    EdiTenderTableColumn::restricted("rate", "Rate", 120, "loads.tenders.pricing"),
    EdiTenderTableColumn::open("next_action", "Next Action", 160),
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct EdiTenderTableColumn {
    id: &'static str,
    label: &'static str,
    min_width_px: u16,
    permission: Option<&'static str>,
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct EdiCommandControl {
    id: &'static str,
    label: &'static str,
    kind: &'static str,
}

#[cfg(test)]
impl EdiCommandControl {
    const fn filter(id: &'static str, label: &'static str) -> Self {
        Self {
            id,
            label,
            kind: "filter",
        }
    }

    const fn action(id: &'static str, label: &'static str) -> Self {
        Self {
            id,
            label,
            kind: "action",
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
struct EdiCommandFilters {
    query: String,
    status: String,
    customer: String,
    partner: String,
    owner: String,
    date_range: String,
    deadline: String,
    pickup_window: String,
    delivery_window: String,
    updated: String,
    lane: String,
    mode: String,
    equipment: String,
    commodity: String,
    pricing_state: String,
    capacity_state: String,
    duplicate_state: String,
    validation_state: String,
    edi_api_state: String,
    exception: String,
    archive_scope: String,
    sort: String,
    limit: String,
    cursor: String,
}

impl EdiCommandFilters {
    fn from_pairs(pairs: &[(&str, &str)]) -> Self {
        let mut filters = Self::default();
        for (key, value) in pairs {
            filters.set(key, value);
        }
        filters
    }

    fn from_query_string(query: &str) -> Self {
        let pairs = query
            .trim_start_matches('?')
            .split('&')
            .filter(|part| !part.is_empty())
            .filter_map(|part| {
                let (key, value) = part.split_once('=').unwrap_or((part, ""));
                Some((
                    urlencoding::decode(key).ok()?.to_string(),
                    urlencoding::decode(value).ok()?.to_string(),
                ))
            })
            .collect::<Vec<_>>();
        let borrowed = pairs
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
            .collect::<Vec<_>>();
        Self::from_pairs(&borrowed)
    }

    fn set(&mut self, key: &str, value: &str) {
        let value = value.trim().to_string();
        match key {
            "q" => self.query = value,
            "status" => self.status = value,
            "customer" => self.customer = value,
            "partner" => self.partner = value,
            "owner" => self.owner = value,
            "date_range" => self.date_range = value,
            "deadline" => self.deadline = value,
            "pickup_window" => self.pickup_window = value,
            "delivery_window" => self.delivery_window = value,
            "updated" => self.updated = value,
            "lane" => self.lane = value,
            "mode" => self.mode = value,
            "equipment" => self.equipment = value,
            "commodity" => self.commodity = value,
            "pricing_state" => self.pricing_state = value,
            "capacity_state" => self.capacity_state = value,
            "duplicate_state" => self.duplicate_state = value,
            "validation_state" => self.validation_state = value,
            "edi_api_state" => self.edi_api_state = value,
            "exception" => self.exception = value,
            "archive_scope" => self.archive_scope = normalize_edi_archive_scope(&value).to_string(),
            "sort" => self.sort = normalize_edi_sort_token(&value),
            "limit" => self.limit = normalize_edi_page_limit(&value).to_string(),
            "cursor" => self.cursor = normalize_edi_page_cursor(&value).to_string(),
            _ => {}
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct EdiFilterChip {
    id: &'static str,
    label: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct EdiCommandPermissions {
    can_export: bool,
    can_bulk_review: bool,
    can_create_task: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderExportAction {
    route: String,
    disabled_reason: Option<&'static str>,
    columns: Vec<&'static str>,
    redacted_fields: Vec<&'static str>,
    audit_required: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderBulkAction {
    action: &'static str,
    method: &'static str,
    route: &'static str,
    csrf_header: &'static str,
    idempotency_header: &'static str,
    idempotency_key: String,
    confirmed: bool,
    tender_ids: Vec<String>,
    duplicate_count: usize,
    disabled_reason: Option<&'static str>,
    audit_preview: &'static str,
    audit_confirmed: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct EdiTenderTaskCreationPayload {
    title: String,
    source_record_kind: String,
    source_record_id: String,
    source_condition: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct EdiTenderInternalNoteRecord {
    id: String,
    #[serde(default)]
    author: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    visibility: Option<String>,
    #[serde(default)]
    restricted: bool,
    #[serde(default)]
    delete_route: Option<String>,
}

impl EdiTenderTableColumn {
    const fn open(id: &'static str, label: &'static str, min_width_px: u16) -> Self {
        Self {
            id,
            label,
            min_width_px,
            permission: None,
        }
    }

    const fn restricted(
        id: &'static str,
        label: &'static str,
        min_width_px: u16,
        permission: &'static str,
    ) -> Self {
        Self {
            id,
            label,
            min_width_px,
            permission: Some(permission),
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct EdiTenderListResponse {
    #[serde(default)]
    tenders: Vec<EdiTenderRecord>,
    #[serde(default)]
    next_cursor: Option<usize>,
    #[serde(default)]
    limit: usize,
    #[serde(default)]
    cursor: usize,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct EdiTenderRecord {
    id: String,
    source: String,
    customer: String,
    #[serde(default)]
    inbound_receipt: Option<EdiTenderInboundReceiptRecord>,
    #[serde(default)]
    trading_partner: Option<String>,
    #[serde(default)]
    partner_account: Option<String>,
    #[serde(default)]
    partner_contact: Option<String>,
    #[serde(default)]
    communication_channel: Option<String>,
    #[serde(default)]
    integration_state: Option<String>,
    #[serde(default)]
    partner_config_route: Option<String>,
    #[serde(default)]
    partner_connection_state: Option<String>,
    #[serde(default)]
    partner_last_inbound_at: Option<String>,
    #[serde(default)]
    partner_last_outbound_at: Option<String>,
    #[serde(default)]
    partner_failed_message_count: Option<u32>,
    #[serde(default)]
    partner_ack_delay: Option<String>,
    #[serde(default)]
    partner_retry_backlog_count: Option<u32>,
    #[serde(default)]
    partner_health_route: Option<String>,
    #[serde(default)]
    partner_affected_tenders_route: Option<String>,
    #[serde(default)]
    partner_health_alert_state: Option<String>,
    #[serde(default)]
    partner_health_alert_threshold: Option<String>,
    #[serde(default)]
    request_change_supported: bool,
    #[serde(default)]
    request_change_route: Option<String>,
    #[serde(default)]
    request_change_fields: Vec<String>,
    #[serde(default)]
    request_change_ack_state: Option<String>,
    #[serde(default)]
    hold_route: Option<String>,
    #[serde(default)]
    hold_release_route: Option<String>,
    #[serde(default)]
    hold_state: Option<String>,
    #[serde(default)]
    assign_owner_route: Option<String>,
    #[serde(default)]
    owner_assignment_actor: Option<String>,
    #[serde(default)]
    owner_assignment_at: Option<String>,
    #[serde(default)]
    owner_assignment_reason: Option<String>,
    #[serde(default)]
    owner_notification_state: Option<String>,
    origin: String,
    destination: String,
    pickup_at: String,
    delivery_at: String,
    #[serde(default)]
    route_timezone: Option<String>,
    #[serde(default)]
    stops: Vec<EdiTenderStopRecord>,
    #[serde(default)]
    response_deadline_at: Option<String>,
    #[serde(default)]
    response_deadline_source: Option<String>,
    #[serde(default)]
    response_deadline_timezone: Option<String>,
    #[serde(default)]
    response_deadline_business_window: Option<String>,
    #[serde(default)]
    response_deadline_after_hours_rule: Option<String>,
    #[serde(default)]
    response_deadline_calendar_state: Option<String>,
    #[serde(default)]
    response_deadline_holiday_name: Option<String>,
    #[serde(default)]
    response_sla_state: Option<String>,
    #[serde(default)]
    response_sla_alert_route: Option<String>,
    #[serde(default)]
    response_sla_priority: Option<String>,
    #[serde(default)]
    response_sla_customer_critical: bool,
    #[serde(default)]
    response_sla_audit_state: Option<String>,
    #[serde(default)]
    response_sla_alerts: Vec<EdiTenderResponseSlaAlertRecord>,
    #[serde(default)]
    tender_version: Option<u32>,
    #[serde(default)]
    current_tender_version: Option<u32>,
    #[serde(default)]
    previous_tender_version: Option<u32>,
    #[serde(default)]
    superseded_by_tender_id: Option<String>,
    #[serde(default)]
    tender_revision_route: Option<String>,
    #[serde(default)]
    tender_revision_audit_state: Option<String>,
    #[serde(default)]
    tender_update_state: Option<String>,
    #[serde(default)]
    tender_revision_changes: Vec<EdiTenderRevisionChangeRecord>,
    #[serde(default)]
    cancellation_state: Option<String>,
    #[serde(default)]
    cancellation_received_at: Option<String>,
    #[serde(default)]
    cancellation_reason_code: Option<String>,
    #[serde(default)]
    cancellation_source: Option<String>,
    #[serde(default)]
    cancellation_route: Option<String>,
    #[serde(default)]
    cancellation_audit_state: Option<String>,
    #[serde(default)]
    cancellation_notification_state: Option<String>,
    #[serde(default)]
    cancellation_related_load_state: Option<String>,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    equipment: Option<String>,
    #[serde(default)]
    weight: Option<String>,
    #[serde(default)]
    commodity: Option<String>,
    #[serde(default)]
    dimensions: Option<String>,
    #[serde(default)]
    temperature: Option<String>,
    #[serde(default)]
    hazmat: Option<String>,
    #[serde(default)]
    accessorials: Vec<String>,
    #[serde(default)]
    special_instructions: Option<String>,
    #[serde(default)]
    auto_accept_blockers: Vec<String>,
    #[serde(default)]
    auto_accept_rule_route: Option<String>,
    #[serde(default)]
    auto_accept_execution_route: Option<String>,
    #[serde(default)]
    auto_accept_execution_state: Option<String>,
    #[serde(default)]
    auto_accept_audit_state: Option<String>,
    #[serde(default)]
    auto_accept_rules: Vec<EdiTenderAutoAcceptRuleRecord>,
    #[serde(default)]
    auto_reject_rule_route: Option<String>,
    #[serde(default)]
    auto_reject_execution_route: Option<String>,
    #[serde(default)]
    auto_reject_execution_state: Option<String>,
    #[serde(default)]
    auto_reject_audit_state: Option<String>,
    #[serde(default)]
    auto_reject_reason_code: Option<String>,
    #[serde(default)]
    auto_reject_rules: Vec<EdiTenderAutoRejectRuleRecord>,
    #[serde(default)]
    handling_rule_route: Option<String>,
    #[serde(default)]
    handling_rule_conflict_route: Option<String>,
    #[serde(default)]
    handling_rule_conflict_state: Option<String>,
    #[serde(default)]
    handling_rule_audit_state: Option<String>,
    #[serde(default)]
    handling_rules: Vec<EdiTenderHandlingRuleRecord>,
    #[serde(default)]
    rate: Option<String>,
    #[serde(default)]
    expected_revenue: Option<String>,
    #[serde(default)]
    fuel_surcharge: Option<String>,
    #[serde(default)]
    accessorial_total: Option<String>,
    #[serde(default)]
    margin_estimate: Option<String>,
    #[serde(default)]
    pricing_notes: Option<String>,
    #[serde(default)]
    pricing_review_route: Option<String>,
    #[serde(default)]
    pricing_review_queue: Option<String>,
    #[serde(default)]
    pricing_review_outcome: Option<String>,
    #[serde(default)]
    pricing_notification_state: Option<String>,
    #[serde(default)]
    pricing_audit_state: Option<String>,
    #[serde(default)]
    pricing_rules: Vec<EdiTenderPricingRuleRecord>,
    #[serde(default)]
    capacity_state: Option<String>,
    #[serde(default)]
    lane_capacity: Option<String>,
    #[serde(default)]
    carrier_availability: Option<String>,
    #[serde(default)]
    equipment_availability: Option<String>,
    #[serde(default)]
    internal_constraints: Vec<String>,
    #[serde(default)]
    capacity_source: Option<String>,
    #[serde(default)]
    capacity_review_route: Option<String>,
    #[serde(default)]
    capacity_review_queue: Option<String>,
    #[serde(default)]
    capacity_review_outcome: Option<String>,
    #[serde(default)]
    capacity_notification_state: Option<String>,
    #[serde(default)]
    capacity_blocker_task_route: Option<String>,
    #[serde(default)]
    capacity_audit_state: Option<String>,
    #[serde(default)]
    capacity_rules: Vec<EdiTenderCapacityRuleRecord>,
    #[serde(default)]
    pricing_state: Option<String>,
    #[serde(default)]
    conflict_state: Option<String>,
    #[serde(default)]
    payload_identifier: Option<String>,
    #[serde(default)]
    duplicate_candidates: Vec<EdiTenderDuplicateCandidateRecord>,
    #[serde(default)]
    duplicate_resolution_route: Option<String>,
    #[serde(default)]
    validation_state: Option<String>,
    #[serde(default)]
    validation_route: Option<String>,
    #[serde(default)]
    validation_audit_state: Option<String>,
    #[serde(default)]
    validation_checks: Vec<EdiTenderValidationCheckRecord>,
    #[serde(default)]
    validation_errors: Vec<EdiTenderValidationIssueRecord>,
    #[serde(default)]
    edi_api_state: Option<String>,
    #[serde(default)]
    response_retry_route: Option<String>,
    #[serde(default)]
    response_retry_state: Option<String>,
    #[serde(default)]
    response_retry_rate_limit_state: Option<String>,
    #[serde(default)]
    response_retry_last_failure: Option<String>,
    #[serde(default)]
    partner_ack_state: Option<String>,
    #[serde(default)]
    partner_ack_control_number: Option<String>,
    #[serde(default)]
    partner_ack_payload_route: Option<String>,
    #[serde(default)]
    partner_ack_received_at: Option<String>,
    #[serde(default)]
    partner_ack_deadline_at: Option<String>,
    #[serde(default)]
    partner_ack_timeout_state: Option<String>,
    #[serde(default)]
    partner_ack_rejection_reason: Option<String>,
    #[serde(default)]
    partner_ack_audit_state: Option<String>,
    #[serde(default)]
    partner_ack_route: Option<String>,
    #[serde(default)]
    task_creation_route: Option<String>,
    #[serde(default)]
    active_task_route: Option<String>,
    #[serde(default)]
    active_task_condition: Option<String>,
    #[serde(default)]
    task_creation_audit_state: Option<String>,
    #[serde(default)]
    internal_notes: Vec<EdiTenderInternalNoteRecord>,
    #[serde(default)]
    internal_note_create_route: Option<String>,
    #[serde(default)]
    internal_note_audit_state: Option<String>,
    #[serde(default)]
    parser_version: Option<String>,
    #[serde(default)]
    parse_result: Option<String>,
    #[serde(default)]
    parse_route: Option<String>,
    #[serde(default)]
    parse_failure_route: Option<String>,
    #[serde(default)]
    parse_failure_destination: Option<String>,
    #[serde(default)]
    parse_audit_state: Option<String>,
    #[serde(default)]
    control_numbers: Vec<String>,
    #[serde(default)]
    parsed_payload_fields: Vec<EdiTenderParsedFieldRecord>,
    #[serde(default)]
    raw_payload: Option<String>,
    #[serde(default)]
    raw_payload_audit_route: Option<String>,
    #[serde(default)]
    raw_payload_retention_window: Option<String>,
    #[serde(default)]
    parsed_payload_retention_window: Option<String>,
    #[serde(default)]
    acknowledgment_retention_window: Option<String>,
    #[serde(default)]
    response_payload_retention_window: Option<String>,
    #[serde(default)]
    parser_log_retention_window: Option<String>,
    #[serde(default)]
    payload_retention_hold_state: Option<String>,
    #[serde(default)]
    payload_retention_hold_reason: Option<String>,
    #[serde(default)]
    payload_cleanup_route: Option<String>,
    #[serde(default)]
    payload_hard_delete_route: Option<String>,
    #[serde(default)]
    payload_hard_delete_state: Option<String>,
    #[serde(default)]
    payload_retention_audit_state: Option<String>,
    #[serde(default)]
    payload_replay_state: Option<String>,
    #[serde(default)]
    payload_replay_scope: Option<String>,
    #[serde(default)]
    payload_replay_route: Option<String>,
    #[serde(default)]
    payload_replay_idempotency_key: Option<String>,
    #[serde(default)]
    payload_backfill_state: Option<String>,
    #[serde(default)]
    payload_backfill_route: Option<String>,
    #[serde(default)]
    payload_backfill_idempotency_key: Option<String>,
    #[serde(default)]
    payload_replay_success_count: Option<u32>,
    #[serde(default)]
    payload_replay_skipped_count: Option<u32>,
    #[serde(default)]
    payload_replay_conflict_count: Option<u32>,
    #[serde(default)]
    payload_replay_failure_count: Option<u32>,
    #[serde(default)]
    payload_replay_audit_state: Option<String>,
    #[serde(default)]
    dead_letter_state: Option<String>,
    #[serde(default)]
    dead_letter_direction: Option<String>,
    #[serde(default)]
    dead_letter_reason: Option<String>,
    #[serde(default)]
    dead_letter_retry_eligible: Option<String>,
    #[serde(default)]
    dead_letter_retry_count: Option<u32>,
    #[serde(default)]
    dead_letter_next_retry_at: Option<String>,
    #[serde(default)]
    dead_letter_retry_route: Option<String>,
    #[serde(default)]
    dead_letter_suppress_route: Option<String>,
    #[serde(default)]
    dead_letter_correction_route: Option<String>,
    #[serde(default)]
    dead_letter_audit_state: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    references: Vec<String>,
    state: String,
    #[serde(default)]
    load_id: Option<String>,
    #[serde(default)]
    related_load_route: Option<String>,
    #[serde(default)]
    link_existing_load_route: Option<String>,
    #[serde(default)]
    link_existing_load_candidate: Option<String>,
    #[serde(default)]
    link_existing_load_state: Option<String>,
    #[serde(default)]
    link_existing_load_audit_state: Option<String>,
    #[serde(default)]
    load_creation_route: Option<String>,
    #[serde(default)]
    load_creation_state: Option<String>,
    #[serde(default)]
    load_creation_mapping_state: Option<String>,
    #[serde(default)]
    load_creation_audit_state: Option<String>,
    #[serde(default)]
    load_rollback_state: Option<String>,
    #[serde(default)]
    load_rollback_route: Option<String>,
    #[serde(default)]
    load_rollback_reason: Option<String>,
    #[serde(default)]
    load_rollback_outcome: Option<String>,
    #[serde(default)]
    load_rollback_audit_state: Option<String>,
    #[serde(default)]
    load_rollback_orphan_guard: Option<String>,
    #[serde(default)]
    load_rollback_duplicate_guard: Option<String>,
    #[serde(default)]
    load_rollback_acceptance_guard: Option<String>,
    #[serde(default)]
    response_history: Vec<EdiTenderResponseEventRecord>,
    #[serde(default)]
    audit_trail: Vec<EdiTenderAuditEventRecord>,
    created_at: String,
    updated_at: String,
    #[serde(default)]
    route_target: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
struct EdiTenderInboundReceiptRecord {
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    partner: Option<String>,
    #[serde(default)]
    control_number: Option<String>,
    #[serde(default)]
    payload_hash: Option<String>,
    #[serde(default)]
    received_at: Option<String>,
    #[serde(default)]
    correlation_id: Option<String>,
    #[serde(default)]
    malformed: bool,
    #[serde(default)]
    malformed_reason: Option<String>,
    #[serde(default)]
    retention_policy: Option<String>,
    #[serde(default)]
    raw_payload_stored: bool,
    #[serde(default)]
    audit_route: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderInboundReceipt {
    source: String,
    partner: String,
    control_number: String,
    payload_hash: String,
    received_at: String,
    correlation_id: String,
    malformed: bool,
    malformed_reason: String,
    retention_policy: String,
    raw_payload_stored: bool,
    audit_route: String,
}

impl EdiTenderInboundReceipt {
    fn from_record(record: Option<EdiTenderInboundReceiptRecord>, fallback_source: &str) -> Self {
        let record = record.unwrap_or_default();
        Self {
            source: record
                .source
                .as_deref()
                .map(uppercase_token)
                .unwrap_or_else(|| display_summary_value(fallback_source)),
            partner: record
                .partner
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            control_number: record
                .control_number
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            payload_hash: record
                .payload_hash
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            received_at: record
                .received_at
                .as_deref()
                .map(compact_timestamp)
                .unwrap_or_else(empty_value),
            correlation_id: record
                .correlation_id
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            malformed: record.malformed,
            malformed_reason: record
                .malformed_reason
                .as_deref()
                .map(edi_redact_audit_detail)
                .unwrap_or_else(empty_value),
            retention_policy: record
                .retention_policy
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            raw_payload_stored: record.raw_payload_stored,
            audit_route: record
                .audit_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
        }
    }

    fn has_metadata(&self) -> bool {
        self.partner != "-"
            || self.control_number != "-"
            || self.payload_hash != "-"
            || self.received_at != "-"
            || self.correlation_id != "-"
            || self.retention_policy != "-"
            || self.audit_route != "-"
            || self.malformed
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct EdiTenderStopRecord {
    #[serde(default)]
    sequence: usize,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    location: Option<String>,
    #[serde(default)]
    window_start: Option<String>,
    #[serde(default)]
    window_end: Option<String>,
    #[serde(default)]
    facility: Option<String>,
    #[serde(default)]
    appointment: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct EdiTenderDuplicateCandidateRecord {
    id: String,
    #[serde(default)]
    customer: Option<String>,
    #[serde(default)]
    trading_partner: Option<String>,
    #[serde(default)]
    references: Vec<String>,
    #[serde(default)]
    origin: Option<String>,
    #[serde(default)]
    destination: Option<String>,
    #[serde(default)]
    pickup_at: Option<String>,
    #[serde(default)]
    delivery_at: Option<String>,
    #[serde(default)]
    payload_identifier: Option<String>,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    route_target: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct EdiTenderParsedFieldRecord {
    field: String,
    #[serde(default)]
    value: Option<String>,
    #[serde(default)]
    segment: Option<String>,
    #[serde(default)]
    raw_path: Option<String>,
    #[serde(default)]
    validation_errors: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderParsedField {
    field: String,
    value: String,
    segment: String,
    raw_path: String,
    validation_errors: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderInternalNote {
    note_id: String,
    author: String,
    created_at: String,
    body: String,
    visibility: String,
    restricted: bool,
    delete_route: String,
}

impl EdiTenderInternalNote {
    fn from_record(record: EdiTenderInternalNoteRecord) -> Self {
        Self {
            note_id: display_text(&record.id),
            author: record
                .author
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            created_at: record
                .created_at
                .as_deref()
                .map(compact_timestamp)
                .unwrap_or_else(empty_value),
            body: record
                .body
                .as_deref()
                .map(edi_redact_internal_note_body)
                .unwrap_or_else(empty_value),
            visibility: record
                .visibility
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(|| "Internal".to_string()),
            restricted: record.restricted,
            delete_route: record
                .delete_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
        }
    }
}

impl EdiTenderParsedField {
    fn from_record(record: EdiTenderParsedFieldRecord) -> Self {
        Self {
            field: display_text(&record.field),
            value: record
                .value
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            segment: record
                .segment
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            raw_path: record
                .raw_path
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            validation_errors: record
                .validation_errors
                .iter()
                .map(|value| display_text(value))
                .filter(|value| value != "-")
                .collect(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct EdiTenderValidationCheckRecord {
    category: String,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    detail: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderValidationCheck {
    category: String,
    state: String,
    detail: String,
}

impl EdiTenderValidationCheck {
    fn from_record(record: EdiTenderValidationCheckRecord) -> Self {
        Self {
            category: title_case_token(&record.category),
            state: record
                .state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            detail: record
                .detail
                .as_deref()
                .map(edi_operator_safe_error_message)
                .unwrap_or_else(empty_value),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct EdiTenderPricingRuleRecord {
    category: String,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    detail: Option<String>,
    #[serde(default)]
    blocking: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderPricingRule {
    category: String,
    state: String,
    detail: String,
    blocking: bool,
}

impl EdiTenderPricingRule {
    fn from_record(record: EdiTenderPricingRuleRecord) -> Self {
        Self {
            category: title_case_token(&record.category),
            state: record
                .state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            detail: record
                .detail
                .as_deref()
                .map(edi_operator_safe_error_message)
                .unwrap_or_else(empty_value),
            blocking: record.blocking,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct EdiTenderCapacityRuleRecord {
    category: String,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    detail: Option<String>,
    #[serde(default)]
    blocking: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderCapacityRule {
    category: String,
    state: String,
    detail: String,
    blocking: bool,
}

impl EdiTenderCapacityRule {
    fn from_record(record: EdiTenderCapacityRuleRecord) -> Self {
        Self {
            category: title_case_token(&record.category),
            state: record
                .state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            detail: record
                .detail
                .as_deref()
                .map(edi_operator_safe_error_message)
                .unwrap_or_else(empty_value),
            blocking: record.blocking,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct EdiTenderAutoAcceptRuleRecord {
    category: String,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    detail: Option<String>,
    #[serde(default)]
    blocking: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderAutoAcceptRule {
    category: String,
    state: String,
    detail: String,
    blocking: bool,
}

impl EdiTenderAutoAcceptRule {
    fn from_record(record: EdiTenderAutoAcceptRuleRecord) -> Self {
        Self {
            category: title_case_token(&record.category),
            state: record
                .state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            detail: record
                .detail
                .as_deref()
                .map(edi_operator_safe_error_message)
                .unwrap_or_else(empty_value),
            blocking: record.blocking,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct EdiTenderAutoRejectRuleRecord {
    category: String,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    detail: Option<String>,
    #[serde(default)]
    blocking: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderAutoRejectRule {
    category: String,
    state: String,
    detail: String,
    blocking: bool,
}

impl EdiTenderAutoRejectRule {
    fn from_record(record: EdiTenderAutoRejectRuleRecord) -> Self {
        Self {
            category: title_case_token(&record.category),
            state: record
                .state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            detail: record
                .detail
                .as_deref()
                .map(edi_operator_safe_error_message)
                .unwrap_or_else(empty_value),
            blocking: record.blocking,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct EdiTenderHandlingRuleRecord {
    scope: String,
    category: String,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    detail: Option<String>,
    #[serde(default)]
    action: Option<String>,
    #[serde(default)]
    blocking: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderHandlingRule {
    scope: String,
    category: String,
    state: String,
    detail: String,
    action: String,
    blocking: bool,
}

impl EdiTenderHandlingRule {
    fn from_record(record: EdiTenderHandlingRuleRecord) -> Self {
        Self {
            scope: title_case_token(&record.scope),
            category: title_case_token(&record.category),
            state: record
                .state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            detail: record
                .detail
                .as_deref()
                .map(edi_operator_safe_error_message)
                .unwrap_or_else(empty_value),
            action: record
                .action
                .as_deref()
                .map(normalize_edi_field_token)
                .unwrap_or_else(empty_value),
            blocking: record.blocking,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct EdiTenderResponseSlaAlertRecord {
    kind: String,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    priority: Option<String>,
    #[serde(default)]
    detail: Option<String>,
    #[serde(default)]
    route: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderResponseSlaAlert {
    kind: String,
    state: String,
    priority: String,
    detail: String,
    route: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct EdiTenderRevisionChangeRecord {
    field: String,
    #[serde(default)]
    previous: Option<String>,
    #[serde(default)]
    current: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    changed_at: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderRevisionChange {
    field: String,
    previous: String,
    current: String,
    source: String,
    changed_at: String,
}

#[cfg(test)]
#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderBusinessDeadlineCalendar {
    timezone: String,
    business_start_hour: u32,
    business_end_hour: u32,
    weekend_days: Vec<u32>,
    holidays: Vec<String>,
    after_hours_rule: String,
}

impl EdiTenderResponseSlaAlert {
    fn from_record(record: EdiTenderResponseSlaAlertRecord) -> Self {
        Self {
            kind: title_case_token(&record.kind),
            state: record
                .state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            priority: record
                .priority
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            detail: record
                .detail
                .as_deref()
                .map(edi_operator_safe_error_message)
                .unwrap_or_else(empty_value),
            route: record
                .route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
        }
    }
}

impl EdiTenderRevisionChange {
    fn from_record(record: EdiTenderRevisionChangeRecord) -> Self {
        Self {
            field: title_case_token(&record.field),
            previous: record
                .previous
                .as_deref()
                .map(edi_revision_display_value)
                .unwrap_or_else(empty_value),
            current: record
                .current
                .as_deref()
                .map(edi_revision_display_value)
                .unwrap_or_else(empty_value),
            source: record
                .source
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            changed_at: record
                .changed_at
                .as_deref()
                .map(edi_revision_display_value)
                .unwrap_or_else(empty_value),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct EdiTenderValidationIssueRecord {
    code: String,
    #[serde(default)]
    field: Option<String>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    segment: Option<String>,
    #[serde(default)]
    blocking: bool,
    #[serde(default)]
    correction_route: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderValidationIssue {
    code: String,
    field: String,
    message: String,
    segment: String,
    blocking: bool,
    correction_route: String,
}

impl EdiTenderValidationIssue {
    fn from_record(record: EdiTenderValidationIssueRecord) -> Self {
        Self {
            code: display_text(&record.code),
            field: record
                .field
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            message: record
                .message
                .as_deref()
                .map(edi_operator_safe_error_message)
                .unwrap_or_else(empty_value),
            segment: record
                .segment
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            blocking: record.blocking,
            correction_route: record
                .correction_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct EdiTenderResponseEventRecord {
    kind: String,
    #[serde(default)]
    actor: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    timestamp: Option<String>,
    #[serde(default)]
    channel: Option<String>,
    #[serde(default)]
    control_number: Option<String>,
    #[serde(default)]
    result: Option<String>,
    #[serde(default)]
    detail: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderResponseEvent {
    kind: String,
    actor: String,
    source: String,
    timestamp: String,
    channel: String,
    control_number: String,
    result: String,
    detail: String,
}

impl EdiTenderResponseEvent {
    fn from_record(record: EdiTenderResponseEventRecord) -> Self {
        Self {
            kind: title_case_token(&record.kind),
            actor: record
                .actor
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            source: record
                .source
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            timestamp: record
                .timestamp
                .as_deref()
                .map(compact_timestamp)
                .unwrap_or_else(empty_value),
            channel: record
                .channel
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            control_number: record
                .control_number
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            result: record
                .result
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            detail: record
                .detail
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct EdiTenderAuditEventRecord {
    event: String,
    #[serde(default)]
    actor: Option<String>,
    #[serde(default)]
    route: Option<String>,
    #[serde(default)]
    operation: Option<String>,
    #[serde(default)]
    timestamp: Option<String>,
    #[serde(default)]
    correlation_id: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    detail: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderAuditEvent {
    event: String,
    actor: String,
    route: String,
    operation: String,
    timestamp: String,
    correlation_id: String,
    source: String,
    detail: String,
}

impl EdiTenderAuditEvent {
    fn from_record(record: EdiTenderAuditEventRecord) -> Self {
        Self {
            event: title_case_token(&record.event),
            actor: record
                .actor
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            route: record
                .route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            operation: record
                .operation
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            timestamp: record
                .timestamp
                .as_deref()
                .map(compact_timestamp)
                .unwrap_or_else(empty_value),
            correlation_id: record
                .correlation_id
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            source: record
                .source
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            detail: record
                .detail
                .as_deref()
                .map(edi_redact_audit_detail)
                .unwrap_or_else(empty_value),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderDuplicateCandidate {
    tender_id: String,
    customer: String,
    partner: String,
    reference_text: String,
    origin: String,
    destination: String,
    pickup: String,
    delivery: String,
    payload_identifier: String,
    status: String,
    route: String,
}

impl EdiTenderDuplicateCandidate {
    fn from_record(record: EdiTenderDuplicateCandidateRecord) -> Self {
        Self {
            tender_id: display_text(&record.id),
            customer: record
                .customer
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            partner: record
                .trading_partner
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            reference_text: edi_reference_text(&record.references),
            origin: record
                .origin
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            destination: record
                .destination
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            pickup: record
                .pickup_at
                .as_deref()
                .map(compact_timestamp)
                .unwrap_or_else(empty_value),
            delivery: record
                .delivery_at
                .as_deref()
                .map(compact_timestamp)
                .unwrap_or_else(empty_value),
            payload_identifier: record
                .payload_identifier
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            status: record
                .state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            route: record
                .route_target
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderStop {
    sequence: usize,
    kind: String,
    location: String,
    window_start: String,
    window_end: String,
    facility: String,
    appointment: String,
}

impl EdiTenderStop {
    #[cfg(test)]
    fn new(
        sequence: usize,
        kind: &str,
        location: &str,
        window_start: &str,
        window_end: &str,
        facility: &str,
        appointment: &str,
    ) -> Self {
        Self {
            sequence,
            kind: display_text(kind),
            location: display_text(location),
            window_start: display_text(window_start),
            window_end: display_text(window_end),
            facility: display_text(facility),
            appointment: display_text(appointment),
        }
    }

    fn from_record(record: EdiTenderStopRecord) -> Self {
        Self {
            sequence: record.sequence,
            kind: record
                .kind
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            location: record
                .location
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            window_start: record
                .window_start
                .as_deref()
                .map(compact_timestamp)
                .unwrap_or_else(empty_value),
            window_end: record
                .window_end
                .as_deref()
                .map(compact_timestamp)
                .unwrap_or_else(empty_value),
            facility: record
                .facility
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            appointment: record
                .appointment
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderAcceptAction {
    label: &'static str,
    state: &'static str,
    enabled: bool,
    method: &'static str,
    route_contract: &'static str,
    route: String,
    csrf_header: &'static str,
    idempotency_header: &'static str,
    idempotency_key: String,
    audit_attempt: &'static str,
    audit_success: &'static str,
    audit_failure: &'static str,
    blockers: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderRejectAction {
    label: &'static str,
    state: &'static str,
    enabled: bool,
    method: &'static str,
    route_contract: &'static str,
    route: String,
    csrf_header: &'static str,
    idempotency_header: &'static str,
    idempotency_key: String,
    reason_code: String,
    safe_notes: String,
    audit_attempt: &'static str,
    audit_success: &'static str,
    audit_failure: &'static str,
    blockers: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderRequestChangeAction {
    label: &'static str,
    state: &'static str,
    enabled: bool,
    method: &'static str,
    route_contract: &'static str,
    route: String,
    csrf_header: &'static str,
    idempotency_header: &'static str,
    idempotency_key: String,
    requested_fields: Vec<String>,
    safe_notes: String,
    ack_state: String,
    audit_attempt: &'static str,
    audit_success: &'static str,
    audit_failure: &'static str,
    blockers: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderHoldAction {
    label: &'static str,
    state: &'static str,
    enabled: bool,
    method: &'static str,
    route_contract: &'static str,
    route: String,
    release_route: String,
    csrf_header: &'static str,
    idempotency_header: &'static str,
    idempotency_key: String,
    reason: String,
    owner: String,
    deadline_risk: String,
    audit_attempt: &'static str,
    audit_success: &'static str,
    audit_failure: &'static str,
    audit_release: &'static str,
    blockers: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderAssignOwnerAction {
    label: &'static str,
    state: &'static str,
    enabled: bool,
    method: &'static str,
    route_contract: &'static str,
    route: String,
    csrf_header: &'static str,
    idempotency_header: &'static str,
    idempotency_key: String,
    current_owner: String,
    next_owner: String,
    reason: String,
    actor: String,
    assigned_at: String,
    notification_state: String,
    audit_attempt: &'static str,
    audit_success: &'static str,
    audit_failure: &'static str,
    blockers: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderPricingReviewAction {
    label: &'static str,
    state: &'static str,
    enabled: bool,
    method: &'static str,
    route: String,
    csrf_header: &'static str,
    idempotency_header: &'static str,
    idempotency_key: String,
    queue: String,
    reason: String,
    outcome: String,
    notification_state: String,
    accept_eligibility: String,
    audit_attempt: &'static str,
    audit_success: &'static str,
    audit_resolution: &'static str,
    blockers: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderCapacityReviewAction {
    label: &'static str,
    state: &'static str,
    enabled: bool,
    method: &'static str,
    route: String,
    csrf_header: &'static str,
    idempotency_header: &'static str,
    idempotency_key: String,
    queue: String,
    reason: String,
    outcome: String,
    notification_state: String,
    accept_eligibility: String,
    audit_attempt: &'static str,
    audit_success: &'static str,
    audit_resolution: &'static str,
    blockers: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderCreateLoadAction {
    label: &'static str,
    state: &'static str,
    enabled: bool,
    method: &'static str,
    route: String,
    csrf_header: &'static str,
    idempotency_header: &'static str,
    idempotency_key: String,
    mapping_state: String,
    mapping_summary: String,
    audit_state: String,
    audit_attempt: &'static str,
    audit_success: &'static str,
    audit_failure: &'static str,
    blockers: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderLinkExistingLoadAction {
    label: &'static str,
    state: &'static str,
    enabled: bool,
    method: &'static str,
    route: String,
    csrf_header: &'static str,
    idempotency_header: &'static str,
    idempotency_key: String,
    candidate_load: String,
    compatibility_state: String,
    audit_state: String,
    audit_attempt: &'static str,
    audit_success: &'static str,
    audit_unlink: &'static str,
    blockers: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderMarkDuplicateAction {
    label: &'static str,
    state: &'static str,
    enabled: bool,
    method: &'static str,
    route: String,
    csrf_header: &'static str,
    idempotency_header: &'static str,
    idempotency_key: String,
    target_tender: String,
    reason: String,
    conflict_state: String,
    history_policy: &'static str,
    audit_attempt: &'static str,
    audit_success: &'static str,
    audit_failure: &'static str,
    blockers: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderValidationResolutionAction {
    label: &'static str,
    state: &'static str,
    enabled: bool,
    method: &'static str,
    route: String,
    csrf_header: &'static str,
    idempotency_header: &'static str,
    idempotency_key: String,
    issue_code: String,
    field: String,
    reason: String,
    original_payload_policy: &'static str,
    accept_eligibility: &'static str,
    audit_attempt: &'static str,
    audit_success: &'static str,
    audit_failure: &'static str,
    blockers: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderFailedResponseRetryAction {
    label: &'static str,
    state: &'static str,
    enabled: bool,
    method: &'static str,
    route: String,
    csrf_header: &'static str,
    idempotency_header: &'static str,
    idempotency_key: String,
    retry_state: String,
    rate_limit_state: String,
    last_failure: String,
    audit_attempt: &'static str,
    audit_success: &'static str,
    audit_failure: &'static str,
    blockers: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderTaskCreationAction {
    label: &'static str,
    state: &'static str,
    enabled: bool,
    method: &'static str,
    route: String,
    csrf_header: &'static str,
    idempotency_header: &'static str,
    idempotency_key: String,
    condition: String,
    active_task_route: String,
    audit_state: String,
    payload: EdiTenderTaskCreationPayload,
    audit_attempt: &'static str,
    audit_success: &'static str,
    audit_duplicate: &'static str,
    blockers: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderInternalNoteCreateAction {
    label: &'static str,
    state: &'static str,
    enabled: bool,
    method: &'static str,
    route: String,
    csrf_header: &'static str,
    idempotency_header: &'static str,
    idempotency_key: String,
    safe_body: String,
    audit_attempt: &'static str,
    audit_success: &'static str,
    audit_delete: &'static str,
    blockers: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderFeatureDegradation {
    dependency: &'static str,
    machine_state: &'static str,
    operator_state: &'static str,
    unavailable_section: &'static str,
    retry_label: &'static str,
    unaffected_workflows: Vec<&'static str>,
    disabled_workflows: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiTenderRow {
    tender_id: String,
    customer: String,
    inbound_receipt: EdiTenderInboundReceipt,
    partner: String,
    partner_account: String,
    partner_contact: String,
    communication_channel: String,
    integration_state: String,
    partner_config_route: String,
    partner_connection_state: String,
    partner_last_inbound_at: String,
    partner_last_outbound_at: String,
    partner_failed_message_count: String,
    partner_ack_delay: String,
    partner_retry_backlog_count: String,
    partner_health_route: String,
    partner_affected_tenders_route: String,
    partner_health_alert_state: String,
    partner_health_alert_threshold: String,
    request_change_supported: bool,
    request_change_route: String,
    request_change_fields: Vec<String>,
    request_change_ack_state: String,
    hold_route: String,
    hold_release_route: String,
    hold_state: String,
    assign_owner_route: String,
    owner_assignment_actor: String,
    owner_assignment_at: String,
    owner_assignment_reason: String,
    owner_notification_state: String,
    status: String,
    response_deadline: String,
    time_remaining: String,
    response_deadline_source: String,
    response_deadline_timezone: String,
    response_deadline_business_window: String,
    response_deadline_after_hours_rule: String,
    response_deadline_calendar_state: String,
    response_deadline_holiday_name: String,
    response_sla_state: String,
    response_sla_alert_route: String,
    response_sla_priority: String,
    response_sla_customer_critical: bool,
    response_sla_audit_state: String,
    response_sla_alerts: Vec<EdiTenderResponseSlaAlert>,
    tender_version: String,
    current_tender_version: String,
    previous_tender_version: String,
    superseded_by_tender_id: String,
    tender_revision_route: String,
    tender_revision_audit_state: String,
    tender_update_state: String,
    tender_revision_changes: Vec<EdiTenderRevisionChange>,
    cancellation_state: String,
    cancellation_received_at: String,
    cancellation_reason_code: String,
    cancellation_source: String,
    cancellation_route: String,
    cancellation_audit_state: String,
    cancellation_notification_state: String,
    cancellation_related_load_state: String,
    origin: String,
    destination: String,
    pickup: String,
    delivery: String,
    route_timezone: String,
    stops: Vec<EdiTenderStop>,
    mode: String,
    equipment: String,
    weight: String,
    commodity: String,
    dimensions: String,
    temperature: String,
    hazmat: String,
    accessorials: Vec<String>,
    special_instructions: String,
    auto_accept_blockers: Vec<String>,
    auto_accept_rule_route: String,
    auto_accept_execution_route: String,
    auto_accept_execution_state: String,
    auto_accept_audit_state: String,
    auto_accept_rules: Vec<EdiTenderAutoAcceptRule>,
    auto_reject_rule_route: String,
    auto_reject_execution_route: String,
    auto_reject_execution_state: String,
    auto_reject_audit_state: String,
    auto_reject_reason_code: String,
    auto_reject_rules: Vec<EdiTenderAutoRejectRule>,
    handling_rule_route: String,
    handling_rule_conflict_route: String,
    handling_rule_conflict_state: String,
    handling_rule_audit_state: String,
    handling_rules: Vec<EdiTenderHandlingRule>,
    rate: String,
    expected_revenue: String,
    fuel_surcharge: String,
    accessorial_total: String,
    margin: String,
    pricing_notes: String,
    pricing_review_route: String,
    pricing_review_queue: String,
    pricing_review_outcome: String,
    pricing_notification_state: String,
    pricing_audit_state: String,
    pricing_rules: Vec<EdiTenderPricingRule>,
    capacity: String,
    lane_capacity: String,
    carrier_availability: String,
    equipment_availability: String,
    internal_constraints: Vec<String>,
    capacity_source: String,
    capacity_review_route: String,
    capacity_review_queue: String,
    capacity_review_outcome: String,
    capacity_notification_state: String,
    capacity_blocker_task_route: String,
    capacity_audit_state: String,
    capacity_rules: Vec<EdiTenderCapacityRule>,
    pricing: String,
    conflict: String,
    payload_identifier: String,
    duplicate_candidates: Vec<EdiTenderDuplicateCandidate>,
    duplicate_resolution_route: String,
    validation: String,
    validation_route: String,
    validation_audit_state: String,
    validation_checks: Vec<EdiTenderValidationCheck>,
    validation_errors: Vec<EdiTenderValidationIssue>,
    edi_api: String,
    response_retry_route: String,
    response_retry_state: String,
    response_retry_rate_limit_state: String,
    response_retry_last_failure: String,
    partner_ack_state: String,
    partner_ack_control_number: String,
    partner_ack_payload_route: String,
    partner_ack_received_at: String,
    partner_ack_deadline_at: String,
    partner_ack_timeout_state: String,
    partner_ack_rejection_reason: String,
    partner_ack_audit_state: String,
    partner_ack_route: String,
    task_creation_route: String,
    active_task_route: String,
    active_task_condition: String,
    task_creation_audit_state: String,
    internal_notes: Vec<EdiTenderInternalNote>,
    internal_note_create_route: String,
    internal_note_audit_state: String,
    parser_version: String,
    parse_result: String,
    parse_route: String,
    parse_failure_route: String,
    parse_failure_destination: String,
    parse_audit_state: String,
    control_numbers: Vec<String>,
    parsed_payload_fields: Vec<EdiTenderParsedField>,
    raw_payload: String,
    raw_payload_audit_route: String,
    raw_payload_retention_window: String,
    parsed_payload_retention_window: String,
    acknowledgment_retention_window: String,
    response_payload_retention_window: String,
    parser_log_retention_window: String,
    payload_retention_hold_state: String,
    payload_retention_hold_reason: String,
    payload_cleanup_route: String,
    payload_hard_delete_route: String,
    payload_hard_delete_state: String,
    payload_retention_audit_state: String,
    payload_replay_state: String,
    payload_replay_scope: String,
    payload_replay_route: String,
    payload_replay_idempotency_key: String,
    payload_backfill_state: String,
    payload_backfill_route: String,
    payload_backfill_idempotency_key: String,
    payload_replay_success_count: String,
    payload_replay_skipped_count: String,
    payload_replay_conflict_count: String,
    payload_replay_failure_count: String,
    payload_replay_audit_state: String,
    dead_letter_state: String,
    dead_letter_direction: String,
    dead_letter_reason: String,
    dead_letter_retry_eligible: String,
    dead_letter_retry_count: String,
    dead_letter_next_retry_at: String,
    dead_letter_retry_route: String,
    dead_letter_suppress_route: String,
    dead_letter_correction_route: String,
    dead_letter_audit_state: String,
    owner: String,
    source: String,
    created: String,
    updated: String,
    reference_text: String,
    related_load: String,
    related_load_route: String,
    link_existing_load_route: String,
    link_existing_load_candidate: String,
    link_existing_load_state: String,
    link_existing_load_audit_state: String,
    load_creation_route: String,
    load_creation_state: String,
    load_creation_mapping_state: String,
    load_creation_audit_state: String,
    load_rollback_state: String,
    load_rollback_route: String,
    load_rollback_reason: String,
    load_rollback_outcome: String,
    load_rollback_audit_state: String,
    load_rollback_orphan_guard: String,
    load_rollback_duplicate_guard: String,
    load_rollback_acceptance_guard: String,
    response_history: Vec<EdiTenderResponseEvent>,
    audit_trail: Vec<EdiTenderAuditEvent>,
    route_target: String,
}

impl EdiTenderRow {
    fn from_record(record: EdiTenderRecord) -> Self {
        let source = uppercase_token(&record.source);
        let response_deadline = record
            .response_deadline_at
            .as_deref()
            .map(compact_timestamp)
            .unwrap_or_else(empty_value);
        let time_remaining = record
            .response_deadline_at
            .as_deref()
            .map(time_remaining_label)
            .unwrap_or_else(empty_value);
        let response_sla_state = record
            .response_sla_state
            .as_deref()
            .map(title_case_token)
            .or_else(|| {
                record
                    .response_deadline_at
                    .as_deref()
                    .map(edi_response_sla_state)
            })
            .unwrap_or_else(empty_value);

        Self {
            tender_id: record.id.clone(),
            customer: display_text(&record.customer),
            inbound_receipt: EdiTenderInboundReceipt::from_record(record.inbound_receipt, &source),
            partner: record
                .trading_partner
                .as_deref()
                .map(display_text)
                .unwrap_or_else(|| source.clone()),
            partner_account: record
                .partner_account
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            partner_contact: record
                .partner_contact
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            communication_channel: record
                .communication_channel
                .as_deref()
                .map(uppercase_token)
                .unwrap_or_else(empty_value),
            integration_state: record
                .integration_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(|| title_case_token(&source)),
            partner_config_route: record
                .partner_config_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            partner_connection_state: record
                .partner_connection_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            partner_last_inbound_at: record
                .partner_last_inbound_at
                .as_deref()
                .map(compact_timestamp)
                .unwrap_or_else(empty_value),
            partner_last_outbound_at: record
                .partner_last_outbound_at
                .as_deref()
                .map(compact_timestamp)
                .unwrap_or_else(empty_value),
            partner_failed_message_count: record
                .partner_failed_message_count
                .map(|count| count.to_string())
                .unwrap_or_else(empty_value),
            partner_ack_delay: record
                .partner_ack_delay
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            partner_retry_backlog_count: record
                .partner_retry_backlog_count
                .map(|count| count.to_string())
                .unwrap_or_else(empty_value),
            partner_health_route: record
                .partner_health_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            partner_affected_tenders_route: record
                .partner_affected_tenders_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            partner_health_alert_state: record
                .partner_health_alert_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            partner_health_alert_threshold: record
                .partner_health_alert_threshold
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            request_change_supported: record.request_change_supported,
            request_change_route: record
                .request_change_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            request_change_fields: record
                .request_change_fields
                .into_iter()
                .map(|field| normalize_edi_field_token(&field))
                .filter(|field| !field.is_empty())
                .collect(),
            request_change_ack_state: record
                .request_change_ack_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            hold_route: record
                .hold_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            hold_release_route: record
                .hold_release_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            hold_state: record
                .hold_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            assign_owner_route: record
                .assign_owner_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            owner_assignment_actor: record
                .owner_assignment_actor
                .as_deref()
                .map(edi_redact_audit_detail)
                .unwrap_or_else(empty_value),
            owner_assignment_at: record
                .owner_assignment_at
                .as_deref()
                .map(compact_timestamp)
                .unwrap_or_else(empty_value),
            owner_assignment_reason: record
                .owner_assignment_reason
                .as_deref()
                .map(edi_redact_audit_detail)
                .unwrap_or_else(empty_value),
            owner_notification_state: record
                .owner_notification_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            status: title_case_token(&record.state),
            response_deadline,
            time_remaining,
            response_deadline_source: record
                .response_deadline_source
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            response_deadline_timezone: record
                .response_deadline_timezone
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            response_deadline_business_window: record
                .response_deadline_business_window
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            response_deadline_after_hours_rule: record
                .response_deadline_after_hours_rule
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            response_deadline_calendar_state: record
                .response_deadline_calendar_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            response_deadline_holiday_name: record
                .response_deadline_holiday_name
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            response_sla_state,
            response_sla_alert_route: record
                .response_sla_alert_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            response_sla_priority: record
                .response_sla_priority
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            response_sla_customer_critical: record.response_sla_customer_critical,
            response_sla_audit_state: record
                .response_sla_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            response_sla_alerts: record
                .response_sla_alerts
                .into_iter()
                .map(EdiTenderResponseSlaAlert::from_record)
                .collect(),
            tender_version: record
                .tender_version
                .map(|version| version.to_string())
                .unwrap_or_else(empty_value),
            current_tender_version: record
                .current_tender_version
                .map(|version| version.to_string())
                .unwrap_or_else(empty_value),
            previous_tender_version: record
                .previous_tender_version
                .map(|version| version.to_string())
                .unwrap_or_else(empty_value),
            superseded_by_tender_id: record
                .superseded_by_tender_id
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            tender_revision_route: record
                .tender_revision_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            tender_revision_audit_state: record
                .tender_revision_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            tender_update_state: record
                .tender_update_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            tender_revision_changes: record
                .tender_revision_changes
                .into_iter()
                .map(EdiTenderRevisionChange::from_record)
                .collect(),
            cancellation_state: record
                .cancellation_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            cancellation_received_at: record
                .cancellation_received_at
                .as_deref()
                .map(compact_timestamp)
                .unwrap_or_else(empty_value),
            cancellation_reason_code: record
                .cancellation_reason_code
                .as_deref()
                .map(normalize_edi_field_token)
                .unwrap_or_else(empty_value),
            cancellation_source: record
                .cancellation_source
                .as_deref()
                .map(edi_cancellation_source_label)
                .unwrap_or_else(empty_value),
            cancellation_route: record
                .cancellation_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            cancellation_audit_state: record
                .cancellation_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            cancellation_notification_state: record
                .cancellation_notification_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            cancellation_related_load_state: record
                .cancellation_related_load_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            origin: display_text(&record.origin),
            destination: display_text(&record.destination),
            pickup: compact_timestamp(&record.pickup_at),
            delivery: compact_timestamp(&record.delivery_at),
            route_timezone: record
                .route_timezone
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            stops: record
                .stops
                .into_iter()
                .map(EdiTenderStop::from_record)
                .collect(),
            mode: record
                .mode
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            equipment: record
                .equipment
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            weight: record
                .weight
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            commodity: record
                .commodity
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            dimensions: record
                .dimensions
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            temperature: record
                .temperature
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            hazmat: record
                .hazmat
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            accessorials: record
                .accessorials
                .into_iter()
                .map(|value| display_text(&value))
                .filter(|value| value != "-")
                .collect(),
            special_instructions: record
                .special_instructions
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            auto_accept_blockers: record
                .auto_accept_blockers
                .into_iter()
                .map(|value| display_text(&value))
                .filter(|value| value != "-")
                .collect(),
            auto_accept_rule_route: record
                .auto_accept_rule_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            auto_accept_execution_route: record
                .auto_accept_execution_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            auto_accept_execution_state: record
                .auto_accept_execution_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            auto_accept_audit_state: record
                .auto_accept_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            auto_accept_rules: record
                .auto_accept_rules
                .into_iter()
                .map(EdiTenderAutoAcceptRule::from_record)
                .collect(),
            auto_reject_rule_route: record
                .auto_reject_rule_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            auto_reject_execution_route: record
                .auto_reject_execution_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            auto_reject_execution_state: record
                .auto_reject_execution_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            auto_reject_audit_state: record
                .auto_reject_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            auto_reject_reason_code: record
                .auto_reject_reason_code
                .as_deref()
                .and_then(edi_normalize_reject_reason_code)
                .unwrap_or_else(empty_value),
            auto_reject_rules: record
                .auto_reject_rules
                .into_iter()
                .map(EdiTenderAutoRejectRule::from_record)
                .collect(),
            handling_rule_route: record
                .handling_rule_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            handling_rule_conflict_route: record
                .handling_rule_conflict_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            handling_rule_conflict_state: record
                .handling_rule_conflict_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            handling_rule_audit_state: record
                .handling_rule_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            handling_rules: record
                .handling_rules
                .into_iter()
                .map(EdiTenderHandlingRule::from_record)
                .collect(),
            rate: record
                .rate
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            expected_revenue: record
                .expected_revenue
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            fuel_surcharge: record
                .fuel_surcharge
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            accessorial_total: record
                .accessorial_total
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            margin: record
                .margin_estimate
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            pricing_notes: record
                .pricing_notes
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            pricing_review_route: record
                .pricing_review_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            pricing_review_queue: record
                .pricing_review_queue
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            pricing_review_outcome: record
                .pricing_review_outcome
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            pricing_notification_state: record
                .pricing_notification_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            pricing_audit_state: record
                .pricing_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            pricing_rules: record
                .pricing_rules
                .into_iter()
                .map(EdiTenderPricingRule::from_record)
                .collect(),
            capacity: record
                .capacity_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            lane_capacity: record
                .lane_capacity
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            carrier_availability: record
                .carrier_availability
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            equipment_availability: record
                .equipment_availability
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            internal_constraints: record
                .internal_constraints
                .into_iter()
                .map(|value| display_text(&value))
                .filter(|value| value != "-")
                .collect(),
            capacity_source: record
                .capacity_source
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            capacity_review_route: record
                .capacity_review_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            capacity_review_queue: record
                .capacity_review_queue
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            capacity_review_outcome: record
                .capacity_review_outcome
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            capacity_notification_state: record
                .capacity_notification_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            capacity_blocker_task_route: record
                .capacity_blocker_task_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            capacity_audit_state: record
                .capacity_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            capacity_rules: record
                .capacity_rules
                .into_iter()
                .map(EdiTenderCapacityRule::from_record)
                .collect(),
            pricing: record
                .pricing_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            conflict: record
                .conflict_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            payload_identifier: record
                .payload_identifier
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            duplicate_candidates: record
                .duplicate_candidates
                .into_iter()
                .map(EdiTenderDuplicateCandidate::from_record)
                .collect(),
            duplicate_resolution_route: record
                .duplicate_resolution_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            validation: record
                .validation_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(|| "Valid".to_string()),
            validation_route: record
                .validation_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            validation_audit_state: record
                .validation_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            validation_checks: record
                .validation_checks
                .into_iter()
                .map(EdiTenderValidationCheck::from_record)
                .collect(),
            validation_errors: record
                .validation_errors
                .into_iter()
                .map(EdiTenderValidationIssue::from_record)
                .collect(),
            edi_api: record
                .edi_api_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(|| source.clone()),
            response_retry_route: record
                .response_retry_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            response_retry_state: record
                .response_retry_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            response_retry_rate_limit_state: record
                .response_retry_rate_limit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            response_retry_last_failure: record
                .response_retry_last_failure
                .as_deref()
                .map(edi_redact_audit_detail)
                .unwrap_or_else(empty_value),
            partner_ack_state: record
                .partner_ack_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            partner_ack_control_number: record
                .partner_ack_control_number
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            partner_ack_payload_route: record
                .partner_ack_payload_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            partner_ack_received_at: record
                .partner_ack_received_at
                .as_deref()
                .map(compact_timestamp)
                .unwrap_or_else(empty_value),
            partner_ack_deadline_at: record
                .partner_ack_deadline_at
                .as_deref()
                .map(compact_timestamp)
                .unwrap_or_else(empty_value),
            partner_ack_timeout_state: record
                .partner_ack_timeout_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            partner_ack_rejection_reason: record
                .partner_ack_rejection_reason
                .as_deref()
                .map(edi_operator_safe_error_message)
                .unwrap_or_else(empty_value),
            partner_ack_audit_state: record
                .partner_ack_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            partner_ack_route: record
                .partner_ack_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            task_creation_route: record
                .task_creation_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(|| EDI_TENDER_TASK_CREATE_ROUTE.to_string()),
            active_task_route: record
                .active_task_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            active_task_condition: record
                .active_task_condition
                .as_deref()
                .map(normalize_edi_condition_token)
                .unwrap_or_else(empty_value),
            task_creation_audit_state: record
                .task_creation_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            internal_notes: record
                .internal_notes
                .into_iter()
                .map(EdiTenderInternalNote::from_record)
                .collect(),
            internal_note_create_route: record
                .internal_note_create_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(|| edi_internal_note_default_route(&record.id)),
            internal_note_audit_state: record
                .internal_note_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            parser_version: record
                .parser_version
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            parse_result: record
                .parse_result
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(|| {
                    display_summary_value(&record.edi_api_state.clone().unwrap_or_default())
                }),
            parse_route: record
                .parse_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            parse_failure_route: record
                .parse_failure_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            parse_failure_destination: record
                .parse_failure_destination
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            parse_audit_state: record
                .parse_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            control_numbers: record
                .control_numbers
                .iter()
                .map(|value| display_text(value))
                .filter(|value| value != "-")
                .collect(),
            parsed_payload_fields: record
                .parsed_payload_fields
                .into_iter()
                .map(EdiTenderParsedField::from_record)
                .collect(),
            raw_payload: record
                .raw_payload
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            raw_payload_audit_route: record
                .raw_payload_audit_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            raw_payload_retention_window: record
                .raw_payload_retention_window
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            parsed_payload_retention_window: record
                .parsed_payload_retention_window
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            acknowledgment_retention_window: record
                .acknowledgment_retention_window
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            response_payload_retention_window: record
                .response_payload_retention_window
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            parser_log_retention_window: record
                .parser_log_retention_window
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            payload_retention_hold_state: record
                .payload_retention_hold_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            payload_retention_hold_reason: record
                .payload_retention_hold_reason
                .as_deref()
                .map(edi_redact_audit_detail)
                .unwrap_or_else(empty_value),
            payload_cleanup_route: record
                .payload_cleanup_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            payload_hard_delete_route: record
                .payload_hard_delete_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            payload_hard_delete_state: record
                .payload_hard_delete_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            payload_retention_audit_state: record
                .payload_retention_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            payload_replay_state: record
                .payload_replay_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            payload_replay_scope: record
                .payload_replay_scope
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            payload_replay_route: record
                .payload_replay_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            payload_replay_idempotency_key: record
                .payload_replay_idempotency_key
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            payload_backfill_state: record
                .payload_backfill_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            payload_backfill_route: record
                .payload_backfill_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            payload_backfill_idempotency_key: record
                .payload_backfill_idempotency_key
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            payload_replay_success_count: record
                .payload_replay_success_count
                .map(|count| count.to_string())
                .unwrap_or_else(empty_value),
            payload_replay_skipped_count: record
                .payload_replay_skipped_count
                .map(|count| count.to_string())
                .unwrap_or_else(empty_value),
            payload_replay_conflict_count: record
                .payload_replay_conflict_count
                .map(|count| count.to_string())
                .unwrap_or_else(empty_value),
            payload_replay_failure_count: record
                .payload_replay_failure_count
                .map(|count| count.to_string())
                .unwrap_or_else(empty_value),
            payload_replay_audit_state: record
                .payload_replay_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            dead_letter_state: record
                .dead_letter_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            dead_letter_direction: record
                .dead_letter_direction
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            dead_letter_reason: record
                .dead_letter_reason
                .as_deref()
                .map(edi_redact_audit_detail)
                .unwrap_or_else(empty_value),
            dead_letter_retry_eligible: record
                .dead_letter_retry_eligible
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            dead_letter_retry_count: record
                .dead_letter_retry_count
                .map(|count| count.to_string())
                .unwrap_or_else(empty_value),
            dead_letter_next_retry_at: record
                .dead_letter_next_retry_at
                .as_deref()
                .map(compact_timestamp)
                .unwrap_or_else(empty_value),
            dead_letter_retry_route: record
                .dead_letter_retry_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            dead_letter_suppress_route: record
                .dead_letter_suppress_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            dead_letter_correction_route: record
                .dead_letter_correction_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            dead_letter_audit_state: record
                .dead_letter_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            owner: record
                .owner
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            source,
            created: compact_timestamp(&record.created_at),
            updated: compact_timestamp(&record.updated_at),
            reference_text: edi_reference_text(&record.references),
            related_load: record
                .load_id
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            related_load_route: record
                .related_load_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            link_existing_load_route: record
                .link_existing_load_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            link_existing_load_candidate: record
                .link_existing_load_candidate
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            link_existing_load_state: record
                .link_existing_load_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            link_existing_load_audit_state: record
                .link_existing_load_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            load_creation_route: record
                .load_creation_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            load_creation_state: record
                .load_creation_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            load_creation_mapping_state: record
                .load_creation_mapping_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            load_creation_audit_state: record
                .load_creation_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            load_rollback_state: record
                .load_rollback_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            load_rollback_route: record
                .load_rollback_route
                .as_deref()
                .map(display_text)
                .unwrap_or_else(empty_value),
            load_rollback_reason: record
                .load_rollback_reason
                .as_deref()
                .map(edi_redact_audit_detail)
                .unwrap_or_else(empty_value),
            load_rollback_outcome: record
                .load_rollback_outcome
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            load_rollback_audit_state: record
                .load_rollback_audit_state
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            load_rollback_orphan_guard: record
                .load_rollback_orphan_guard
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            load_rollback_duplicate_guard: record
                .load_rollback_duplicate_guard
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            load_rollback_acceptance_guard: record
                .load_rollback_acceptance_guard
                .as_deref()
                .map(title_case_token)
                .unwrap_or_else(empty_value),
            response_history: record
                .response_history
                .into_iter()
                .map(EdiTenderResponseEvent::from_record)
                .collect(),
            audit_trail: record
                .audit_trail
                .into_iter()
                .map(EdiTenderAuditEvent::from_record)
                .collect(),
            route_target: record
                .route_target
                .unwrap_or_else(|| format!("/loads/tenders/{}", record.id)),
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
struct EdiSessionResponse {
    user: Option<EdiSessionUser>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct EdiSessionUser {
    #[serde(default)]
    email: String,
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct EdiSavedView {
    id: String,
    label: String,
    filter: String,
    custom: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct EdiUserPreferences {
    #[serde(default)]
    hidden_columns: Vec<String>,
    #[serde(default)]
    density: String,
    #[serde(default)]
    selected_view: String,
    #[serde(default)]
    sort: String,
    #[serde(default)]
    filters: EdiCommandFilters,
    #[serde(default)]
    inspector_width: String,
    #[serde(default)]
    custom_saved_views: Vec<EdiSavedView>,
}

#[component]
pub fn EdiPage() -> impl IntoView {
    let navigate = use_navigate();
    let query_map = use_query_map();
    let tenders = create_rw_signal(Vec::<EdiTenderRow>::new());
    let loading = create_rw_signal(true);
    let page_loading = create_rw_signal(false);
    let next_cursor = create_rw_signal(None::<usize>);
    let page_limit = create_rw_signal(EDI_DEFAULT_PAGE_LIMIT);
    let page_cursor = create_rw_signal(0_usize);
    let selected_tender_id = create_rw_signal(String::new());
    let edi_inspector_open = create_rw_signal(false);
    let refresh_token = create_rw_signal(0_u64);
    let error = create_rw_signal(None::<String>);
    let bulk_status = create_rw_signal(None::<String>);
    let permissions = create_rw_signal(Vec::<String>::new());
    let command_filters = create_rw_signal(EdiCommandFilters::from_query_string(
        &query_map.get_untracked().to_query_string(),
    ));
    let user_scope = create_rw_signal(EDI_WORKSPACE_SCOPE.to_string());
    let selected_view = create_rw_signal("new_tenders".to_string());
    let custom_saved_views = create_rw_signal(Vec::<EdiSavedView>::new());
    let custom_view_name = create_rw_signal(String::new());
    let hidden_columns = create_rw_signal(Vec::<String>::new());
    let edi_density = create_rw_signal("compact".to_string());
    let inspector_width = create_rw_signal("standard".to_string());
    let auth_navigate = navigate.clone();
    let search_navigation_handle = Rc::new(RefCell::new(None::<Timeout>));
    let visible_columns = create_memo(move |_| {
        edi_visible_preference_columns(&permissions.get(), &hidden_columns.get())
    });
    let visible_tenders = create_memo(move |_| {
        let filters = command_filters.get();
        edi_apply_sort(
            &edi_apply_command_filters(
                &edi_apply_saved_view_with_custom(
                    &tenders.get(),
                    &selected_view.get(),
                    &custom_saved_views.get(),
                ),
                &filters,
            ),
            &filters.sort,
        )
    });
    let selected_tender = create_memo(move |_| {
        edi_selected_tender(&selected_tender_id.get(), &visible_tenders.get()).cloned()
    });

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(response) = Request::get(EDI_SESSION_ROUTE).send().await {
                if response.ok() {
                    if let Ok(session) = response.json::<EdiSessionResponse>().await {
                        let user = session.user.unwrap_or_default();
                        let scope = edi_user_scope(&user.email);
                        let _ = permissions.try_set(user.permissions);
                        let _ = user_scope.try_set(scope.clone());
                        let preferences = edi_load_user_preferences(&scope);
                        let _ = custom_saved_views.try_set(preferences.custom_saved_views.clone());
                        let _ = selected_view.try_set(preferences.selected_view.clone());
                        let _ = hidden_columns.try_set(preferences.hidden_columns.clone());
                        let _ = edi_density.try_set(preferences.density.clone());
                        let _ = inspector_width.try_set(preferences.inspector_width.clone());
                        let Some(mut filters) = command_filters.try_get_untracked() else {
                            return;
                        };
                        let Some(route_query) = query_map.try_get_untracked() else {
                            return;
                        };
                        let route_has_filters = !route_query.to_query_string().trim().is_empty();
                        if !route_has_filters && !edi_filters_are_default(&preferences.filters) {
                            filters = preferences.filters.clone();
                            filters.sort = preferences.sort.clone();
                            let _ = command_filters.try_set(filters.clone());
                            edi_replace_command_route(&filters);
                        } else if filters.sort.trim().is_empty() {
                            filters.sort = preferences.sort.clone();
                            let _ = command_filters.try_set(filters.clone());
                            if filters.sort != "updated_desc" {
                                edi_replace_command_route(&filters);
                            }
                        } else {
                            edi_save_sort_preference(&scope, &filters.sort);
                        }
                    }
                }
            }
        });
    });

    create_effect(move |_| {
        let scope = user_scope.get();
        let filters = command_filters.get();
        edi_save_filters_preference(&scope, &filters);
    });

    create_effect(move |_| {
        let filters = EdiCommandFilters::from_query_string(&query_map.get().to_query_string());
        if command_filters.get_untracked() != filters {
            command_filters.set(filters);
        }
    });

    create_effect(move |_| {
        refresh_token.get();
        let filters = command_filters.get();
        let had_rows = !tenders.get_untracked().is_empty();
        loading.set(!had_rows);
        page_loading.set(had_rows);
        error.set(None);
        let auth_navigate = auth_navigate.clone();

        spawn_local(async move {
            match Request::get(&edi_tender_data_route(&filters)).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<EdiTenderListResponse>().await {
                        Ok(payload) => {
                            let _ = next_cursor.try_set(payload.next_cursor);
                            let _ = page_limit.try_set(if payload.limit == 0 {
                                normalize_edi_page_limit(&filters.limit)
                            } else {
                                payload.limit
                            });
                            let _ = page_cursor.try_set(payload.cursor);
                            let rows = payload
                                .tenders
                                .into_iter()
                                .map(EdiTenderRow::from_record)
                                .collect::<Vec<_>>();
                            let current_selected =
                                selected_tender_id.try_get_untracked().unwrap_or_default();
                            if !current_selected.is_empty() {
                                let selected =
                                    edi_preserved_selected_tender(&current_selected, &rows)
                                        .unwrap_or_default();
                                if selected.is_empty() {
                                    let _ = edi_inspector_open.try_set(false);
                                }
                                let _ = selected_tender_id.try_set(selected);
                            }
                            let _ = tenders.try_set(rows);
                        }
                        Err(_) => {
                            let _ = error.try_set(Some("EDI tenders unavailable".to_string()));
                        }
                    }
                }
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        let _ = error.try_set(Some("EDI tenders unavailable".to_string()));
                    }
                }
                Err(_) => {
                    let _ = error.try_set(Some("EDI tenders unavailable".to_string()));
                }
            }

            let _ = loading.try_set(false);
            let _ = page_loading.try_set(false);
        });
    });

    view! {
        <section class="feature-page edi-page">
            <header class="feature-header">
                <div>
                    <p class="eyebrow">"Operations"</p>
                    <h1>"EDI / Tenders"</h1>
                </div>
                <button
                    class="edi-import-secondary-action"
                    type="button"
                    aria-label="Import EDI tenders"
                >
                    "Import"
                </button>
            </header>

            <section
                class="feature-layout edi-layout"
                class:inspector-open=move || edi_inspector_open.get()
                class:inspector-closed=move || !edi_inspector_open.get()
                class:edi-density-compact=move || edi_density.get() == "compact"
                class:edi-density-comfortable=move || edi_density.get() == "comfortable"
                class:edi-inspector-standard=move || inspector_width.get() == "standard"
                class:edi-inspector-wide=move || inspector_width.get() == "wide"
            >
                <section class="work-area edi-work-area">
                    <section class="edi-deadline-route-header" aria-label="EDI tender route header">
                        <div>
                            <p class="eyebrow">"Deadline-driven tender queue"</p>
                            <h2>"Tender Queue"</h2>
                            <p>"Prioritize customer tenders by response deadline, review blockers, and response readiness."</p>
                        </div>
                        <div class="edi-deadline-route-card" aria-label="Next tender deadline">
                            <span>"Next tender deadline"</span>
                            <strong>{move || edi_next_tender_deadline_label(&visible_tenders.get())}</strong>
                        </div>
                    </section>
                    <div class="edi-deadline-status-strip" aria-label="EDI tender status summary">
                        <span>
                            <b>"Visible"</b>
                            <strong>{move || visible_tenders.get().len()}</strong>
                        </span>
                        <span>
                            <b>"Incoming"</b>
                            <strong>{move || edi_queue_count(&visible_tenders.get(), "new_tenders")}</strong>
                        </span>
                        <span>
                            <b>"Pending Review"</b>
                            <strong>{move || edi_queue_count(&visible_tenders.get(), "pending_review")}</strong>
                        </span>
                        <span>
                            <b>"Expiring Soon"</b>
                            <strong>{move || edi_queue_count(&visible_tenders.get(), "expiring_soon")}</strong>
                        </span>
                        <span>
                            <b>"Response Issues"</b>
                            <strong>{move || edi_queue_count(&visible_tenders.get(), "failed_responses")}</strong>
                        </span>
                    </div>
                    <div class="edi-status-indicator-row" aria-label="EDI tender status indicators">
                        <span class="edi-status-indicator edi-status-indicator-new">
                            <b>"New"</b>
                            <strong>{move || edi_queue_count(&visible_tenders.get(), "new_tenders")}</strong>
                        </span>
                        <span class="edi-status-indicator edi-status-indicator-review">
                            <b>"Pending Review"</b>
                            <strong>{move || edi_queue_count(&visible_tenders.get(), "pending_review")}</strong>
                        </span>
                        <span class="edi-status-indicator edi-status-indicator-pricing">
                            <b>"Needs Pricing"</b>
                            <strong>{move || edi_queue_count(&visible_tenders.get(), "needs_pricing")}</strong>
                        </span>
                        <span class="edi-status-indicator edi-status-indicator-capacity">
                            <b>"Needs Capacity"</b>
                            <strong>{move || edi_queue_count(&visible_tenders.get(), "needs_capacity")}</strong>
                        </span>
                        <span class="edi-status-indicator edi-status-indicator-expiring">
                            <b>"Expiring Soon"</b>
                            <strong>{move || edi_queue_count(&visible_tenders.get(), "expiring_soon")}</strong>
                        </span>
                        <span class="edi-status-indicator edi-status-indicator-failed">
                            <b>"Failed Response"</b>
                            <strong>{move || edi_queue_count(&visible_tenders.get(), "failed_responses")}</strong>
                        </span>
                    </div>
                    <div class="edi-deadline-queue-shell">
                    <nav class="queue-tabs" aria-label="EDI tender queues">
                        {EDI_TENDER_TABS.iter().map(|tab| {
                            let tab_filter = edi_tender_tab_filter(tab).unwrap_or("new_tenders");
                            let selected = selected_view;
                            let scope = user_scope;
                            view! {
                                <button
                                    type="button"
                                    class:active=move || selected.get() == tab_filter
                                    aria-current=move || if selected.get() == tab_filter { "page" } else { "false" }
                                    aria-label=format!("Show {tab} EDI tenders")
                                    on:click=move |_| {
                                        let mut selected_view_id = selected.get_untracked();
                                        if edi_apply_tender_tab(tab, &mut selected_view_id) {
                                            selected.set(selected_view_id);
                                            edi_save_selected_view(&scope.get_untracked(), tab_filter);
                                        }
                                    }
                                >
                                    {*tab}
                                </button>
                            }
                        }).collect_view()}
                    </nav>
                    <div class="grid-header edi-queue-title-row">
                        <div>
                            <h2>"Queue workspace"</h2>
                            <p class="edi-route-note">"Incoming customer tenders"</p>
                        </div>
                    </div>
                    <div
                        class="table-wrap edi-table-scroll edi-queue-table-region"
                        role="region"
                        aria-label="EDI tender table"
                        tabindex="0"
                        on:keydown=move |event| {
                            let action = edi_keyboard_navigation_action(
                                &event.key(),
                                edi_should_ignore_keyboard_event(&event),
                                !selected_tender_id.get_untracked().is_empty(),
                            );
                            if let Some(action) = action {
                                event.prevent_default();
                                match action {
                                    EdiKeyboardAction::Move(direction) => {
                                        if let Some(tender_id) = edi_next_selected_tender(
                                            &selected_tender_id.get_untracked(),
                                            &visible_tenders.get_untracked(),
                                            direction,
                                        ) {
                                            selected_tender_id.set(tender_id);
                                        }
                                    }
                                    EdiKeyboardAction::OpenInspector => edi_inspector_open.set(true),
                                    EdiKeyboardAction::CloseInspector => edi_inspector_open.set(false),
                                }
                            }
                        }
                    >
                        <table class="edi-tender-table" role="grid" aria-label="EDI tender results">
                            <colgroup>
                                {move || visible_columns.get().iter().map(|column| view! {
                                    <col style=format!("min-width: {}px; width: {}px;", column.min_width_px, column.min_width_px)/>
                                }).collect_view()}
                            </colgroup>
                            <thead role="rowgroup">
                                <tr role="row">
                                    {move || visible_columns.get().iter().map(|column| view! {
                                        <th scope="col" role="columnheader" data-column=column.id>{column.label}</th>
                                    }).collect_view()}
                                </tr>
                            </thead>
                            <tbody role="rowgroup">
                                {move || {
                                    edi_table_body(
                                        loading.get(),
                                        error.get(),
                                        visible_tenders.get(),
                                        visible_columns.get(),
                                        selected_tender_id,
                                    )
                                }}
                            </tbody>
                        </table>
                    </div>
                    <div class="edi-preference-bar" aria-label="EDI tender preferences">
                        <details class="edi-table-settings">
                            <summary aria-label="EDI tender table settings">"View"</summary>
                            <div class="edi-table-settings-panel" aria-label="EDI tender table settings">
                                <div class="edi-table-settings-header">
                                    <strong>"Table settings"</strong>
                                    <span>"Density, columns, and inspector"</span>
                                </div>
                                <div class="edi-table-settings-group">
                                    <span class="edi-table-settings-label">"Density"</span>
                                    <div class="edi-density-toggle" aria-label="EDI tender density">
                                        <button
                                            type="button"
                                            class:active=move || edi_density.get() == "compact"
                                            aria-label="Use compact EDI tender density"
                                            on:click=move |_| {
                                                edi_density.set("compact".to_string());
                                                edi_save_density_preference(&user_scope.get_untracked(), "compact");
                                            }
                                        >
                                            "Compact"
                                        </button>
                                        <button
                                            type="button"
                                            class:active=move || edi_density.get() == "comfortable"
                                            aria-label="Use comfortable EDI tender density"
                                            on:click=move |_| {
                                                edi_density.set("comfortable".to_string());
                                                edi_save_density_preference(&user_scope.get_untracked(), "comfortable");
                                            }
                                        >
                                            "Comfort"
                                        </button>
                                    </div>
                                </div>
                                <div class="edi-table-settings-group">
                                    <span class="edi-table-settings-label">"Columns"</span>
                                    <details class="edi-column-menu">
                                        <summary aria-label="EDI tender column visibility">"Columns"</summary>
                                        <div>
                                            {move || EDI_TENDER_TABLE_COLUMNS.iter().map(|column| {
                                                let id = column.id.to_string();
                                                let id_for_class = id.clone();
                                                let id_for_click = id.clone();
                                                let label = column.label;
                                                let permitted = column
                                                    .permission
                                                    .map(|permission| edi_has_permission(&permissions.get(), permission))
                                                    .unwrap_or(true);
                                                let hidden = hidden_columns.get().contains(&id);
                                                view! {
                                                    <button
                                                        type="button"
                                                        disabled=!permitted || column.id == "tender_id"
                                                        class:active-column=move || !hidden_columns.get().contains(&id_for_class)
                                                        aria-label=format!("Toggle EDI tender column {label}")
                                                        on:click=move |_| {
                                                            if !permitted || id_for_click == "tender_id" {
                                                                return;
                                                            }
                                                            let next = edi_toggle_hidden_column(
                                                                &hidden_columns.get_untracked(),
                                                                &id_for_click,
                                                            );
                                                            edi_save_hidden_columns_preference(
                                                                &user_scope.get_untracked(),
                                                                &next,
                                                            );
                                                            hidden_columns.set(next);
                                                        }
                                                    >
                                                        {if hidden { "Hide" } else { "Show" }}
                                                        " "
                                                        {label}
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </details>
                                </div>
                                <div class="edi-table-settings-group">
                                    <span class="edi-table-settings-label">"Inspector"</span>
                                    <div class="edi-inspector-width-toggle" aria-label="EDI tender inspector width">
                                        <button
                                            type="button"
                                            class:active=move || inspector_width.get() == "standard"
                                            aria-label="Use standard EDI tender inspector width"
                                            on:click=move |_| {
                                                inspector_width.set("standard".to_string());
                                                edi_save_inspector_width_preference(&user_scope.get_untracked(), "standard");
                                            }
                                        >
                                            "Standard"
                                        </button>
                                        <button
                                            type="button"
                                            class:active=move || inspector_width.get() == "wide"
                                            aria-label="Use wide EDI tender inspector width"
                                            on:click=move |_| {
                                                inspector_width.set("wide".to_string());
                                                edi_save_inspector_width_preference(&user_scope.get_untracked(), "wide");
                                            }
                                        >
                                            "Wide"
                                        </button>
                                    </div>
                                </div>
                                <button
                                    type="button"
                                    class="edi-preferences-reset"
                                    aria-label="Reset EDI tender preferences"
                                    on:click=move |_| {
                                        let defaults = edi_default_user_preferences();
                                        edi_reset_user_preferences(&user_scope.get_untracked());
                                        hidden_columns.set(defaults.hidden_columns.clone());
                                        edi_density.set(defaults.density.clone());
                                        inspector_width.set(defaults.inspector_width.clone());
                                        selected_view.set(defaults.selected_view.clone());
                                        custom_saved_views.set(defaults.custom_saved_views.clone());
                                        command_filters.set(defaults.filters.clone());
                                        edi_replace_command_route(&defaults.filters);
                                    }
                                >
                                    "Reset"
                                </button>
                            </div>
                        </details>
                    </div>
                    <div class="edi-command-bar" aria-label="EDI tender command bar">
                        <div class="edi-command-filters edi-compact-filter-row">
                            {let schedule_search_navigation = search_navigation_handle.clone();
                            view! {
                            <input
                                type="search"
                                aria-label="Search EDI tenders"
                                placeholder="Search"
                                prop:value=move || command_filters.get().query
                                on:input=move |event| {
                                    let mut filters = command_filters.get();
                                    filters.query = event_target_value(&event);
                                    command_filters.set(filters.clone());
                                    schedule_edi_search_navigation(
                                        schedule_search_navigation.clone(),
                                        filters,
                                    );
                                }
                            />
                            }}
                            <select
                                aria-label="Status"
                                prop:value=move || command_filters.get().status
                                on:change=move |event| {
                                    let mut filters = command_filters.get();
                                    filters.status = event_target_value(&event);
                                    command_filters.set(filters.clone());
                                    edi_replace_command_route(&filters);
                                }
                            >
                                <option value="">"Status"</option>
                                <option value="new_tenders">"New"</option>
                                <option value="pending_review">"Pending"</option>
                                <option value="accepted">"Accepted"</option>
                                <option value="rejected">"Rejected"</option>
                            </select>
                            <input
                                type="text"
                                aria-label="Customer"
                                placeholder="Customer"
                                prop:value=move || command_filters.get().customer
                                on:input=move |event| {
                                    let mut filters = command_filters.get();
                                    filters.customer = event_target_value(&event);
                                    command_filters.set(filters.clone());
                                    edi_replace_command_route(&filters);
                                }
                            />
                            <input
                                type="text"
                                aria-label="Partner"
                                placeholder="Partner"
                                prop:value=move || command_filters.get().partner
                                on:input=move |event| {
                                    let mut filters = command_filters.get();
                                    filters.partner = event_target_value(&event);
                                    command_filters.set(filters.clone());
                                    edi_replace_command_route(&filters);
                                }
                            />
                            <select
                                aria-label="Response deadline"
                                prop:value=move || command_filters.get().deadline
                                on:change=move |event| {
                                    let mut filters = command_filters.get();
                                    filters.deadline = event_target_value(&event);
                                    command_filters.set(filters.clone());
                                    edi_replace_command_route(&filters);
                                }
                            >
                                <option value="">"Deadline"</option>
                                <option value="expiring_soon">"Expiring"</option>
                                <option value="expired">"Expired"</option>
                            </select>
                            <input
                                type="text"
                                aria-label="Lane"
                                placeholder="Lane"
                                prop:value=move || command_filters.get().lane
                                on:input=move |event| {
                                    let mut filters = command_filters.get();
                                    filters.lane = event_target_value(&event);
                                    command_filters.set(filters.clone());
                                    edi_replace_command_route(&filters);
                                }
                            />
                        </div>
                        <div class="edi-command-actions">
                            {move || {
                                view! {
                                    <button
                                        type="button"
                                        aria-label="Refresh EDI tenders"
                                        on:click=move |_| refresh_token.update(|token| *token += 1)
                                    >
                                        "Refresh"
                                    </button>
                                    <a
                                        href=move || {
                                            edi_tender_export_action(
                                                &command_filters.get(),
                                                &permissions.get(),
                                                visible_tenders.get().len(),
                                            ).route
                                        }
                                        class:disabled-action=move || {
                                            edi_tender_export_action(
                                                &command_filters.get(),
                                                &permissions.get(),
                                                visible_tenders.get().len(),
                                            ).disabled_reason.is_some()
                                        }
                                        aria-disabled=move || {
                                            edi_tender_export_action(
                                                &command_filters.get(),
                                                &permissions.get(),
                                                visible_tenders.get().len(),
                                            ).disabled_reason.is_some().to_string()
                                        }
                                        aria-label="Export EDI tenders"
                                        title=move || {
                                            edi_tender_export_action(
                                                &command_filters.get(),
                                                &permissions.get(),
                                                visible_tenders.get().len(),
                                            ).disabled_reason.unwrap_or("Export")
                                        }
                                    >
                                        "Export"
                                    </a>
                                    {move || selected_tender.get().map(|row| {
                                        let permission_list = permissions.get();
                                        let accept_action = edi_accept_tender_action(&row, &permission_list);
                                        let reject_action = edi_reject_tender_action(
                                            &row,
                                            &permission_list,
                                            "operator_prompt",
                                            None,
                                        );
                                        let pricing_action = edi_pricing_review_action(
                                            &row,
                                            &permission_list,
                                            Some("operator_toolbar"),
                                        );
                                        let task_action = edi_tender_task_creation_action(&row, &permission_list);
                                        view! {
                                            <div class="edi-selected-action-bar" aria-label="Selected EDI tender actions">
                                                <span class="edi-selected-count">"1 selected"</span>
                                                <button
                                                    type="button"
                                                    aria-label="Assign task to selected EDI tender"
                                                    title=task_action.state
                                                    disabled=!task_action.enabled
                                                    on:click=move |_| edi_inspector_open.set(true)
                                                >
                                                    "Assign task"
                                                </button>
                                                <button
                                                    type="button"
                                                    aria-label="Accept selected EDI tender"
                                                    title=accept_action.state
                                                    disabled=!accept_action.enabled
                                                    on:click=move |_| edi_inspector_open.set(true)
                                                >
                                                    "Accept"
                                                </button>
                                                <button
                                                    type="button"
                                                    aria-label="Reject selected EDI tender"
                                                    title=reject_action.state
                                                    disabled=!reject_action.enabled
                                                    on:click=move |_| edi_inspector_open.set(true)
                                                >
                                                    "Reject"
                                                </button>
                                                <button
                                                    type="button"
                                                    aria-label="Request pricing for selected EDI tender"
                                                    title=pricing_action.state
                                                    disabled=!pricing_action.enabled
                                                    on:click=move |_| edi_inspector_open.set(true)
                                                >
                                                    "Request pricing"
                                                </button>
                                                <details class="edi-selected-more-menu">
                                                    <summary aria-label="More selected EDI tender actions">"More"</summary>
                                                    <div>
                                                        <button
                                                            type="button"
                                                            aria-label="Review selected EDI tender bulk action"
                                                            title=move || {
                                                                edi_tender_bulk_action(
                                                                    "mark_reviewed",
                                                                    &[selected_tender_id.get()],
                                                                    &permissions.get(),
                                                                    false,
                                                                )
                                                                .disabled_reason
                                                                .unwrap_or("Bulk preview")
                                                            }
                                                            on:click=move |_| {
                                                                let action = edi_tender_bulk_action(
                                                                    "mark_reviewed",
                                                                    &[selected_tender_id.get_untracked()],
                                                                    &permissions.get_untracked(),
                                                                    false,
                                                                );
                                                                if let Some(reason) = action.disabled_reason {
                                                                    bulk_status.set(Some(reason.to_string()));
                                                                    return;
                                                                }
                                                                let route = action.route.to_string();
                                                                let idempotency_key = action.idempotency_key.clone();
                                                                let payload = serde_json::json!({
                                                                    "action": action.action,
                                                                    "tender_ids": action.tender_ids,
                                                                    "confirmed": false,
                                                                    "reason": "operator_bulk_preview"
                                                                });
                                                                let bulk_status_after = bulk_status;
                                                                let refresh_after_bulk = refresh_token;
                                                                bulk_status.set(Some("Reviewing bulk action".to_string()));
                                                                spawn_local(async move {
                                                                    let request = Request::post(&route)
                                                                        .header("x-sabertms-csrf", "loads.v1")
                                                                        .header("idempotency-key", &idempotency_key)
                                                                        .json(&payload);
                                                                    match request {
                                                                        Ok(request) => match request.send().await {
                                                                            Ok(response) if response.ok() => {
                                                                                let _ = bulk_status_after.try_set(Some(
                                                                                    "Bulk preview ready".to_string(),
                                                                                ));
                                                                                let _ = refresh_after_bulk.try_update(|token| *token += 1);
                                                                            }
                                                                            _ => {
                                                                                let _ = bulk_status_after.try_set(Some(
                                                                                    "Bulk preview failed".to_string(),
                                                                                ));
                                                                            }
                                                                        },
                                                                        Err(_) => {
                                                                            let _ = bulk_status_after.try_set(Some(
                                                                                "Bulk preview failed".to_string(),
                                                                            ));
                                                                        }
                                                                    }
                                                                });
                                                            }
                                                            disabled=move || {
                                                                edi_tender_bulk_action(
                                                                    "mark_reviewed",
                                                                    &[selected_tender_id.get()],
                                                                    &permissions.get(),
                                                                    false,
                                                                )
                                                                .disabled_reason
                                                                .is_some()
                                                            }
                                                        >
                                                            "Bulk preview"
                                                        </button>
                                                    </div>
                                                </details>
                                                <span class="edi-bulk-status" aria-live="polite">
                                                    {move || bulk_status.get().unwrap_or_default()}
                                                </span>
                                            </div>
                                        }
                                    })}
                                }
                            }}
                        </div>
                    </div>
                    <details class="edi-advanced-filter-disclosure">
                        <summary aria-label="Open advanced EDI tender filters">"More filters"</summary>
                    <div class="edi-advanced-filter-panel" aria-label="Advanced EDI tender filters">
                        <select
                            aria-label="Date range"
                            prop:value=move || command_filters.get().date_range
                            on:change=move |event| {
                                let mut filters = command_filters.get();
                                filters.date_range = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            <option value="">"Date"</option>
                            <option value="today">"Today"</option>
                            <option value="this_week">"Week"</option>
                        </select>
                        <select
                            aria-label="Mode"
                            prop:value=move || command_filters.get().mode
                            on:change=move |event| {
                                let mut filters = command_filters.get();
                                filters.mode = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            <option value="">"Mode"</option>
                            <option value="truckload">"Truckload"</option>
                            <option value="ltl">"LTL"</option>
                            <option value="intermodal">"Intermodal"</option>
                        </select>
                        <select
                            aria-label="Exception"
                            prop:value=move || command_filters.get().exception
                            on:change=move |event| {
                                let mut filters = command_filters.get();
                                filters.exception = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            <option value="">"Exception"</option>
                            <option value="needs_pricing">"Pricing"</option>
                            <option value="needs_capacity">"Capacity"</option>
                            <option value="duplicate_conflict">"Conflict"</option>
                            <option value="failed_responses">"Failed"</option>
                        </select>
                        <select
                            aria-label="Sort EDI tenders"
                            prop:value=move || command_filters.get().sort
                            on:change=move |event| {
                                let mut filters = command_filters.get();
                                filters.sort = normalize_edi_sort_token(&event_target_value(&event));
                                command_filters.set(filters.clone());
                                edi_save_sort_preference(&user_scope.get_untracked(), &filters.sort);
                                edi_replace_command_route(&filters);
                            }
                        >
                            {move || edi_sort_options(&permissions.get()).into_iter().map(|(value, label)| view! {
                                <option value=value>{label}</option>
                            }).collect_view()}
                        </select>
                        <input
                            type="text"
                            aria-label="Owner"
                            placeholder="Owner"
                            prop:value=move || command_filters.get().owner
                            on:input=move |event| {
                                let mut filters = command_filters.get();
                                filters.owner = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        />
                        <input
                            type="text"
                            aria-label="Pickup window"
                            placeholder="Pickup"
                            prop:value=move || command_filters.get().pickup_window
                            on:input=move |event| {
                                let mut filters = command_filters.get();
                                filters.pickup_window = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        />
                        <input
                            type="text"
                            aria-label="Delivery window"
                            placeholder="Delivery"
                            prop:value=move || command_filters.get().delivery_window
                            on:input=move |event| {
                                let mut filters = command_filters.get();
                                filters.delivery_window = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        />
                        <input
                            type="text"
                            aria-label="Updated"
                            placeholder="Updated"
                            prop:value=move || command_filters.get().updated
                            on:input=move |event| {
                                let mut filters = command_filters.get();
                                filters.updated = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        />
                        <select
                            aria-label="Equipment"
                            prop:value=move || command_filters.get().equipment
                            on:change=move |event| {
                                let mut filters = command_filters.get();
                                filters.equipment = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            <option value="">"Equip"</option>
                            <option value="dry_van">"Dry Van"</option>
                            <option value="reefer">"Reefer"</option>
                            <option value="flatbed">"Flatbed"</option>
                        </select>
                        <input
                            type="text"
                            aria-label="Commodity"
                            placeholder="Commodity"
                            prop:value=move || command_filters.get().commodity
                            on:input=move |event| {
                                let mut filters = command_filters.get();
                                filters.commodity = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        />
                        <select
                            aria-label="Pricing state"
                            disabled=move || !edi_can_view_financials(&permissions.get())
                            prop:value=move || command_filters.get().pricing_state
                            on:change=move |event| {
                                let mut filters = command_filters.get();
                                filters.pricing_state = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            <option value="">"Pricing"</option>
                            <option value="ready">"Ready"</option>
                            <option value="needs_pricing">"Needs"</option>
                            <option value="review">"Review"</option>
                        </select>
                        <select
                            aria-label="Capacity state"
                            prop:value=move || command_filters.get().capacity_state
                            on:change=move |event| {
                                let mut filters = command_filters.get();
                                filters.capacity_state = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            <option value="">"Capacity"</option>
                            <option value="ready">"Ready"</option>
                            <option value="needs_capacity">"Needs"</option>
                            <option value="review">"Review"</option>
                        </select>
                        <select
                            aria-label="Duplicate state"
                            prop:value=move || command_filters.get().duplicate_state
                            on:change=move |event| {
                                let mut filters = command_filters.get();
                                filters.duplicate_state = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            <option value="">"Duplicate"</option>
                            <option value="clear">"Clear"</option>
                            <option value="duplicate_conflict">"Conflict"</option>
                        </select>
                        <select
                            aria-label="Validation state"
                            prop:value=move || command_filters.get().validation_state
                            on:change=move |event| {
                                let mut filters = command_filters.get();
                                filters.validation_state = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            <option value="">"Validation"</option>
                            <option value="valid">"Valid"</option>
                            <option value="validation_failed">"Failed"</option>
                            <option value="review">"Review"</option>
                        </select>
                        <select
                            aria-label="EDI/API state"
                            prop:value=move || command_filters.get().edi_api_state
                            on:change=move |event| {
                                let mut filters = command_filters.get();
                                filters.edi_api_state = event_target_value(&event);
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            <option value="">"EDI/API"</option>
                            <option value="parsed">"Parsed"</option>
                            <option value="failed">"Failed"</option>
                            <option value="rejected">"Rejected"</option>
                        </select>
                    </div>
                    </details>
                    <div class="edi-secondary-filter-surface edi-active-filter-surface" aria-label="Active EDI tender filter chips">
                        <span class="edi-secondary-filter-label">"Active filters"</span>
                        <div class="edi-filter-chip-row" aria-label="Active EDI tender filters">
                            {move || active_edi_filter_chips(&command_filters.get(), &permissions.get()).into_iter().map(|chip| {
                                view! {
                                    <button
                                        type="button"
                                        aria-label=format!("Clear {} filter", chip.label)
                                        on:click=move |_| {
                                            let filters = clear_edi_filter(command_filters.get(), chip.id);
                                            command_filters.set(filters.clone());
                                            edi_replace_command_route(&filters);
                                        }
                                    >
                                        <span>{chip.label}</span>
                                        <strong>"Clear"</strong>
                                    </button>
                                }
                            }).collect_view()}
                            <button
                                type="button"
                                aria-label="Clear all EDI tender filters"
                                on:click=move |_| {
                                    let filters = clear_edi_filter(command_filters.get(), "all");
                                    command_filters.set(filters.clone());
                                    edi_replace_command_route(&filters);
                                }
                            >
                                <span>"All"</span>
                                <strong>"Clear"</strong>
                            </button>
                        </div>
                    </div>
                    <div class="edi-pagination-footer" aria-label="EDI tender pagination">
                        <button
                            type="button"
                            disabled=move || page_cursor.get() == 0 || page_loading.get()
                            on:click=move |_| {
                                let filters = edi_previous_page_filters(&command_filters.get());
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            "Previous"
                        </button>
                        <span class="edi-pagination-size">
                            {move || format!("Rows per page: {}", page_limit.get())}
                        </span>
                        <select
                            aria-label="EDI tender page size"
                            prop:value=move || page_limit.get().to_string()
                            on:change=move |event| {
                                let filters = set_edi_page_limit(
                                    command_filters.get(),
                                    &event_target_value(&event),
                                );
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            <option value="25">"25"</option>
                            <option value="50">"50"</option>
                            <option value="100">"100"</option>
                        </select>
                        <span class="edi-pagination-page">
                            {move || if page_loading.get() {
                                "Loading page".to_string()
                            } else {
                                edi_page_label(page_cursor.get(), page_limit.get())
                            }}
                        </span>
                        <button
                            type="button"
                            disabled=move || next_cursor.get().is_none() || page_loading.get()
                            on:click=move |_| {
                                let filters = edi_next_page_filters(&command_filters.get(), next_cursor.get());
                                command_filters.set(filters.clone());
                                edi_replace_command_route(&filters);
                            }
                        >
                            "Next"
                        </button>
                    </div>
                    <div class="edi-secondary-filter-surface edi-saved-view-surface" aria-label="EDI tender saved view presets">
                        <span class="edi-secondary-filter-label">"Saved view presets"</span>
                    <div class="edi-saved-view-bar" aria-label="EDI tender saved views">
                        <div class="edi-saved-view-list">
                            {move || edi_all_saved_views(&custom_saved_views.get()).into_iter().map(|view| {
                                let view_id = view.id.clone();
                                let selected = selected_view;
                                let scope = user_scope;
                                view! {
                                    <button
                                        type="button"
                                        class:active=move || selected.get() == view_id
                                        aria-label=format!("Apply EDI tender saved view {}", view.label)
                                        on:click=move |_| {
                                            selected.set(view.id.clone());
                                            edi_save_selected_view(&scope.get(), &view.id);
                                        }
                                    >
                                        {view.label}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                        <div class="edi-save-view">
                            <input
                                type="text"
                                aria-label="EDI tender saved view name"
                                placeholder="View name"
                                prop:value=move || custom_view_name.get()
                                on:input=move |event| custom_view_name.set(event_target_value(&event))
                            />
                            <button
                                type="button"
                                aria-label="Save EDI tender view"
                                on:click=move |_| {
                                    let label = custom_view_name.get();
                                    if let Some(view) = edi_custom_saved_view(&label, &selected_view.get()) {
                                        let mut views = custom_saved_views.get();
                                        views.retain(|existing| existing.id != view.id);
                                        views.push(view);
                                        edi_save_custom_saved_views(&user_scope.get(), &views);
                                        custom_saved_views.set(views);
                                        custom_view_name.set(String::new());
                                    }
                                }
                            >
                                "Save"
                            </button>
                        </div>
                    </div>
                    </div>

                    <div class="edi-selected-tender-summary" aria-live="polite">
                        {move || {
                            selected_tender.get().map(|row| view! {
                                <span>"Selected"</span>
                                <strong>{row.tender_id}</strong>
                                <em>{row.customer}</em>
                                <em>{row.status}</em>
                            }).unwrap_or_else(|| view! {
                                <span>"Selected"</span>
                                <strong>"None"</strong>
                                <em>"Choose a tender row"</em>
                            })
                        }}
                    </div>

                    </div>
                </section>
                <aside
                    class="edi-tender-inspector edi-keyboard-inspector edi-deadline-inspector"
                    aria-label="EDI tender inspector"
                    hidden=move || !edi_inspector_open.get()
                >
                    {move || {
                        selected_tender.get().map(|row| {
                            let sections = edi_tender_inspector_sections(&row, &permissions.get());
                            view! {
                            <div class="edi-tender-inspector-header edi-keyboard-inspector-header">
                                <span>"Tender Inspector"</span>
                                <button type="button" on:click=move |_| edi_inspector_open.set(false)>"Close"</button>
                            </div>
                            <div class="edi-tender-inspector-body">
                                {sections.into_iter().map(|section| view! {
                                    <section class="edi-tender-inspector-section">
                                        <h3>{section.title}</h3>
                                        <dl>
                                            {section.rows.into_iter().map(|row| view! {
                                                <div>
                                                    <dt>{row.label}</dt>
                                                    <dd>
                                                        {if let Some(action) = row.action.clone() {
                                                            let refresh_after_action = refresh_token;
                                                            let button_label = row.value.clone();
                                                            view! {
                                                                <button
                                                                    type="button"
                                                                    class="edi-inspector-action"
                                                                    disabled=!action.enabled
                                                                    on:click=move |_| {
                                                                        if !action.enabled {
                                                                            return;
                                                                        }
                                                                let route = action.route.clone();
                                                                let idempotency_key = action.idempotency_key.clone();
                                                                let tender_id = action.tender_id.clone();
                                                                let deadline_token = action.deadline_token.clone();
                                                                let expected_updated_at =
                                                                    action.expected_updated_at.clone();
                                                                let requires_reason = action.requires_reason;
                                                                let requires_change_request = action.requires_change_request;
                                                                let requires_hold = action.requires_hold;
                                                                let requires_owner_assignment = action.requires_owner_assignment;
                                                                let requires_pricing_review = action.requires_pricing_review;
                                                                let requires_capacity_review = action.requires_capacity_review;
                                                                let requires_create_load = action.requires_create_load;
                                                                let requires_link_existing_load = action.requires_link_existing_load;
                                                                let link_load_id = action.link_load_id.clone();
                                                                let requires_mark_duplicate = action.requires_mark_duplicate;
                                                                let duplicate_target_id = action.duplicate_target_id.clone();
                                                                let duplicate_reason = action.duplicate_reason.clone();
                                                                let requires_validation_resolution = action.requires_validation_resolution;
                                                                let validation_issue_code = action.validation_issue_code.clone();
                                                                let validation_field = action.validation_field.clone();
                                                                let validation_reason = action.validation_reason.clone();
                                                                let requires_response_retry = action.requires_response_retry;
                                                                let requires_task_creation = action.requires_task_creation;
                                                                let task_title = action.task_title.clone();
                                                                let task_condition = action.task_condition.clone();
                                                                let requires_internal_note_create =
                                                                    action.requires_internal_note_create;
                                                                spawn_local(async move {
                                                                    let mut idempotency_key = idempotency_key;
                                                                    let mut payload = serde_json::json!({});
                                                                    let csrf_value = if requires_task_creation {
                                                                        "dashboard.v1"
                                                                    } else {
                                                                        "loads.v1"
                                                                    };
                                                                    if requires_reason {
                                                                        let Some(reason) = edi_prompt_tender_reject_reason_code() else {
                                                                            return;
                                                                        };
                                                                        let Some(reason_code) = edi_normalize_reject_reason_code(&reason) else {
                                                                            return;
                                                                        };
                                                                        let notes = edi_prompt_tender_reject_notes();
                                                                        idempotency_key = edi_reject_tender_idempotency_key_parts(
                                                                            &tender_id,
                                                                            &reason_code,
                                                                            &deadline_token,
                                                                        );
                                                                        payload = serde_json::json!({
                                                                            "reason_code": reason_code,
                                                                            "notes": edi_reject_note_payload(&reason_code, notes.as_deref()),
                                                                        });
                                                                    } else if requires_change_request {
                                                                        let Some(fields) = edi_prompt_tender_request_change_fields() else {
                                                                            return;
                                                                        };
                                                                        let requested_fields = edi_normalize_request_change_fields(&fields);
                                                                        if requested_fields.is_empty() {
                                                                            return;
                                                                        }
                                                                        let notes = edi_prompt_tender_request_change_notes();
                                                                        idempotency_key = edi_request_change_idempotency_key_parts(
                                                                            &tender_id,
                                                                            &requested_fields,
                                                                            &deadline_token,
                                                                        );
                                                                        payload = serde_json::json!({
                                                                            "fields": requested_fields,
                                                                            "notes": edi_request_change_safe_notes(notes.as_deref()),
                                                                        });
                                                                    } else if requires_hold {
                                                                        let Some(reason) = edi_prompt_tender_hold_reason() else {
                                                                            return;
                                                                        };
                                                                        let Some(owner) = edi_prompt_tender_hold_owner() else {
                                                                            return;
                                                                        };
                                                                        let Some(reason) = edi_normalize_hold_reason(&reason) else {
                                                                            return;
                                                                        };
                                                                        let Some(owner) = edi_normalize_hold_owner(&owner) else {
                                                                            return;
                                                                        };
                                                                        idempotency_key = edi_hold_idempotency_key_parts(
                                                                            &tender_id,
                                                                            &reason,
                                                                            &owner,
                                                                            &deadline_token,
                                                                        );
                                                                        payload = serde_json::json!({
                                                                            "reason": reason,
                                                                            "owner": owner,
                                                                        });
                                                                    } else if requires_owner_assignment {
                                                                        let Some(owner) = edi_prompt_tender_assignment_owner() else {
                                                                            return;
                                                                        };
                                                                        let Some(owner) = edi_normalize_assignment_owner(&owner) else {
                                                                            return;
                                                                        };
                                                                        let reason = edi_prompt_tender_assignment_reason()
                                                                            .and_then(|reason| edi_normalize_assignment_reason(&reason))
                                                                            .unwrap_or_else(|| "not_provided".to_string());
                                                                        idempotency_key = edi_assign_owner_idempotency_key_parts(
                                                                            &tender_id,
                                                                            &owner,
                                                                            &reason,
                                                                        );
                                                                        payload = serde_json::json!({
                                                                            "owner": owner,
                                                                            "reason": reason,
                                                                        });
                                                                    } else if requires_pricing_review {
                                                                        let reason = edi_prompt_tender_pricing_review_reason()
                                                                            .and_then(|reason| edi_normalize_pricing_review_reason(&reason))
                                                                            .unwrap_or_else(|| "not_provided".to_string());
                                                                        idempotency_key = edi_pricing_review_idempotency_key_parts(
                                                                            &tender_id,
                                                                            &deadline_token,
                                                                            &reason,
                                                                        );
                                                                        payload = serde_json::json!({
                                                                            "reason": reason,
                                                                        });
                                                                    } else if requires_capacity_review {
                                                                        let reason = edi_prompt_tender_capacity_review_reason()
                                                                            .and_then(|reason| edi_normalize_capacity_review_reason(&reason))
                                                                            .unwrap_or_else(|| "not_provided".to_string());
                                                                        idempotency_key = edi_capacity_review_idempotency_key_parts(
                                                                            &tender_id,
                                                                            &deadline_token,
                                                                            &reason,
                                                                        );
                                                                        payload = serde_json::json!({
                                                                            "reason": reason,
                                                                        });
                                                                    } else if requires_create_load {
                                                                        payload = serde_json::json!({
                                                                            "source": "edi_tender",
                                                                            "tender_id": tender_id,
                                                                        });
                                                                    } else if requires_link_existing_load {
                                                                        payload = serde_json::json!({
                                                                            "source": "edi_tender",
                                                                            "tender_id": tender_id,
                                                                            "load_id": link_load_id,
                                                                        });
                                                                    } else if requires_mark_duplicate {
                                                                        payload = serde_json::json!({
                                                                            "source": "edi_tender",
                                                                            "tender_id": tender_id,
                                                                            "duplicate_tender_id": duplicate_target_id,
                                                                            "reason": duplicate_reason,
                                                                        });
                                                                    } else if requires_validation_resolution {
                                                                        payload = serde_json::json!({
                                                                            "source": "edi_tender",
                                                                            "tender_id": tender_id,
                                                                            "issue_code": validation_issue_code,
                                                                            "field": validation_field,
                                                                            "reason": validation_reason,
                                                                            "preserve_original_payload": true,
                                                                        });
                                                                    } else if requires_response_retry {
                                                                        payload = serde_json::json!({
                                                                            "source": "edi_tender",
                                                                            "tender_id": tender_id,
                                                                        });
                                                                    } else if requires_task_creation {
                                                                        payload = serde_json::json!({
                                                                            "title": task_title,
                                                                            "source_record_kind": "edi_tender",
                                                                            "source_record_id": tender_id,
                                                                            "source_condition": task_condition,
                                                                        });
                                                                    } else if requires_internal_note_create {
                                                                        let Some(body) = edi_prompt_internal_note_body() else {
                                                                            return;
                                                                        };
                                                                        let safe_body = edi_internal_note_safe_body(&body);
                                                                        if safe_body == "-" {
                                                                            return;
                                                                        }
                                                                        idempotency_key =
                                                                            edi_internal_note_idempotency_key_parts(
                                                                                &tender_id,
                                                                                &safe_body,
                                                                            );
                                                                        payload = serde_json::json!({
                                                                            "source": "edi_tender",
                                                                            "tender_id": tender_id,
                                                                            "body": safe_body,
                                                                            "visibility": "internal",
                                                                        });
                                                                    }
                                                                    if !requires_task_creation
                                                                        && !expected_updated_at.trim().is_empty()
                                                                    {
                                                                        payload["expected_updated_at"] =
                                                                            serde_json::json!(expected_updated_at);
                                                                    }
                                                                    let request = Request::post(&route)
                                                                        .header("x-sabertms-csrf", csrf_value)
                                                                        .header("idempotency-key", &idempotency_key)
                                                                                .json(&payload);
                                                                            if let Ok(request) = request {
                                                                                if request.send().await.map(|response| response.ok()).unwrap_or(false) {
                                                                                    let _ = refresh_after_action.try_update(|token| *token += 1);
                                                                                }
                                                                            }
                                                                        });
                                                                    }
                                                                >
                                                                    {button_label}
                                                                </button>
                                                            }.into_view()
                                                        } else {
                                                            row.href.map(|href| view! {
                                                                <a class="edi-inspector-link" href=href>{row.value.clone()}</a>
                                                            }.into_view()).unwrap_or_else(|| view! {
                                                                {row.value.clone()}
                                                            }.into_view())
                                                        }}
                                                    </dd>
                                                </div>
                                            }).collect_view()}
                                        </dl>
                                    </section>
                                }).collect_view()}
                            </div>
                            }
                        }).unwrap_or_else(|| view! {
                            <div class="edi-tender-inspector-header edi-keyboard-inspector-header">
                                <span>"Tender Inspector"</span>
                                <button type="button" on:click=move |_| edi_inspector_open.set(false)>"Close"</button>
                            </div>
                            <div class="edi-tender-inspector-empty">
                                <strong>"No tender selected"</strong>
                                <p>
                                    "Select a tender row to review customer, lane, deadline, pricing, capacity, EDI response status, and available actions."
                                </p>
                            </div>
                        })
                    }}
                </aside>
            </section>
        </section>
    }
}

fn edi_default_saved_views() -> Vec<EdiSavedView> {
    [
        ("new_tenders", "New", "new_tenders"),
        ("pending_review", "Pending Review", "pending_review"),
        ("auto_accept", "Auto Accept", "auto_accept"),
        ("needs_pricing", "Needs Pricing", "needs_pricing"),
        ("needs_capacity", "Needs Capacity", "needs_capacity"),
        ("rejected", "Rejected", "rejected"),
        ("accepted", "Accepted", "accepted"),
        ("expiring_soon", "Expiring Soon", "expiring_soon"),
        ("failed_responses", "Failed Responses", "failed_responses"),
        ("ack_issues", "Ack Issues", "ack_issues"),
        (
            "duplicate_conflict",
            "Duplicate / Conflict",
            "duplicate_conflict",
        ),
    ]
    .into_iter()
    .map(|(id, label, filter)| EdiSavedView {
        id: id.to_string(),
        label: label.to_string(),
        filter: filter.to_string(),
        custom: false,
    })
    .collect()
}

fn edi_all_saved_views(custom_views: &[EdiSavedView]) -> Vec<EdiSavedView> {
    let mut views = edi_default_saved_views();
    views.extend(custom_views.iter().cloned());
    views
}

fn edi_queue_count(rows: &[EdiTenderRow], filter: &str) -> usize {
    rows.iter()
        .filter(|row| edi_tender_matches_saved_view(row, filter))
        .count()
}

fn edi_tender_matches_saved_view(row: &EdiTenderRow, filter: &str) -> bool {
    edi_row_matches_saved_filter(row, filter)
}

fn edi_next_tender_deadline_label(rows: &[EdiTenderRow]) -> String {
    rows.iter()
        .map(|row| row.response_deadline.trim())
        .find(|deadline| !deadline.is_empty() && *deadline != "-")
        .unwrap_or("-")
        .to_string()
}

fn edi_custom_saved_view(label: &str, selected_filter: &str) -> Option<EdiSavedView> {
    let label = label.trim();
    if label.is_empty() {
        return None;
    }
    let id = format!("custom_{}", normalize_edi_saved_view_id(label));
    Some(EdiSavedView {
        id,
        label: label.chars().take(32).collect(),
        filter: selected_filter.to_string(),
        custom: true,
    })
}

fn normalize_edi_saved_view_id(value: &str) -> String {
    let normalized = value
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect::<String>();
    normalized
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

fn edi_user_scope(email: &str) -> String {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        EDI_WORKSPACE_SCOPE.to_string()
    } else {
        trimmed.to_ascii_lowercase()
    }
}

fn edi_saved_views_storage_key(scope: &str) -> String {
    format!("sabertms.edi.saved-views.{}", edi_user_scope(scope))
}

fn edi_selected_view_storage_key(scope: &str) -> String {
    format!("sabertms.edi.selected-view.{}", edi_user_scope(scope))
}

fn edi_preferences_storage_key(scope: &str) -> String {
    format!("sabertms.edi.preferences.{}", edi_user_scope(scope))
}

fn edi_backend_preferences_route() -> &'static str {
    EDI_USER_PREFERENCES_ROUTE
}

fn edi_default_user_preferences() -> EdiUserPreferences {
    EdiUserPreferences {
        hidden_columns: Vec::new(),
        density: "compact".to_string(),
        selected_view: "new_tenders".to_string(),
        sort: "updated_desc".to_string(),
        filters: EdiCommandFilters {
            sort: "updated_desc".to_string(),
            limit: EDI_DEFAULT_PAGE_LIMIT.to_string(),
            ..Default::default()
        },
        inspector_width: "standard".to_string(),
        custom_saved_views: Vec::new(),
    }
}

fn normalize_edi_density(value: &str) -> String {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "comfortable" | "comfort" => "comfortable",
        _ => "compact",
    }
    .to_string()
}

fn normalize_edi_inspector_width(value: &str) -> String {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "wide" | "expanded" => "wide",
        _ => "standard",
    }
    .to_string()
}

fn normalize_edi_hidden_columns(columns: &[String]) -> Vec<String> {
    let allowed = EDI_TENDER_TABLE_COLUMNS
        .iter()
        .map(|column| column.id)
        .collect::<Vec<_>>();
    let mut normalized = Vec::new();
    for column in columns {
        let id = column.trim();
        if id != "tender_id" && allowed.contains(&id) && !normalized.iter().any(|item| item == id) {
            normalized.push(id.to_string());
        }
    }
    normalized
}

fn normalize_edi_user_preferences(mut preferences: EdiUserPreferences) -> EdiUserPreferences {
    let defaults = edi_default_user_preferences();
    preferences.hidden_columns = normalize_edi_hidden_columns(&preferences.hidden_columns);
    preferences.density = normalize_edi_density(&preferences.density);
    preferences.selected_view = if preferences.selected_view.trim().is_empty() {
        defaults.selected_view
    } else {
        preferences.selected_view.trim().to_string()
    };
    preferences.sort = normalize_edi_sort_token(&preferences.sort);
    preferences.filters.sort = normalize_edi_sort_token(&preferences.filters.sort);
    preferences.filters.limit = normalize_edi_page_limit(&preferences.filters.limit).to_string();
    preferences.filters.cursor = normalize_edi_page_cursor(&preferences.filters.cursor).to_string();
    preferences.filters.archive_scope =
        normalize_edi_archive_scope(&preferences.filters.archive_scope).to_string();
    preferences.inspector_width = normalize_edi_inspector_width(&preferences.inspector_width);
    preferences.custom_saved_views = preferences
        .custom_saved_views
        .into_iter()
        .filter(|view| {
            view.custom && !view.label.trim().is_empty() && !view.filter.trim().is_empty()
        })
        .collect();
    preferences
}

fn edi_filters_are_default(filters: &EdiCommandFilters) -> bool {
    let mut normalized = filters.clone();
    normalized.sort = normalize_edi_sort_token(&normalized.sort);
    normalized.limit = normalize_edi_page_limit(&normalized.limit).to_string();
    normalized.cursor = normalize_edi_page_cursor(&normalized.cursor).to_string();

    let defaults = edi_default_user_preferences().filters;
    normalized == defaults
}

fn edi_load_user_preferences(scope: &str) -> EdiUserPreferences {
    let mut preferences = browser_local_storage()
        .and_then(|storage| {
            storage
                .get_item(&edi_preferences_storage_key(scope))
                .ok()
                .flatten()
        })
        .and_then(|value| serde_json::from_str::<EdiUserPreferences>(&value).ok())
        .map(normalize_edi_user_preferences)
        .unwrap_or_else(edi_default_user_preferences);

    if preferences.custom_saved_views.is_empty() {
        preferences.custom_saved_views = edi_load_custom_saved_views(scope);
    }
    preferences.selected_view = edi_load_selected_view(scope);
    preferences.sort = edi_load_sort_preference(scope);
    preferences
}

fn edi_store_user_preferences(scope: &str, mutate: impl FnOnce(&mut EdiUserPreferences)) {
    let mut preferences = edi_load_user_preferences(scope);
    mutate(&mut preferences);
    let preferences = normalize_edi_user_preferences(preferences);
    if let Some(storage) = browser_local_storage() {
        if let Ok(payload) = serde_json::to_string(&preferences) {
            let _ = storage.set_item(&edi_preferences_storage_key(scope), &payload);
        }
    }
}

fn edi_save_hidden_columns_preference(scope: &str, columns: &[String]) {
    let columns = normalize_edi_hidden_columns(columns);
    edi_store_user_preferences(scope, |preferences| {
        preferences.hidden_columns = columns;
    });
}

fn edi_save_density_preference(scope: &str, density: &str) {
    let density = normalize_edi_density(density);
    edi_store_user_preferences(scope, |preferences| {
        preferences.density = density;
    });
}

fn edi_save_filters_preference(scope: &str, filters: &EdiCommandFilters) {
    let mut filters = filters.clone();
    filters.sort = normalize_edi_sort_token(&filters.sort);
    edi_store_user_preferences(scope, |preferences| {
        preferences.filters = filters.clone();
        preferences.sort = filters.sort.clone();
    });
}

fn edi_save_inspector_width_preference(scope: &str, width: &str) {
    let width = normalize_edi_inspector_width(width);
    edi_store_user_preferences(scope, |preferences| {
        preferences.inspector_width = width;
    });
}

fn edi_reset_user_preferences(scope: &str) {
    if let Some(storage) = browser_local_storage() {
        let _ = storage.remove_item(&edi_preferences_storage_key(scope));
        let _ = storage.remove_item(&edi_saved_views_storage_key(scope));
        let _ = storage.remove_item(&edi_selected_view_storage_key(scope));
        let _ = storage.remove_item(&edi_sort_storage_key(scope));
    }
}

fn edi_toggle_hidden_column(current: &[String], column_id: &str) -> Vec<String> {
    let mut next = normalize_edi_hidden_columns(current);
    if next.iter().any(|column| column == column_id) {
        next.retain(|column| column != column_id);
    } else {
        next.push(column_id.to_string());
    }
    normalize_edi_hidden_columns(&next)
}

fn edi_load_custom_saved_views(scope: &str) -> Vec<EdiSavedView> {
    let Some(storage) = browser_local_storage() else {
        return Vec::new();
    };
    storage
        .get_item(&edi_saved_views_storage_key(scope))
        .ok()
        .flatten()
        .and_then(|value| serde_json::from_str::<Vec<EdiSavedView>>(&value).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|view| {
            view.custom && !view.label.trim().is_empty() && !view.filter.trim().is_empty()
        })
        .collect()
}

fn edi_save_custom_saved_views(scope: &str, views: &[EdiSavedView]) {
    if let Some(storage) = browser_local_storage() {
        if let Ok(payload) = serde_json::to_string(views) {
            let _ = storage.set_item(&edi_saved_views_storage_key(scope), &payload);
        }
    }
    let views = views.to_vec();
    edi_store_user_preferences(scope, |preferences| {
        preferences.custom_saved_views = views;
    });
}

fn edi_load_selected_view(scope: &str) -> String {
    let Some(storage) = browser_local_storage() else {
        return "new_tenders".to_string();
    };
    storage
        .get_item(&edi_selected_view_storage_key(scope))
        .ok()
        .flatten()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "new_tenders".to_string())
}

fn edi_save_selected_view(scope: &str, view_id: &str) {
    if let Some(storage) = browser_local_storage() {
        let _ = storage.set_item(&edi_selected_view_storage_key(scope), view_id);
    }
    let view_id = if view_id.trim().is_empty() {
        "new_tenders"
    } else {
        view_id.trim()
    }
    .to_string();
    edi_store_user_preferences(scope, |preferences| {
        preferences.selected_view = view_id;
    });
}

fn browser_local_storage() -> Option<web_sys::Storage> {
    web_sys::window().and_then(|window| window.local_storage().ok().flatten())
}

#[cfg(test)]
fn edi_apply_saved_view(rows: &[EdiTenderRow], view_id: &str) -> Vec<EdiTenderRow> {
    edi_apply_saved_view_with_custom(rows, view_id, &[])
}

fn edi_apply_saved_view_with_custom(
    rows: &[EdiTenderRow],
    view_id: &str,
    custom_views: &[EdiSavedView],
) -> Vec<EdiTenderRow> {
    let filter = edi_all_saved_views(custom_views)
        .into_iter()
        .find(|view| view.id == view_id)
        .map(|view| view.filter)
        .unwrap_or_else(|| view_id.to_string());

    rows.iter()
        .filter(|row| edi_row_matches_saved_filter(row, &filter))
        .cloned()
        .collect()
}

fn edi_tender_tab_filter(tab: &str) -> Option<&'static str> {
    match tab {
        "Incoming" => Some("new_tenders"),
        "Pending Review" => Some("pending_review"),
        "Accepted" => Some("accepted"),
        "Rejected" => Some("rejected"),
        "Response Issues" => Some("failed_responses"),
        _ => None,
    }
}

fn edi_apply_tender_tab(tab: &str, selected_view: &mut String) -> bool {
    let Some(filter) = edi_tender_tab_filter(tab) else {
        return false;
    };
    selected_view.clear();
    selected_view.push_str(filter);
    true
}

fn edi_row_matches_saved_filter(row: &EdiTenderRow, filter: &str) -> bool {
    match filter {
        "new_tenders" => edi_text_has_any(&row.status, &["received", "new"]),
        "pending_review" => edi_text_has_any(&row.status, &["pending", "review", "hold"]),
        "auto_accept" => {
            edi_auto_accept_base_eligible(row)
                && !edi_auto_accept_has_blockers(row)
                && edi_text_has_any(&row.status, &["received", "new"])
        }
        "needs_pricing" => edi_text_has_any(&row.pricing, &["needs", "required", "review"]),
        "needs_capacity" => edi_text_has_any(&row.capacity, &["needs", "required", "review"]),
        "rejected" => edi_text_has_any(&row.status, &["rejected"]),
        "accepted" => edi_text_has_any(&row.status, &["accepted"]),
        "expiring_soon" => edi_text_has_any(&row.time_remaining, &["m", "h"]),
        "failed_responses" => edi_text_has_any(&row.edi_api, &["failed", "error", "rejected"]),
        "ack_issues" => edi_partner_acknowledgment_issue(row),
        "duplicate_conflict" => !edi_text_has_any(&row.conflict, &["clear", "none", "-"]),
        _ => true,
    }
}

fn edi_auto_accept_base_eligible(row: &EdiTenderRow) -> bool {
    edi_text_has_any(&row.status, &["received", "new", "auto accept"])
        && edi_text_has_any(&row.pricing, &["ready", "approved"])
        && edi_text_has_any(&row.capacity, &["ready", "available", "approved"])
        && edi_text_has_any(&row.conflict, &["clear", "none"])
        && !edi_text_has_any(&row.edi_api, &["failed", "error", "rejected"])
}

fn edi_auto_accept_has_blockers(row: &EdiTenderRow) -> bool {
    !row.auto_accept_blockers.is_empty()
        || row.auto_accept_rules.iter().any(|rule| rule.blocking)
        || edi_text_has_any(&row.auto_accept_execution_state, &["blocked", "failed"])
}

fn edi_text_has_any(value: &str, needles: &[&str]) -> bool {
    let normalized = value.to_ascii_lowercase();
    needles.iter().any(|needle| normalized.contains(needle))
}

#[cfg(test)]
fn edi_tender_lifecycle_state_tokens() -> Vec<&'static str> {
    vec![
        "received",
        "parsed",
        "validation_failed",
        "pending_review",
        "pricing_required",
        "capacity_required",
        "auto_accept_eligible",
        "accepted",
        "rejected",
        "response_sent",
        "response_failed",
        "acknowledged",
        "canceled",
        "updated",
        "duplicate",
        "closed",
    ]
}

fn edi_tender_lifecycle_token(value: &str) -> Option<&'static str> {
    let normalized = normalize_edi_field_token(value);
    match normalized.as_str() {
        "received" | "new" => Some("received"),
        "parsed" => Some("parsed"),
        "validation_failed" | "validation_failure" | "invalid" => Some("validation_failed"),
        "pending_review" | "pending" | "review" => Some("pending_review"),
        "pricing_required" | "needs_pricing" | "pricing_review" => Some("pricing_required"),
        "capacity_required" | "needs_capacity" | "capacity_review" => Some("capacity_required"),
        "auto_accept_eligible" | "auto_accept" => Some("auto_accept_eligible"),
        "accepted" => Some("accepted"),
        "rejected" => Some("rejected"),
        "response_sent" | "sent" => Some("response_sent"),
        "response_failed" | "failed_response" => Some("response_failed"),
        "acknowledged" | "acknowledged_by_partner" => Some("acknowledged"),
        "canceled" | "cancelled" => Some("canceled"),
        "updated" | "revised" => Some("updated"),
        "duplicate" => Some("duplicate"),
        "closed" => Some("closed"),
        _ => None,
    }
}

fn edi_tender_lifecycle_transition_allowed(current: &str, next: &str) -> bool {
    let Some(current) = edi_tender_lifecycle_token(current) else {
        return false;
    };
    let Some(next) = edi_tender_lifecycle_token(next) else {
        return false;
    };

    match current {
        "received" => matches!(
            next,
            "parsed"
                | "validation_failed"
                | "pending_review"
                | "accepted"
                | "rejected"
                | "duplicate"
                | "canceled"
        ),
        "parsed" => matches!(
            next,
            "pending_review"
                | "pricing_required"
                | "capacity_required"
                | "auto_accept_eligible"
                | "validation_failed"
                | "duplicate"
                | "updated"
                | "canceled"
        ),
        "validation_failed" => matches!(next, "pending_review" | "updated" | "rejected" | "closed"),
        "pending_review" => matches!(
            next,
            "validation_failed"
                | "pricing_required"
                | "capacity_required"
                | "auto_accept_eligible"
                | "accepted"
                | "rejected"
                | "duplicate"
                | "updated"
                | "canceled"
                | "closed"
        ),
        "pricing_required" => matches!(
            next,
            "pending_review" | "accepted" | "rejected" | "updated" | "closed"
        ),
        "capacity_required" => matches!(
            next,
            "pending_review" | "accepted" | "rejected" | "updated" | "closed"
        ),
        "auto_accept_eligible" => {
            matches!(next, "accepted" | "pending_review" | "rejected" | "updated")
        }
        "accepted" => matches!(
            next,
            "response_sent" | "response_failed" | "updated" | "canceled" | "closed"
        ),
        "rejected" => matches!(
            next,
            "response_sent" | "response_failed" | "updated" | "closed"
        ),
        "response_sent" => matches!(
            next,
            "acknowledged" | "response_failed" | "updated" | "closed"
        ),
        "response_failed" => matches!(next, "response_sent" | "rejected" | "updated" | "closed"),
        "acknowledged" => matches!(next, "updated" | "closed"),
        "canceled" => matches!(next, "closed"),
        "updated" => matches!(
            next,
            "pending_review" | "accepted" | "rejected" | "response_sent" | "canceled" | "closed"
        ),
        "duplicate" => matches!(next, "pending_review" | "closed"),
        "closed" => false,
        _ => false,
    }
}

fn edi_tender_legal_next_action_labels(status: &str) -> Vec<&'static str> {
    let Some(current) = edi_tender_lifecycle_token(status) else {
        return Vec::new();
    };

    match current {
        "received" => vec![
            "Parse",
            "Fail Validation",
            "Review",
            "Accept",
            "Reject",
            "Mark Duplicate",
            "Cancel",
        ],
        "parsed" => vec![
            "Review",
            "Price Review",
            "Capacity Review",
            "Auto Accept",
            "Fail Validation",
            "Mark Duplicate",
            "Update",
            "Cancel",
        ],
        "validation_failed" => vec!["Review", "Update", "Reject", "Close"],
        "pending_review" => vec![
            "Validate",
            "Price Review",
            "Capacity Review",
            "Accept",
            "Reject",
            "Mark Duplicate",
            "Close",
        ],
        "pricing_required" => vec!["Review", "Accept", "Reject", "Update", "Close"],
        "capacity_required" => vec!["Review", "Accept", "Reject", "Update", "Close"],
        "auto_accept_eligible" => vec!["Accept", "Review", "Reject", "Update"],
        "accepted" => vec!["Respond", "Close"],
        "rejected" => vec!["Respond", "Close"],
        "response_sent" => vec!["Acknowledge", "Retry Response", "Close"],
        "response_failed" => vec!["Retry Response", "Reject", "Close"],
        "acknowledged" => vec!["Close"],
        "canceled" => vec!["Close"],
        "updated" => vec!["Review", "Accept", "Reject", "Respond", "Cancel", "Close"],
        "duplicate" => vec!["Review", "Close"],
        "closed" => Vec::new(),
        _ => Vec::new(),
    }
}

fn edi_tender_action_row_is_lifecycle_legal(row: &EdiInspectorRow, status: &str) -> bool {
    if row.action.is_none() {
        return true;
    }

    match row.label.as_str() {
        "Accept" => edi_tender_lifecycle_transition_allowed(status, "accepted"),
        "Reject" => edi_tender_lifecycle_transition_allowed(status, "rejected"),
        _ => true,
    }
}

#[cfg(test)]
fn edi_command_bar_controls() -> &'static [EdiCommandControl] {
    EDI_COMMAND_CONTROLS
}

fn edi_command_permissions(permissions: &[String]) -> EdiCommandPermissions {
    EdiCommandPermissions {
        can_export: edi_has_permission(permissions, "loads.tenders.export")
            || edi_has_permission(permissions, "loads.export")
            || edi_has_permission(permissions, "search.export"),
        can_bulk_review: edi_has_permission(permissions, "loads.tenders.read")
            || edi_has_permission(permissions, "loads.update")
            || edi_has_permission(permissions, "search.admin"),
        can_create_task: edi_can_create_tender_task(permissions),
    }
}

fn edi_command_route(filters: &EdiCommandFilters) -> String {
    let pairs = [
        ("q", filters.query.as_str()),
        ("status", filters.status.as_str()),
        ("customer", filters.customer.as_str()),
        ("partner", filters.partner.as_str()),
        ("owner", filters.owner.as_str()),
        ("date_range", filters.date_range.as_str()),
        ("deadline", filters.deadline.as_str()),
        ("pickup_window", filters.pickup_window.as_str()),
        ("delivery_window", filters.delivery_window.as_str()),
        ("updated", filters.updated.as_str()),
        ("lane", filters.lane.as_str()),
        ("mode", filters.mode.as_str()),
        ("equipment", filters.equipment.as_str()),
        ("commodity", filters.commodity.as_str()),
        ("pricing_state", filters.pricing_state.as_str()),
        ("capacity_state", filters.capacity_state.as_str()),
        ("duplicate_state", filters.duplicate_state.as_str()),
        ("validation_state", filters.validation_state.as_str()),
        ("edi_api_state", filters.edi_api_state.as_str()),
        ("exception", filters.exception.as_str()),
        ("archive_scope", filters.archive_scope.as_str()),
        ("sort", filters.sort.as_str()),
        ("limit", filters.limit.as_str()),
        ("cursor", filters.cursor.as_str()),
    ];
    let query = pairs
        .into_iter()
        .filter(|(_, value)| !value.trim().is_empty())
        .map(|(key, value)| {
            format!(
                "{}={}",
                urlencoding::encode(key),
                urlencoding::encode(value.trim())
            )
        })
        .collect::<Vec<_>>()
        .join("&");

    if query.is_empty() {
        "/edi".to_string()
    } else {
        format!("/edi?{query}")
    }
}

fn edi_tender_data_route(filters: &EdiCommandFilters) -> String {
    let limit = normalize_edi_page_limit(&filters.limit).to_string();
    let cursor = normalize_edi_page_cursor(&filters.cursor).to_string();
    let sort = normalize_edi_sort_token(&filters.sort);
    let archive_scope = normalize_edi_archive_scope(&filters.archive_scope);
    format!(
        "{EDI_TENDER_TABLE_ROUTE}?sort={sort}&limit={limit}&cursor={cursor}&archive_scope={archive_scope}"
    )
}

fn edi_tender_export_action(
    filters: &EdiCommandFilters,
    permissions: &[String],
    row_count: usize,
) -> EdiTenderExportAction {
    let disabled_reason = if !edi_command_permissions(permissions).can_export {
        Some("Export requires permission")
    } else if row_count == 0 {
        Some("No tender rows to export")
    } else {
        None
    };

    EdiTenderExportAction {
        route: edi_tender_export_url(filters),
        disabled_reason,
        columns: edi_tender_export_columns(permissions),
        redacted_fields: edi_tender_export_redacted_fields(),
        audit_required: true,
    }
}

fn edi_tender_export_url(filters: &EdiCommandFilters) -> String {
    let mut params = edi_tender_filter_params(filters);
    push_edi_param(
        &mut params,
        "sort",
        &normalize_edi_sort_token(&filters.sort),
    );
    format!("{EDI_TENDER_EXPORT_ROUTE}?{}", params.join("&"))
}

fn edi_tender_bulk_action(
    action: &str,
    tender_ids: &[String],
    permissions: &[String],
    confirmed: bool,
) -> EdiTenderBulkAction {
    let action = edi_tender_bulk_action_token(action).unwrap_or("invalid");
    let submitted_count = tender_ids.iter().filter(|id| !id.trim().is_empty()).count();
    let tender_ids = edi_unique_tender_ids(tender_ids);
    let duplicate_count = submitted_count.saturating_sub(tender_ids.len());
    let disabled_reason = if action == "invalid" {
        Some("Invalid bulk action")
    } else if tender_ids.is_empty() {
        Some("No tender selected")
    } else if submitted_count > 100 {
        Some("Too many tenders")
    } else if !edi_command_permissions(permissions).can_bulk_review {
        Some("Bulk review requires permission")
    } else if !edi_can_apply_tender_bulk_action(permissions, action) {
        Some("Bulk action requires permission")
    } else {
        None
    };
    let id_token = tender_ids
        .iter()
        .map(|id| edi_idempotency_token(id))
        .collect::<Vec<_>>()
        .join("-");
    let mode = if confirmed { "confirmed" } else { "preview" };

    EdiTenderBulkAction {
        action,
        method: "POST",
        route: EDI_TENDER_BULK_ROUTE,
        csrf_header: EDI_TENDER_CSRF_HEADER,
        idempotency_header: EDI_TENDER_IDEMPOTENCY_HEADER,
        idempotency_key: format!("edi-tender:bulk:{action}:{id_token}:{mode}"),
        confirmed,
        tender_ids,
        duplicate_count,
        disabled_reason,
        audit_preview: "customer_tender_bulk_preview",
        audit_confirmed: "customer_tender_bulk_confirmed",
    }
}

fn edi_tender_bulk_action_token(action: &str) -> Option<&'static str> {
    match action
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "accept" | "bulk_accept" => Some("accept"),
        "reject" | "bulk_reject" => Some("reject"),
        "assign" | "assign_owner" | "owner" => Some("assign_owner"),
        "reprocess" | "reprocess_request" | "request_reprocess" => Some("reprocess_request"),
        "archive" => Some("archive"),
        "export" => Some("export"),
        "create_task" | "task" => Some("create_task"),
        "retry" | "retry_outbound" | "retry_response" => Some("retry_outbound"),
        "mark_reviewed" | "reviewed" => Some("mark_reviewed"),
        _ => None,
    }
}

fn edi_unique_tender_ids(tender_ids: &[String]) -> Vec<String> {
    tender_ids.iter().fold(Vec::new(), |mut ids, tender_id| {
        let tender_id = tender_id.trim();
        if !tender_id.is_empty() && !ids.iter().any(|id| id == tender_id) {
            ids.push(tender_id.to_string());
        }
        ids
    })
}

fn edi_can_apply_tender_bulk_action(permissions: &[String], action: &str) -> bool {
    match action {
        "accept" => edi_can_accept_tender(permissions),
        "reject" => edi_can_reject_tender(permissions),
        "assign_owner" => edi_can_assign_tender_owner(permissions),
        "reprocess_request" | "archive" => {
            edi_has_permission(permissions, "loads.tenders.admin")
                || edi_has_permission(permissions, "loads.admin")
                || edi_has_permission(permissions, "search.admin")
        }
        "export" => edi_command_permissions(permissions).can_export,
        "create_task" => edi_can_create_tender_task(permissions),
        "retry_outbound" => edi_can_retry_failed_response(permissions),
        "mark_reviewed" => {
            edi_has_permission(permissions, "loads.tenders.validation_correction")
                || edi_has_permission(permissions, "loads.update")
                || edi_has_permission(permissions, "loads.tenders.admin")
        }
        _ => false,
    }
}

fn edi_tender_filter_params(filters: &EdiCommandFilters) -> Vec<String> {
    let pairs = [
        ("q", filters.query.as_str()),
        ("status", filters.status.as_str()),
        ("customer", filters.customer.as_str()),
        ("partner", filters.partner.as_str()),
        ("owner", filters.owner.as_str()),
        ("date_range", filters.date_range.as_str()),
        ("deadline", filters.deadline.as_str()),
        ("pickup_window", filters.pickup_window.as_str()),
        ("delivery_window", filters.delivery_window.as_str()),
        ("updated", filters.updated.as_str()),
        ("lane", filters.lane.as_str()),
        ("mode", filters.mode.as_str()),
        ("equipment", filters.equipment.as_str()),
        ("commodity", filters.commodity.as_str()),
        ("pricing_state", filters.pricing_state.as_str()),
        ("capacity_state", filters.capacity_state.as_str()),
        ("duplicate_state", filters.duplicate_state.as_str()),
        ("validation_state", filters.validation_state.as_str()),
        ("edi_api_state", filters.edi_api_state.as_str()),
        ("exception", filters.exception.as_str()),
        ("archive_scope", filters.archive_scope.as_str()),
    ];
    let mut params = Vec::new();
    for (key, value) in pairs {
        push_edi_param(&mut params, key, value);
    }
    params
}

fn push_edi_param(params: &mut Vec<String>, key: &str, value: &str) {
    let value = value.trim();
    if value.is_empty() {
        return;
    }
    params.push(format!(
        "{}={}",
        urlencoding::encode(key),
        urlencoding::encode(value)
    ));
}

fn edi_tender_export_columns(permissions: &[String]) -> Vec<&'static str> {
    let mut columns = vec![
        "tender_id",
        "customer",
        "partner",
        "status",
        "response_deadline",
        "time_remaining",
        "origin",
        "destination",
        "equipment",
        "pricing",
        "capacity",
        "edi_api",
        "owner",
        "updated",
    ];
    if edi_can_view_financials(permissions) {
        columns.push("rate");
    }
    if edi_has_permission(permissions, "loads.tenders.margin") {
        columns.push("margin");
    }
    columns
}

fn edi_tender_export_redacted_fields() -> Vec<&'static str> {
    vec![
        "raw_payload",
        "payload",
        "partner_contact",
        "contact_email",
        "contact_phone",
        "rate_details",
        "margin_details",
        "financial_details",
    ]
}

fn normalize_edi_page_limit(value: &str) -> usize {
    value
        .parse::<usize>()
        .unwrap_or(EDI_DEFAULT_PAGE_LIMIT)
        .clamp(1, 100)
}

fn normalize_edi_page_cursor(value: &str) -> usize {
    value.parse::<usize>().unwrap_or(0).min(5000)
}

fn edi_page_number(cursor: usize, limit: usize) -> usize {
    let limit = limit.max(1);
    cursor / limit + 1
}

fn edi_page_label(cursor: usize, limit: usize) -> String {
    format!("Page {}", edi_page_number(cursor, limit))
}

fn normalize_edi_archive_scope(value: &str) -> &'static str {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "archived" | "archive" | "closed" => "archived",
        "all" => "all",
        _ => "active",
    }
}

fn edi_next_page_filters(
    filters: &EdiCommandFilters,
    next_cursor: Option<usize>,
) -> EdiCommandFilters {
    let mut next = filters.clone();
    if let Some(cursor) = next_cursor {
        next.cursor = normalize_edi_page_cursor(&cursor.to_string()).to_string();
    }
    next
}

fn edi_previous_page_filters(filters: &EdiCommandFilters) -> EdiCommandFilters {
    let mut previous = filters.clone();
    let limit = normalize_edi_page_limit(&filters.limit);
    let cursor = normalize_edi_page_cursor(&filters.cursor);
    previous.cursor = cursor.saturating_sub(limit).to_string();
    previous
}

fn set_edi_page_limit(mut filters: EdiCommandFilters, limit: &str) -> EdiCommandFilters {
    filters.limit = normalize_edi_page_limit(limit).to_string();
    filters.cursor.clear();
    filters
}

fn edi_preserved_selected_tender(selected_id: &str, rows: &[EdiTenderRow]) -> Option<String> {
    let selected_id = selected_id.trim();
    if selected_id.is_empty() {
        return None;
    }
    rows.iter()
        .any(|row| row.tender_id == selected_id)
        .then(|| selected_id.to_string())
}

fn edi_tender_action_expected_updated_at(row: &EdiTenderRow) -> String {
    let updated = row.updated.trim();
    if updated.is_empty() || updated == "-" {
        String::new()
    } else {
        updated.to_string()
    }
}

fn edi_tender_conflict_message(error: &str) -> &'static str {
    match error.trim() {
        "customer_tender_updated_by_another_user"
        | "customer_tender_version_conflict"
        | "customer_tender_concurrency_required" => "Updated by another user. Refresh.",
        _ => "Action failed.",
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EdiSelectionDirection {
    Previous,
    Next,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EdiKeyboardAction {
    Move(EdiSelectionDirection),
    OpenInspector,
    CloseInspector,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct EdiInspectorAction {
    enabled: bool,
    route: String,
    idempotency_key: String,
    tender_id: String,
    deadline_token: String,
    expected_updated_at: String,
    requires_reason: bool,
    requires_change_request: bool,
    requires_hold: bool,
    requires_owner_assignment: bool,
    requires_pricing_review: bool,
    requires_capacity_review: bool,
    requires_create_load: bool,
    requires_link_existing_load: bool,
    link_load_id: String,
    requires_mark_duplicate: bool,
    duplicate_target_id: String,
    duplicate_reason: String,
    requires_validation_resolution: bool,
    validation_issue_code: String,
    validation_field: String,
    validation_reason: String,
    requires_response_retry: bool,
    requires_task_creation: bool,
    task_title: String,
    task_condition: String,
    requires_internal_note_create: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiInspectorRow {
    label: String,
    value: String,
    href: Option<String>,
    action: Option<EdiInspectorAction>,
}

impl EdiInspectorRow {
    fn text(label: &'static str, value: &str) -> Self {
        Self {
            label: label.to_string(),
            value: value.to_string(),
            href: None,
            action: None,
        }
    }

    fn link(label: &'static str, value: &str, href: &str) -> Self {
        Self {
            label: label.to_string(),
            value: value.to_string(),
            href: Some(href.to_string()),
            action: None,
        }
    }

    fn action(label: &'static str, value: &str, action: EdiInspectorAction) -> Self {
        Self {
            label: label.to_string(),
            value: value.to_string(),
            href: None,
            action: Some(action),
        }
    }

    fn from_tuple((label, value): (&'static str, String)) -> Self {
        Self {
            label: label.to_string(),
            value,
            href: None,
            action: None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EdiInspectorSection {
    title: &'static str,
    rows: Vec<EdiInspectorRow>,
}

fn edi_keyboard_navigation_action(
    key: &str,
    editing_target: bool,
    has_selection: bool,
) -> Option<EdiKeyboardAction> {
    if editing_target {
        return None;
    }

    match key {
        "ArrowDown" => Some(EdiKeyboardAction::Move(EdiSelectionDirection::Next)),
        "ArrowUp" => Some(EdiKeyboardAction::Move(EdiSelectionDirection::Previous)),
        "Enter" if has_selection => Some(EdiKeyboardAction::OpenInspector),
        "Escape" => Some(EdiKeyboardAction::CloseInspector),
        _ => None,
    }
}

fn edi_should_ignore_keyboard_event(event: &web_sys::KeyboardEvent) -> bool {
    let Some(target) = event.target() else {
        return false;
    };

    if target.dyn_ref::<web_sys::HtmlInputElement>().is_some()
        || target.dyn_ref::<web_sys::HtmlTextAreaElement>().is_some()
        || target.dyn_ref::<web_sys::HtmlSelectElement>().is_some()
    {
        return true;
    }

    target
        .dyn_ref::<web_sys::Element>()
        .and_then(|element| {
            element
                .closest("[contenteditable=\"true\"], [contenteditable=\"\"]")
                .ok()
                .flatten()
        })
        .is_some()
}

fn edi_tender_inspector_sections(
    row: &EdiTenderRow,
    permissions: &[String],
) -> Vec<EdiInspectorSection> {
    vec![
        EdiInspectorSection {
            title: "Customer / Partner",
            rows: edi_customer_partner_rows(row, permissions),
        },
        EdiInspectorSection {
            title: "Route / Stops",
            rows: edi_route_stop_rows(row),
        },
        EdiInspectorSection {
            title: "Response SLA",
            rows: edi_response_sla_rows(row, permissions),
        },
        EdiInspectorSection {
            title: "Pricing / Revenue",
            rows: edi_pricing_revenue_rows(row, permissions),
        },
        EdiInspectorSection {
            title: "Capacity Check",
            rows: edi_capacity_check_rows(row, permissions),
        },
        EdiInspectorSection {
            title: "Duplicate / Conflict",
            rows: edi_duplicate_conflict_rows(row, permissions),
        },
        EdiInspectorSection {
            title: "Payload",
            rows: edi_payload_rows(row, permissions),
        },
        EdiInspectorSection {
            title: "Legal Hold",
            rows: edi_tender_legal_audit_hold_rows(row, permissions),
        },
        EdiInspectorSection {
            title: "Validation",
            rows: edi_validation_error_rows(row, permissions),
        },
        EdiInspectorSection {
            title: "Response History",
            rows: edi_response_history_rows(row, permissions),
        },
        EdiInspectorSection {
            title: "Audit Trail",
            rows: edi_audit_trail_rows(row),
        },
        EdiInspectorSection {
            title: "Actions",
            rows: edi_tender_action_rows(row, permissions),
        },
        EdiInspectorSection {
            title: "Tender Summary",
            rows: edi_inspector_text_rows(edi_tender_summary_rows(row, permissions)),
        },
        EdiInspectorSection {
            title: "Shipment Requirements",
            rows: edi_shipment_requirement_rows(row, permissions),
        },
        EdiInspectorSection {
            title: "Tender Versions",
            rows: edi_tender_revision_rows(row, permissions),
        },
        EdiInspectorSection {
            title: "Cancellation",
            rows: edi_tender_cancellation_rows(row, permissions),
        },
        EdiInspectorSection {
            title: "Related Load",
            rows: edi_related_load_rows(row, permissions),
        },
        EdiInspectorSection {
            title: "Partner Ack",
            rows: edi_partner_acknowledgment_rows(row, permissions),
        },
        EdiInspectorSection {
            title: "Internal Notes",
            rows: edi_internal_note_rows(row, permissions),
        },
        EdiInspectorSection {
            title: "Audit Trail",
            rows: edi_audit_trail_rows(row),
        },
        EdiInspectorSection {
            title: "Degradation",
            rows: edi_tender_degradation_rows(row),
        },
    ]
}

fn edi_inspector_text_rows(rows: Vec<(&'static str, String)>) -> Vec<EdiInspectorRow> {
    rows.into_iter().map(EdiInspectorRow::from_tuple).collect()
}

fn edi_tender_feature_degradation_policy(row: &EdiTenderRow) -> Vec<EdiTenderFeatureDegradation> {
    let _policy = EDI_TENDER_DEGRADATION_POLICY;
    let mut states = Vec::new();

    if edi_dependency_unavailable(&row.partner_connection_state)
        || edi_dependency_unavailable(&row.partner_health_alert_state)
        || row.partner_health_route.trim().is_empty()
        || row.partner_health_route.trim() == "-"
    {
        states.push(EdiTenderFeatureDegradation {
            dependency: "Partner health",
            machine_state: "partner_health_unavailable",
            operator_state: "Partner health unavailable",
            unavailable_section: "Customer / Partner",
            retry_label: "Retry partner health",
            unaffected_workflows: vec![
                "tender list",
                "tender detail",
                "pricing review",
                "capacity review",
                "task creation",
                "export",
            ],
            disabled_workflows: vec!["partner health drilldown"],
        });
    }

    if edi_dependency_unavailable(&row.pricing)
        || (row.rate.trim() == "-"
            && row.expected_revenue.trim() == "-"
            && row.margin.trim() == "-")
    {
        states.push(EdiTenderFeatureDegradation {
            dependency: "Pricing data",
            machine_state: "pricing_data_unavailable",
            operator_state: "Pricing unavailable",
            unavailable_section: "Pricing",
            retry_label: "Retry pricing",
            unaffected_workflows: vec![
                "tender list",
                "tender detail",
                "partner health",
                "capacity review",
                "response retry",
                "task creation",
            ],
            disabled_workflows: vec!["accept", "auto accept", "pricing-dependent export fields"],
        });
    }

    if edi_dependency_unavailable(&row.capacity)
        || (row.lane_capacity.trim() == "-"
            && row.carrier_availability.trim() == "-"
            && row.equipment_availability.trim() == "-")
    {
        states.push(EdiTenderFeatureDegradation {
            dependency: "Capacity data",
            machine_state: "capacity_data_unavailable",
            operator_state: "Capacity unavailable",
            unavailable_section: "Capacity",
            retry_label: "Retry capacity",
            unaffected_workflows: vec![
                "tender list",
                "tender detail",
                "partner health",
                "pricing review",
                "response retry",
                "task creation",
            ],
            disabled_workflows: vec!["accept", "auto accept", "capacity-dependent assignment"],
        });
    }

    if edi_dependency_unavailable(&row.response_retry_state)
        || edi_dependency_unavailable(&row.edi_api)
        || (edi_failed_response_retry_state_valid(&row.edi_api)
            && (row.response_retry_route.trim().is_empty()
                || row.response_retry_route.trim() == "-"))
    {
        states.push(EdiTenderFeatureDegradation {
            dependency: "Response delivery",
            machine_state: "response_delivery_unavailable",
            operator_state: "Response delivery unavailable",
            unavailable_section: "Actions",
            retry_label: "Retry response delivery",
            unaffected_workflows: vec![
                "tender list",
                "tender detail",
                "partner health",
                "pricing review",
                "capacity review",
                "task creation",
            ],
            disabled_workflows: vec!["response retry", "auto response"],
        });
    }

    states
}

fn edi_dependency_unavailable(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    value.contains("unavailable")
        || value.contains("offline")
        || value.contains("timeout")
        || value.contains("degraded")
        || value.contains("not available")
}

fn edi_tender_degradation_rows(row: &EdiTenderRow) -> Vec<EdiInspectorRow> {
    let states = edi_tender_feature_degradation_policy(row);
    if states.is_empty() {
        return vec![EdiInspectorRow::text("State", "Normal")];
    }

    states
        .into_iter()
        .flat_map(|state| {
            vec![
                EdiInspectorRow::text(state.dependency, state.operator_state),
                EdiInspectorRow::text("Machine State", state.machine_state),
                EdiInspectorRow::text("Section", state.unavailable_section),
                EdiInspectorRow::text("Retry", state.retry_label),
                EdiInspectorRow::text("Unaffected", &state.unaffected_workflows.join(", ")),
                EdiInspectorRow::text("Disabled", &state.disabled_workflows.join(", ")),
            ]
        })
        .collect()
}

fn edi_pricing_revenue_rows(row: &EdiTenderRow, permissions: &[String]) -> Vec<EdiInspectorRow> {
    let can_view_financials = edi_can_view_financials(permissions);
    let financial_value = |value: &str| {
        if can_view_financials {
            display_summary_value(value)
        } else {
            "Restricted".to_string()
        }
    };

    let mut rows = vec![
        EdiInspectorRow::text("Rate", &financial_value(&row.rate)),
        EdiInspectorRow::text("Revenue", &financial_value(&row.expected_revenue)),
        EdiInspectorRow::text("Fuel", &financial_value(&row.fuel_surcharge)),
        EdiInspectorRow::text("Access", &financial_value(&row.accessorial_total)),
        EdiInspectorRow::text("Margin", &financial_value(&row.margin)),
        EdiInspectorRow::text("Pricing", &required_summary_value(&row.pricing)),
        EdiInspectorRow::text("Notes", &financial_value(&row.pricing_notes)),
    ];

    rows.push(edi_pricing_review_route_row(row, permissions));

    rows.push(EdiInspectorRow::text(
        "Pricing Audit",
        &display_summary_value(&row.pricing_audit_state),
    ));

    if row.pricing_rules.is_empty() {
        rows.push(EdiInspectorRow::text("Pricing Rule", "Missing"));
    } else {
        rows.extend(row.pricing_rules.iter().map(edi_pricing_rule_row));
    }

    rows
}

fn edi_can_request_pricing_review(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.pricing_review")
        || edi_has_permission(permissions, "loads.update")
        || edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
        || edi_can_accept_tender(permissions)
}

fn edi_pricing_review_route_row(row: &EdiTenderRow, permissions: &[String]) -> EdiInspectorRow {
    if row.pricing_review_route.trim().is_empty() || row.pricing_review_route.trim() == "-" {
        EdiInspectorRow::text("Review", "Missing")
    } else if edi_can_request_pricing_review(permissions)
        || row.pricing_review_route.starts_with("/edi?")
    {
        EdiInspectorRow::link("Review", "Open", &row.pricing_review_route)
    } else {
        EdiInspectorRow::text("Review", "Restricted")
    }
}

fn edi_response_sla_rows(row: &EdiTenderRow, permissions: &[String]) -> Vec<EdiInspectorRow> {
    let mut rows = vec![
        EdiInspectorRow::text("Deadline", &required_summary_value(&row.response_deadline)),
        EdiInspectorRow::text("Time Left", &required_summary_value(&row.time_remaining)),
        EdiInspectorRow::text(
            "Deadline Source",
            &display_summary_value(&row.response_deadline_source),
        ),
        EdiInspectorRow::text(
            "Deadline TZ",
            &display_summary_value(&row.response_deadline_timezone),
        ),
        EdiInspectorRow::text(
            "Business Window",
            &display_summary_value(&row.response_deadline_business_window),
        ),
        EdiInspectorRow::text(
            "After Hours",
            &display_summary_value(&row.response_deadline_after_hours_rule),
        ),
        EdiInspectorRow::text(
            "Calendar State",
            &display_summary_value(&row.response_deadline_calendar_state),
        ),
        EdiInspectorRow::text(
            "Holiday",
            &display_summary_value(&row.response_deadline_holiday_name),
        ),
        EdiInspectorRow::text(
            "SLA State",
            &required_summary_value(&row.response_sla_state),
        ),
        EdiInspectorRow::text(
            "Priority",
            &display_summary_value(&row.response_sla_priority),
        ),
        EdiInspectorRow::text(
            "Customer Critical",
            if row.response_sla_customer_critical {
                "Yes"
            } else {
                "No"
            },
        ),
    ];

    if row.response_sla_alert_route.trim().is_empty() || row.response_sla_alert_route.trim() == "-"
    {
        rows.push(EdiInspectorRow::text("Alert Route", "Missing"));
    } else if edi_can_view_response_sla_alerts(permissions) {
        rows.push(EdiInspectorRow::link(
            "Alert Route",
            "Open",
            &row.response_sla_alert_route,
        ));
    } else {
        rows.push(EdiInspectorRow::text("Alert Route", "Restricted"));
    }

    rows.push(EdiInspectorRow::text(
        "SLA Audit",
        &display_summary_value(&row.response_sla_audit_state),
    ));

    if row.response_sla_alerts.is_empty() {
        rows.push(EdiInspectorRow::text(
            "Alert",
            if edi_response_sla_alert_required(
                &row.response_sla_state,
                &row.response_sla_priority,
                row.response_sla_customer_critical,
            ) {
                "Required"
            } else {
                "None"
            },
        ));
    } else {
        rows.extend(row.response_sla_alerts.iter().map(|alert| {
            let value = format!(
                "{} / {} / {}",
                display_summary_value(&alert.state),
                display_summary_value(&alert.priority),
                display_summary_value(&alert.detail)
            );
            if alert.route.trim().is_empty()
                || alert.route.trim() == "-"
                || !edi_can_view_response_sla_alerts(permissions)
            {
                EdiInspectorRow::text("Deadline", &value)
            } else {
                EdiInspectorRow::link("Deadline", &value, &alert.route)
            }
        }));
    }

    rows
}

fn edi_tender_revision_rows(row: &EdiTenderRow, permissions: &[String]) -> Vec<EdiInspectorRow> {
    let mut rows = vec![
        EdiInspectorRow::text("Version", &display_summary_value(&row.tender_version)),
        EdiInspectorRow::text(
            "Current Version",
            &display_summary_value(&row.current_tender_version),
        ),
        EdiInspectorRow::text(
            "Previous Version",
            &display_summary_value(&row.previous_tender_version),
        ),
        EdiInspectorRow::text(
            "Update State",
            &display_summary_value(&row.tender_update_state),
        ),
        EdiInspectorRow::text(
            "Superseded By",
            &display_summary_value(&row.superseded_by_tender_id),
        ),
    ];

    if row.tender_revision_route.trim().is_empty() || row.tender_revision_route.trim() == "-" {
        rows.push(EdiInspectorRow::text("Revision Route", "Missing"));
    } else if edi_can_view_tender_revisions(permissions) {
        rows.push(EdiInspectorRow::link(
            "Revision Route",
            "Open",
            &row.tender_revision_route,
        ));
    } else {
        rows.push(EdiInspectorRow::text("Revision Route", "Restricted"));
    }

    rows.push(EdiInspectorRow::text(
        "Revision Audit",
        &display_summary_value(&row.tender_revision_audit_state),
    ));

    if row.tender_revision_changes.is_empty() {
        rows.push(EdiInspectorRow::text("Change", "Missing"));
    } else {
        rows.extend(
            row.tender_revision_changes
                .iter()
                .map(edi_tender_revision_change_row),
        );
    }

    rows
}

fn edi_tender_revision_change_row(change: &EdiTenderRevisionChange) -> EdiInspectorRow {
    let mut details = vec![format!(
        "{} -> {}",
        display_summary_value(&change.previous),
        display_summary_value(&change.current)
    )];
    if change.source.trim() != "-" && !change.source.trim().is_empty() {
        details.push(display_summary_value(&change.source));
    }
    if change.changed_at.trim() != "-" && !change.changed_at.trim().is_empty() {
        details.push(display_summary_value(&change.changed_at));
    }

    EdiInspectorRow {
        label: display_summary_value(&change.field),
        value: details.join(" / "),
        href: None,
        action: None,
    }
}

fn edi_can_view_tender_revisions(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.read")
        || edi_has_permission(permissions, "search.read")
        || edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
}

fn edi_tender_cancellation_rows(
    row: &EdiTenderRow,
    permissions: &[String],
) -> Vec<EdiInspectorRow> {
    let mut rows = vec![
        EdiInspectorRow::text(
            "Cancel State",
            &display_summary_value(&row.cancellation_state),
        ),
        EdiInspectorRow::text(
            "Received",
            &display_summary_value(&row.cancellation_received_at),
        ),
        EdiInspectorRow::text(
            "Reason",
            &display_summary_value(&row.cancellation_reason_code),
        ),
        EdiInspectorRow::text("Source", &display_summary_value(&row.cancellation_source)),
        EdiInspectorRow::text(
            "Load Impact",
            &display_summary_value(&row.cancellation_related_load_state),
        ),
        EdiInspectorRow::text(
            "Notify",
            &display_summary_value(&row.cancellation_notification_state),
        ),
    ];

    if row.cancellation_route.trim().is_empty() || row.cancellation_route.trim() == "-" {
        rows.push(EdiInspectorRow::text("Cancel Route", "Missing"));
    } else if edi_can_view_tender_cancellation(permissions) {
        rows.push(EdiInspectorRow::link(
            "Cancel Route",
            "Open",
            &row.cancellation_route,
        ));
    } else {
        rows.push(EdiInspectorRow::text("Cancel Route", "Restricted"));
    }

    rows.push(EdiInspectorRow::text(
        "Cancel Audit",
        &display_summary_value(&row.cancellation_audit_state),
    ));
    rows.push(EdiInspectorRow::text(
        "Load Attention",
        if edi_tender_cancellation_requires_load_attention(row) {
            "Required"
        } else {
            "None"
        },
    ));

    rows
}

fn edi_can_view_tender_cancellation(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.read")
        || edi_has_permission(permissions, "search.read")
        || edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
}

fn edi_tender_cancellation_requires_load_attention(row: &EdiTenderRow) -> bool {
    let cancellation_state = row.cancellation_state.to_ascii_lowercase();
    let has_cancellation = cancellation_state.contains("cancel")
        || cancellation_state.contains("void")
        || row.status.to_ascii_lowercase().contains("cancel");
    let related_load = row.related_load.trim();
    let load_impact = row.cancellation_related_load_state.to_ascii_lowercase();

    has_cancellation
        && !related_load.is_empty()
        && related_load != "-"
        && (load_impact.contains("pending")
            || load_impact.contains("dispatch")
            || load_impact.contains("active")
            || load_impact.contains("accepted")
            || load_impact.contains("review"))
}

fn edi_cancellation_source_label(value: &str) -> String {
    let label = title_case_token(value);
    if label == "Edi" || label.starts_with("Edi ") {
        label.replacen("Edi", "EDI", 1)
    } else {
        label
    }
}

fn edi_can_view_response_sla_alerts(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.read")
        || edi_has_permission(permissions, "search.read")
        || edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
}

fn edi_pricing_rule_row(rule: &EdiTenderPricingRule) -> EdiInspectorRow {
    let blocker = if rule.blocking {
        "blocking"
    } else {
        "advisory"
    };
    EdiInspectorRow {
        label: display_summary_value(&rule.category),
        value: format!(
            "{} / {} / {}",
            display_summary_value(&rule.state),
            blocker,
            display_summary_value(&rule.detail)
        ),
        href: None,
        action: None,
    }
}

fn edi_capacity_check_rows(row: &EdiTenderRow, permissions: &[String]) -> Vec<EdiInspectorRow> {
    let mut rows = vec![
        EdiInspectorRow::text("State", &capacity_summary_value(&row.capacity)),
        EdiInspectorRow::text("Lane", &capacity_summary_value(&row.lane_capacity)),
        EdiInspectorRow::text(
            "Carrier",
            &capacity_summary_value(&row.carrier_availability),
        ),
        EdiInspectorRow::text(
            "Equip",
            &capacity_summary_value(&row.equipment_availability),
        ),
        EdiInspectorRow::text(
            "Constraints",
            &capacity_list_value(&row.internal_constraints),
        ),
        EdiInspectorRow::text("Source", &capacity_summary_value(&row.capacity_source)),
    ];

    if row.capacity_review_route.trim().is_empty() || row.capacity_review_route.trim() == "-" {
        rows.push(EdiInspectorRow::text("Review", "Missing"));
    } else if edi_can_request_capacity_review(permissions)
        || row.capacity_review_route.starts_with("/edi?")
    {
        rows.push(EdiInspectorRow::link(
            "Review",
            "Open",
            &row.capacity_review_route,
        ));
    } else {
        rows.push(EdiInspectorRow::text("Review", "Restricted"));
    }

    if row.capacity_blocker_task_route.trim().is_empty()
        || row.capacity_blocker_task_route.trim() == "-"
    {
        rows.push(EdiInspectorRow::text("Task", "Missing"));
    } else if edi_can_view_capacity_task(permissions) {
        rows.push(EdiInspectorRow::link(
            "Task",
            "Open",
            &row.capacity_blocker_task_route,
        ));
    } else {
        rows.push(EdiInspectorRow::text("Task", "Restricted"));
    }

    rows.push(EdiInspectorRow::text(
        "Capacity Audit",
        &display_summary_value(&row.capacity_audit_state),
    ));

    if row.capacity_rules.is_empty() {
        rows.push(EdiInspectorRow::text("Capacity Rule", "Missing"));
    } else {
        rows.extend(row.capacity_rules.iter().map(edi_capacity_rule_row));
    }

    rows
}

fn edi_capacity_rule_row(rule: &EdiTenderCapacityRule) -> EdiInspectorRow {
    let blocker = if rule.blocking {
        "blocking"
    } else {
        "advisory"
    };
    EdiInspectorRow {
        label: display_summary_value(&rule.category),
        value: format!(
            "{} / {} / {}",
            display_summary_value(&rule.state),
            blocker,
            display_summary_value(&rule.detail)
        ),
        href: None,
        action: None,
    }
}

fn capacity_summary_value(value: &str) -> String {
    if value.trim().is_empty() || value.trim() == "-" {
        "Unavailable".to_string()
    } else {
        display_summary_value(value)
    }
}

fn capacity_list_value(values: &[String]) -> String {
    if values.is_empty() {
        "Unavailable".to_string()
    } else {
        values.join(", ")
    }
}

fn edi_can_view_capacity_task(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.read")
        || edi_has_permission(permissions, "search.read")
        || edi_has_permission(permissions, "loads.create")
}

fn edi_can_request_capacity_review(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.capacity_review")
        || edi_has_permission(permissions, "loads.update")
        || edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
        || edi_can_accept_tender(permissions)
}

fn edi_duplicate_conflict_rows(row: &EdiTenderRow, permissions: &[String]) -> Vec<EdiInspectorRow> {
    let signals = row
        .duplicate_candidates
        .first()
        .map(|candidate| edi_duplicate_conflict_signals(row, candidate))
        .unwrap_or_default();
    let signals_value = if signals.is_empty() {
        if edi_text_has_any(&row.conflict, &["clear", "none", "-"]) {
            "Clear".to_string()
        } else {
            "Review".to_string()
        }
    } else {
        signals.join(", ")
    };

    let mut rows = vec![
        EdiInspectorRow::text("State", &required_summary_value(&row.conflict)),
        EdiInspectorRow::text("Signals", &signals_value),
    ];

    if row.duplicate_candidates.is_empty() {
        rows.push(EdiInspectorRow::text("Match", "None"));
    } else {
        rows.extend(row.duplicate_candidates.iter().map(|candidate| {
            let value = edi_duplicate_candidate_summary(candidate);
            if candidate.route.trim().is_empty() || candidate.route.trim() == "-" {
                EdiInspectorRow::text("Match", &value)
            } else {
                EdiInspectorRow::link("Match", &value, &candidate.route)
            }
        }));
    }

    if row.duplicate_resolution_route.trim().is_empty()
        || row.duplicate_resolution_route.trim() == "-"
    {
        rows.push(EdiInspectorRow::text("Resolve", "Missing"));
    } else if edi_can_resolve_duplicate_conflict(permissions) {
        rows.push(EdiInspectorRow::link(
            "Resolve",
            "Open",
            &row.duplicate_resolution_route,
        ));
    } else {
        rows.push(EdiInspectorRow::text("Resolve", "Restricted"));
    }

    rows
}

fn edi_duplicate_conflict_signals(
    row: &EdiTenderRow,
    candidate: &EdiTenderDuplicateCandidate,
) -> Vec<&'static str> {
    let mut signals = Vec::new();
    if edi_same_nonempty(&row.customer, &candidate.customer) {
        signals.push("Customer");
    }
    if edi_same_nonempty(&row.partner, &candidate.partner) {
        signals.push("Partner");
    }
    if edi_references_overlap(&row.reference_text, &candidate.reference_text) {
        signals.push("Reference");
    }
    if edi_same_nonempty(&row.origin, &candidate.origin)
        && edi_same_nonempty(&row.destination, &candidate.destination)
    {
        signals.push("Lane");
    }
    if edi_same_nonempty(&row.pickup, &candidate.pickup) {
        signals.push("Pickup");
    }
    if edi_same_nonempty(&row.delivery, &candidate.delivery) {
        signals.push("Delivery");
    }
    if edi_same_nonempty(&row.payload_identifier, &candidate.payload_identifier) {
        signals.push("Payload");
    }
    signals
}

fn edi_same_nonempty(left: &str, right: &str) -> bool {
    let left = left.trim();
    let right = right.trim();
    !left.is_empty() && left != "-" && left.eq_ignore_ascii_case(right) && right != "-"
}

fn edi_references_overlap(left: &str, right: &str) -> bool {
    left.split_whitespace().any(|left_token| {
        let left_token = left_token.trim();
        !left_token.is_empty()
            && left_token != "-"
            && right
                .split_whitespace()
                .any(|right_token| left_token.eq_ignore_ascii_case(right_token.trim()))
    })
}

fn edi_duplicate_candidate_summary(candidate: &EdiTenderDuplicateCandidate) -> String {
    format!(
        "{} / {} / {}",
        required_summary_value(&candidate.tender_id),
        required_summary_value(&candidate.status),
        required_summary_value(&candidate.reference_text)
    )
}

fn edi_can_resolve_duplicate_conflict(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.duplicate_resolution")
        || edi_has_permission(permissions, "loads.update")
        || edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
}

fn edi_payload_rows(row: &EdiTenderRow, permissions: &[String]) -> Vec<EdiInspectorRow> {
    let can_view_raw = edi_can_view_raw_payload(permissions);
    let mut rows = vec![EdiInspectorRow::text(
        "Parsed",
        &display_summary_value(&row.edi_api),
    )];

    rows.extend(edi_inbound_receipt_rows(&row.inbound_receipt));

    if edi_can_view_parsed_payload(permissions) {
        rows.push(EdiInspectorRow::text(
            "Parser",
            &display_summary_value(&row.parser_version),
        ));
        rows.push(EdiInspectorRow::text(
            "Parse Result",
            &display_summary_value(&row.parse_result),
        ));
        if row.parse_route.trim().is_empty() || row.parse_route.trim() == "-" {
            rows.push(EdiInspectorRow::text("Parse Route", "Missing"));
        } else {
            rows.push(EdiInspectorRow::link(
                "Parse Route",
                "Open",
                &row.parse_route,
            ));
        }
        rows.push(edi_parse_failure_route_row(row));
        rows.push(EdiInspectorRow::text(
            "Parse Audit",
            &display_summary_value(&row.parse_audit_state),
        ));
        rows.push(EdiInspectorRow::text(
            "Controls",
            &edi_parsed_control_numbers_value(&row.control_numbers),
        ));
        rows.push(EdiInspectorRow::text(
            "Reference",
            &display_summary_value(&row.reference_text),
        ));
        if row.parsed_payload_fields.is_empty() {
            rows.push(EdiInspectorRow::text("Fields", "Missing"));
        } else {
            rows.extend(row.parsed_payload_fields.iter().map(edi_parsed_field_row));
        }
    } else {
        rows.push(EdiInspectorRow::text(
            "Reference",
            &display_summary_value(&row.reference_text),
        ));
        if !row.parsed_payload_fields.is_empty()
            || !row.control_numbers.is_empty()
            || row.parser_version.trim() != "-"
        {
            rows.push(EdiInspectorRow::text("Fields", "Restricted"));
        }
    }

    if can_view_raw {
        rows.push(EdiInspectorRow::text(
            "Raw",
            &edi_raw_payload_display_value(&row.raw_payload),
        ));
        if row.raw_payload_audit_route.trim().is_empty()
            || row.raw_payload_audit_route.trim() == "-"
        {
            rows.push(EdiInspectorRow::text("Audit", "Missing"));
        } else {
            rows.push(EdiInspectorRow::link(
                "Audit",
                "Recorded",
                &row.raw_payload_audit_route,
            ));
        }
    } else {
        rows.push(EdiInspectorRow::text("Raw", "Restricted"));
        rows.push(EdiInspectorRow::text("Audit", "Restricted"));
    }

    rows.extend(edi_payload_retention_rows(row, permissions));
    rows.extend(edi_payload_replay_rows(row, permissions));
    rows.extend(edi_dead_letter_rows(row, permissions));

    rows
}

fn edi_dead_letter_rows(row: &EdiTenderRow, permissions: &[String]) -> Vec<EdiInspectorRow> {
    vec![
        EdiInspectorRow::text(
            "Dead Letter",
            &display_summary_value(&row.dead_letter_state),
        ),
        EdiInspectorRow::text(
            "Direction",
            &display_summary_value(&row.dead_letter_direction),
        ),
        EdiInspectorRow::text(
            "Failure Reason",
            &display_summary_value(&edi_redact_audit_detail(&row.dead_letter_reason)),
        ),
        EdiInspectorRow::text(
            "Retry Eligible",
            &display_summary_value(&row.dead_letter_retry_eligible),
        ),
        EdiInspectorRow::text(
            "Retry Count",
            &display_summary_value(&row.dead_letter_retry_count),
        ),
        EdiInspectorRow::text(
            "Next Retry",
            &display_summary_value(&row.dead_letter_next_retry_at),
        ),
        edi_dead_letter_route_row(
            "Retry Dead Letter",
            &row.dead_letter_retry_route,
            edi_can_manage_dead_letters(permissions),
        ),
        edi_dead_letter_route_row(
            "Suppress Dead Letter",
            &row.dead_letter_suppress_route,
            edi_can_manage_dead_letters(permissions),
        ),
        edi_dead_letter_route_row(
            "Correct Dead Letter",
            &row.dead_letter_correction_route,
            edi_can_manage_dead_letters(permissions),
        ),
        EdiInspectorRow::text(
            "Dead Letter Audit",
            &display_summary_value(&row.dead_letter_audit_state),
        ),
    ]
}

fn edi_dead_letter_route_row(
    label: &'static str,
    route: &str,
    can_manage: bool,
) -> EdiInspectorRow {
    if route.trim().is_empty() || route.trim() == "-" {
        EdiInspectorRow::text(label, "Missing")
    } else if can_manage {
        EdiInspectorRow::link(label, "Open", route)
    } else {
        EdiInspectorRow::text(label, "Restricted")
    }
}

fn edi_can_manage_dead_letters(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.admin")
        || edi_has_permission(permissions, "loads.update")
        || edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
        || edi_has_permission(permissions, "edi.dead_letter")
}

fn edi_payload_replay_rows(row: &EdiTenderRow, permissions: &[String]) -> Vec<EdiInspectorRow> {
    vec![
        EdiInspectorRow::text(
            "Replay State",
            &display_summary_value(&row.payload_replay_state),
        ),
        EdiInspectorRow::text(
            "Replay Scope",
            &display_summary_value(&row.payload_replay_scope),
        ),
        edi_payload_replay_route_row(
            "Replay Route",
            &row.payload_replay_route,
            edi_can_replay_payloads(permissions),
        ),
        EdiInspectorRow::text(
            "Replay Key",
            &display_summary_value(&row.payload_replay_idempotency_key),
        ),
        EdiInspectorRow::text(
            "Backfill State",
            &display_summary_value(&row.payload_backfill_state),
        ),
        edi_payload_replay_route_row(
            "Backfill Route",
            &row.payload_backfill_route,
            edi_can_replay_payloads(permissions),
        ),
        EdiInspectorRow::text(
            "Backfill Key",
            &display_summary_value(&row.payload_backfill_idempotency_key),
        ),
        EdiInspectorRow::text("Replay Result", &edi_payload_replay_result(row)),
        EdiInspectorRow::text(
            "Replay Audit",
            &display_summary_value(&row.payload_replay_audit_state),
        ),
    ]
}

fn edi_payload_replay_route_row(
    label: &'static str,
    route: &str,
    can_replay: bool,
) -> EdiInspectorRow {
    if route.trim().is_empty() || route.trim() == "-" {
        EdiInspectorRow::text(label, "Missing")
    } else if can_replay {
        EdiInspectorRow::link(label, "Open", route)
    } else {
        EdiInspectorRow::text(label, "Restricted")
    }
}

fn edi_payload_replay_result(row: &EdiTenderRow) -> String {
    format!(
        "Success {} / Skipped {} / Conflicts {} / Failures {}",
        display_summary_value(&row.payload_replay_success_count),
        display_summary_value(&row.payload_replay_skipped_count),
        display_summary_value(&row.payload_replay_conflict_count),
        display_summary_value(&row.payload_replay_failure_count)
    )
}

fn edi_can_replay_payloads(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.admin")
        || edi_has_permission(permissions, "loads.update")
        || edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
        || edi_has_permission(permissions, "edi.replay")
}

fn edi_payload_retention_rows(row: &EdiTenderRow, permissions: &[String]) -> Vec<EdiInspectorRow> {
    vec![
        EdiInspectorRow::text(
            "Raw Retention",
            &display_summary_value(&row.raw_payload_retention_window),
        ),
        EdiInspectorRow::text(
            "Parsed Retention",
            &display_summary_value(&row.parsed_payload_retention_window),
        ),
        EdiInspectorRow::text(
            "Ack Retention",
            &display_summary_value(&row.acknowledgment_retention_window),
        ),
        EdiInspectorRow::text(
            "Response Retention",
            &display_summary_value(&row.response_payload_retention_window),
        ),
        EdiInspectorRow::text(
            "Parser Log Retention",
            &display_summary_value(&row.parser_log_retention_window),
        ),
        EdiInspectorRow::text(
            "Retention Hold",
            &display_summary_value(&row.payload_retention_hold_state),
        ),
        EdiInspectorRow::text(
            "Hold Reason",
            &display_summary_value(&row.payload_retention_hold_reason),
        ),
        edi_payload_cleanup_route_row(row, permissions),
        edi_payload_hard_delete_route_row(row, permissions),
        EdiInspectorRow::text(
            "Retention Audit",
            &display_summary_value(&row.payload_retention_audit_state),
        ),
    ]
}

fn edi_payload_cleanup_route_row(row: &EdiTenderRow, permissions: &[String]) -> EdiInspectorRow {
    if edi_payload_retention_hold_active(row) {
        return EdiInspectorRow::text("Cleanup Route", "Blocked By Hold");
    }

    if row.payload_cleanup_route.trim().is_empty() || row.payload_cleanup_route.trim() == "-" {
        EdiInspectorRow::text("Cleanup Route", "Missing")
    } else if edi_can_view_payload_retention(permissions) {
        EdiInspectorRow::link("Cleanup Route", "Open", &row.payload_cleanup_route)
    } else {
        EdiInspectorRow::text("Cleanup Route", "Restricted")
    }
}

fn edi_payload_hard_delete_route_row(
    row: &EdiTenderRow,
    permissions: &[String],
) -> EdiInspectorRow {
    if edi_payload_retention_hold_active(row) {
        return EdiInspectorRow::text("Hard Delete", "Blocked By Hold");
    }

    if row.payload_hard_delete_route.trim().is_empty()
        || row.payload_hard_delete_route.trim() == "-"
    {
        return EdiInspectorRow::text("Hard Delete", "Missing");
    }

    if !edi_can_manage_payload_retention(permissions) {
        return EdiInspectorRow::text("Hard Delete", "Restricted");
    }

    if edi_text_has_any(
        &row.payload_hard_delete_state,
        &["eligible", "approved", "available"],
    ) {
        EdiInspectorRow::link("Hard Delete", "Open", &row.payload_hard_delete_route)
    } else {
        EdiInspectorRow::text(
            "Hard Delete",
            &display_summary_value(&row.payload_hard_delete_state),
        )
    }
}

fn edi_payload_retention_hold_active(row: &EdiTenderRow) -> bool {
    edi_text_has_any(
        &row.payload_retention_hold_state,
        &[
            "hold",
            "legal",
            "audit",
            "claim",
            "dispute",
            "billing",
            "litigation",
            "regulatory",
        ],
    )
}

fn edi_tender_legal_audit_hold_rows(
    row: &EdiTenderRow,
    permissions: &[String],
) -> Vec<EdiInspectorRow> {
    if !edi_can_view_legal_audit_hold(permissions) {
        return vec![
            EdiInspectorRow::text("Hold State", "Restricted"),
            EdiInspectorRow::text("Retention Hold", "Restricted"),
            EdiInspectorRow::text("Hold Reason", "Restricted"),
        ];
    }

    let mut rows = vec![
        EdiInspectorRow::text("Hold State", &display_summary_value(&row.hold_state)),
        EdiInspectorRow::text(
            "Retention Hold",
            &display_summary_value(&row.payload_retention_hold_state),
        ),
        EdiInspectorRow::text(
            "Hold Reason",
            &display_summary_value(&row.payload_retention_hold_reason),
        ),
        EdiInspectorRow::text(
            "Blocked Actions",
            &edi_tender_legal_audit_hold_blocked_action_label(row),
        ),
        EdiInspectorRow::text(
            "Audit",
            &display_summary_value(&row.payload_retention_audit_state),
        ),
    ];

    if row.hold_route.trim().is_empty() || row.hold_route.trim() == "-" {
        rows.push(EdiInspectorRow::text("Hold Route", "Missing"));
    } else {
        rows.push(EdiInspectorRow::link("Hold Route", "Open", &row.hold_route));
    }

    if row.hold_release_route.trim().is_empty() || row.hold_release_route.trim() == "-" {
        rows.push(EdiInspectorRow::text("Release Route", "Missing"));
    } else {
        rows.push(EdiInspectorRow::link(
            "Release Route",
            "Open",
            &row.hold_release_route,
        ));
    }

    rows
}

fn edi_tender_legal_audit_hold_blocks_destructive_action(row: &EdiTenderRow, action: &str) -> bool {
    let hold_active = edi_text_has_any(
        &row.hold_state,
        &[
            "hold",
            "held",
            "legal",
            "audit",
            "claim",
            "dispute",
            "billing",
            "litigation",
            "regulatory",
        ],
    ) || edi_payload_retention_hold_active(row);

    hold_active
        && edi_text_has_any(
            action,
            &[
                "delete",
                "hard_delete",
                "archive_cleanup",
                "retention_cleanup",
                "retention_purge",
                "payload_cleanup",
                "payload_delete",
                "destructive_correction",
                "purge",
            ],
        )
}

fn edi_tender_legal_audit_hold_blocked_action_label(row: &EdiTenderRow) -> String {
    if edi_tender_legal_audit_hold_blocks_destructive_action(row, "retention_purge") {
        "Delete, cleanup, purge, archive cleanup, destructive correction".to_string()
    } else {
        "None".to_string()
    }
}

fn edi_can_view_legal_audit_hold(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.admin")
        || edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
        || edi_has_permission(permissions, "loads.compliance")
        || edi_has_permission(permissions, "edi.compliance")
}

fn edi_can_view_payload_retention(permissions: &[String]) -> bool {
    edi_can_view_parsed_payload(permissions)
        || edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
}

fn edi_can_manage_payload_retention(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
        || edi_has_permission(permissions, "loads.compliance")
        || edi_has_permission(permissions, "edi.compliance")
}

fn edi_inbound_receipt_rows(receipt: &EdiTenderInboundReceipt) -> Vec<EdiInspectorRow> {
    if !receipt.has_metadata() {
        return Vec::new();
    }

    let mut rows = vec![
        EdiInspectorRow::text("Inbound Source", &display_summary_value(&receipt.source)),
        EdiInspectorRow::text("Inbound Partner", &display_summary_value(&receipt.partner)),
        EdiInspectorRow::text(
            "Inbound Control",
            &display_summary_value(&receipt.control_number),
        ),
        EdiInspectorRow::text(
            "Payload Hash",
            &display_summary_value(&receipt.payload_hash),
        ),
        EdiInspectorRow::text("Received", &display_summary_value(&receipt.received_at)),
        EdiInspectorRow::text(
            "Correlation",
            &display_summary_value(&receipt.correlation_id),
        ),
        EdiInspectorRow::text("Malformed", if receipt.malformed { "Yes" } else { "No" }),
    ];

    if receipt.malformed {
        rows.push(EdiInspectorRow::text(
            "Malformed Reason",
            &display_summary_value(&edi_redact_audit_detail(&receipt.malformed_reason)),
        ));
    }

    rows.push(EdiInspectorRow::text(
        "Retention",
        &display_summary_value(&receipt.retention_policy),
    ));
    rows.push(EdiInspectorRow::text(
        "Stored",
        if receipt.raw_payload_stored {
            "Yes"
        } else {
            "No"
        },
    ));

    if receipt.audit_route.trim().is_empty() || receipt.audit_route.trim() == "-" {
        rows.push(EdiInspectorRow::text("Receipt Audit", "Missing"));
    } else {
        rows.push(EdiInspectorRow::link(
            "Receipt Audit",
            "Recorded",
            &receipt.audit_route,
        ));
    }

    rows
}

fn edi_parse_failure_route_row(row: &EdiTenderRow) -> EdiInspectorRow {
    let destination = display_summary_value(&row.parse_failure_destination);
    if row.parse_failure_route.trim().is_empty()
        || row.parse_failure_route.trim() == "-"
        || !edi_text_has_any(&row.parse_result, &["fail", "error", "malformed"])
    {
        EdiInspectorRow::text("Failure Route", &destination)
    } else {
        EdiInspectorRow::link("Failure Route", &destination, &row.parse_failure_route)
    }
}

fn edi_can_view_parsed_payload(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.payload")
        || edi_has_permission(permissions, "loads.tenders.read")
        || edi_has_permission(permissions, "loads.read")
        || edi_has_permission(permissions, "search.read")
}

fn edi_parsed_control_numbers_value(control_numbers: &[String]) -> String {
    if control_numbers.is_empty() {
        "-".to_string()
    } else {
        control_numbers.join(", ")
    }
}

fn edi_parsed_field_row(field: &EdiTenderParsedField) -> EdiInspectorRow {
    let mut value = display_summary_value(&field.value);
    if field.segment.trim() != "-" {
        value = format!("{} [{}]", value, field.segment);
    }
    if field.raw_path.trim() != "-" {
        value = format!("{} raw {}", value, field.raw_path);
    }
    if !field.validation_errors.is_empty() {
        value = format!("{} Error: {}", value, field.validation_errors.join(", "));
    }

    EdiInspectorRow {
        label: display_summary_value(&field.field),
        value,
        href: None,
        action: None,
    }
}

fn edi_can_view_raw_payload(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.raw_payload")
        || edi_has_permission(permissions, "loads.raw_payload")
        || edi_has_permission(permissions, "edi.raw_payload")
        || edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
}

fn edi_validation_error_rows(row: &EdiTenderRow, permissions: &[String]) -> Vec<EdiInspectorRow> {
    let mut rows = vec![
        EdiInspectorRow::text("State", &required_summary_value(&row.validation)),
        EdiInspectorRow::text("Response", &edi_validation_response_state(row)),
    ];

    if row.validation_route.trim().is_empty() || row.validation_route.trim() == "-" {
        rows.push(EdiInspectorRow::text("Validate Route", "Missing"));
    } else if edi_can_correct_validation_errors(permissions) {
        rows.push(EdiInspectorRow::link(
            "Validate Route",
            "Open",
            &row.validation_route,
        ));
    } else {
        rows.push(EdiInspectorRow::text("Validate Route", "Restricted"));
    }
    rows.push(EdiInspectorRow::text(
        "Validate Audit",
        &display_summary_value(&row.validation_audit_state),
    ));
    rows.extend(row.validation_checks.iter().map(edi_validation_check_row));

    if row.validation_errors.is_empty() {
        rows.push(EdiInspectorRow::text("Errors", "None"));
        return rows;
    }

    let can_correct = edi_can_correct_validation_errors(permissions);
    let has_correction_route = row
        .validation_errors
        .iter()
        .any(|issue| issue.correction_route.trim() != "-");

    rows.extend(
        row.validation_errors
            .iter()
            .map(|issue| edi_validation_issue_row(issue, can_correct)),
    );

    if has_correction_route && !can_correct {
        rows.push(EdiInspectorRow::text("Action", "Restricted"));
    }

    rows
}

fn edi_validation_check_row(check: &EdiTenderValidationCheck) -> EdiInspectorRow {
    let detail = display_summary_value(&check.detail);
    let value = if detail == "-" {
        display_summary_value(&check.state)
    } else {
        format!("{} / {}", display_summary_value(&check.state), detail)
    };

    EdiInspectorRow {
        label: display_summary_value(&check.category),
        value,
        href: None,
        action: None,
    }
}

fn edi_related_load_rows(row: &EdiTenderRow, permissions: &[String]) -> Vec<EdiInspectorRow> {
    let can_view_load = edi_can_view_related_load(permissions);
    let mut rows = Vec::new();
    let related_load = display_summary_value(&row.related_load);

    if row.related_load.trim() == "-" {
        rows.push(EdiInspectorRow::text("Load", "None"));
    } else if can_view_load && row.related_load_route.trim() != "-" {
        rows.push(EdiInspectorRow::link(
            "Load",
            &related_load,
            &row.related_load_route,
        ));
    } else if can_view_load {
        rows.push(EdiInspectorRow::text("Load", &related_load));
    } else {
        rows.push(EdiInspectorRow::text("Load", "Restricted"));
    }

    rows.push(EdiInspectorRow::text(
        "Create",
        &edi_load_lifecycle_value(&row.load_creation_state),
    ));
    rows.push(EdiInspectorRow::text(
        "Rollback",
        &edi_load_lifecycle_value(&row.load_rollback_state),
    ));
    rows.extend(edi_load_creation_rollback_rows(row, permissions));
    if row.cancellation_related_load_state.trim() != "-"
        || row.cancellation_notification_state.trim() != "-"
    {
        rows.push(EdiInspectorRow::text(
            "Cancellation",
            &format!(
                "{} / {}",
                display_summary_value(&row.cancellation_related_load_state),
                display_summary_value(&row.cancellation_notification_state)
            ),
        ));
    }

    rows
}

fn edi_load_creation_rollback_rows(
    row: &EdiTenderRow,
    permissions: &[String],
) -> Vec<EdiInspectorRow> {
    if !edi_has_load_rollback_detail(row) {
        return Vec::new();
    }

    vec![
        EdiInspectorRow::text(
            "Rollback State",
            &edi_load_lifecycle_value(&row.load_rollback_state),
        ),
        EdiInspectorRow::text(
            "Rollback Reason",
            &display_summary_value(&edi_redact_audit_detail(&row.load_rollback_reason)),
        ),
        EdiInspectorRow::text(
            "Rollback Outcome",
            &display_summary_value(&row.load_rollback_outcome),
        ),
        EdiInspectorRow::text(
            "Orphan Guard",
            &display_summary_value(&row.load_rollback_orphan_guard),
        ),
        EdiInspectorRow::text(
            "Duplicate Guard",
            &display_summary_value(&row.load_rollback_duplicate_guard),
        ),
        EdiInspectorRow::text(
            "Accepted Load Guard",
            &display_summary_value(&row.load_rollback_acceptance_guard),
        ),
        edi_load_rollback_route_row(row, permissions),
        EdiInspectorRow::text(
            "Rollback Audit",
            &display_summary_value(&row.load_rollback_audit_state),
        ),
    ]
}

fn edi_has_load_rollback_detail(row: &EdiTenderRow) -> bool {
    [
        &row.load_rollback_route,
        &row.load_rollback_reason,
        &row.load_rollback_outcome,
        &row.load_rollback_audit_state,
        &row.load_rollback_orphan_guard,
        &row.load_rollback_duplicate_guard,
        &row.load_rollback_acceptance_guard,
    ]
    .iter()
    .any(|value| {
        let value = value.trim();
        !value.is_empty() && value != "-"
    })
}

fn edi_load_rollback_route_row(row: &EdiTenderRow, permissions: &[String]) -> EdiInspectorRow {
    if row.load_rollback_route.trim().is_empty() || row.load_rollback_route.trim() == "-" {
        EdiInspectorRow::text("Rollback Route", "Missing")
    } else if edi_can_manage_load_rollback(permissions) {
        EdiInspectorRow::link("Rollback Route", "Open", &row.load_rollback_route)
    } else {
        EdiInspectorRow::text("Rollback Route", "Restricted")
    }
}

fn edi_can_manage_load_rollback(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.update")
        || edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
        || edi_has_permission(permissions, "edi.load_rollback")
}

fn edi_can_view_related_load(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.read") || edi_has_permission(permissions, "search.read")
}

fn edi_load_lifecycle_value(value: &str) -> String {
    if value.trim().is_empty() || value.trim() == "-" {
        "-".to_string()
    } else {
        title_case_token(value)
    }
}

fn edi_response_history_rows(row: &EdiTenderRow, permissions: &[String]) -> Vec<EdiInspectorRow> {
    if row.response_history.is_empty() {
        return vec![
            EdiInspectorRow::text("Latest", &display_summary_value(&row.edi_api)),
            EdiInspectorRow::text("Updated", &display_summary_value(&row.updated)),
        ];
    }

    let can_view_payload = edi_can_view_raw_payload(permissions);
    let mut events = row.response_history.clone();
    events.sort_by(|left, right| right.timestamp.cmp(&left.timestamp));

    events
        .iter()
        .map(|event| edi_response_history_event_row(event, can_view_payload))
        .collect()
}

fn edi_response_history_event_row(
    event: &EdiTenderResponseEvent,
    can_view_payload: bool,
) -> EdiInspectorRow {
    let mut parts = vec![
        event.timestamp.clone(),
        format!("actor {}", display_summary_value(&event.actor)),
        format!("source {}", display_summary_value(&event.source)),
        format!("channel {}", display_summary_value(&event.channel)),
        format!("control {}", display_summary_value(&event.control_number)),
        format!("result {}", display_summary_value(&event.result)),
    ];
    if event.detail.trim() != "-" {
        if can_view_payload {
            parts.push(format!("detail {}", edi_redact_raw_payload(&event.detail)));
        } else {
            parts.push("detail Restricted".to_string());
        }
    }

    EdiInspectorRow {
        label: display_summary_value(&event.kind),
        value: parts.join(" / "),
        href: None,
        action: None,
    }
}

fn edi_partner_acknowledgment_rows(
    row: &EdiTenderRow,
    permissions: &[String],
) -> Vec<EdiInspectorRow> {
    let mut rows = vec![
        EdiInspectorRow::text("Ack State", &display_summary_value(&row.partner_ack_state)),
        EdiInspectorRow::text(
            "Ack Control",
            &display_summary_value(&row.partner_ack_control_number),
        ),
        EdiInspectorRow::text(
            "Ack Received",
            &display_summary_value(&row.partner_ack_received_at),
        ),
        EdiInspectorRow::text(
            "Ack Deadline",
            &display_summary_value(&row.partner_ack_deadline_at),
        ),
        EdiInspectorRow::text(
            "Ack Timeout",
            &display_summary_value(&row.partner_ack_timeout_state),
        ),
        EdiInspectorRow::text(
            "Ack Rejection",
            &display_summary_value(&row.partner_ack_rejection_reason),
        ),
    ];

    rows.push(edi_ack_route_row(
        "Ack Route",
        &row.partner_ack_route,
        edi_can_view_partner_acknowledgments(permissions),
    ));
    rows.push(edi_ack_route_row(
        "Ack Payload",
        &row.partner_ack_payload_route,
        edi_can_view_partner_ack_payload(permissions),
    ));
    rows.push(EdiInspectorRow::text(
        "Ack Audit",
        &display_summary_value(&row.partner_ack_audit_state),
    ));
    rows.push(EdiInspectorRow::text(
        "Ack Issue",
        if edi_partner_acknowledgment_issue(row) {
            "Required"
        } else {
            "None"
        },
    ));

    rows
}

fn edi_ack_route_row(label: &'static str, route: &str, can_view: bool) -> EdiInspectorRow {
    if route.trim().is_empty() || route.trim() == "-" {
        EdiInspectorRow::text(label, "Missing")
    } else if can_view {
        EdiInspectorRow::link(label, "Open", route)
    } else {
        EdiInspectorRow::text(label, "Restricted")
    }
}

fn edi_can_view_partner_acknowledgments(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.read")
        || edi_has_permission(permissions, "search.read")
        || edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
}

fn edi_can_view_partner_ack_payload(permissions: &[String]) -> bool {
    edi_can_view_raw_payload(permissions)
}

fn edi_partner_acknowledgment_issue(row: &EdiTenderRow) -> bool {
    edi_text_has_any(
        &row.partner_ack_state,
        &["missing", "rejected", "failed", "late", "timeout"],
    ) || edi_text_has_any(
        &row.partner_ack_timeout_state,
        &["timed out", "timeout", "late", "expired"],
    ) || edi_text_has_any(&row.partner_ack_rejection_reason, &["rejected", "failed"])
}

fn edi_internal_note_rows(row: &EdiTenderRow, permissions: &[String]) -> Vec<EdiInspectorRow> {
    let can_view = edi_can_view_internal_notes(permissions);
    let can_admin = edi_can_admin_internal_notes(permissions);
    let create_action = edi_internal_note_create_action(row, permissions, "operator_prompt");
    let mut rows = Vec::new();

    if !can_view {
        rows.push(EdiInspectorRow::text("Notes", "Restricted"));
    } else {
        let visible_notes = row
            .internal_notes
            .iter()
            .filter(|note| !note.restricted || can_admin)
            .collect::<Vec<_>>();
        if visible_notes.is_empty() {
            rows.push(EdiInspectorRow::text("Notes", "None"));
        } else {
            for note in visible_notes {
                rows.push(EdiInspectorRow {
                    label: format!("Note {}", note.note_id),
                    value: edi_internal_note_summary(note),
                    href: None,
                    action: None,
                });
                if can_admin
                    && !note.delete_route.trim().is_empty()
                    && note.delete_route.trim() != "-"
                {
                    rows.push(EdiInspectorRow {
                        label: format!("Delete {}", note.note_id),
                        value: note.delete_route.clone(),
                        href: None,
                        action: None,
                    });
                }
            }
        }
    }

    rows.push(EdiInspectorRow::action(
        "Create Note",
        "Add",
        EdiInspectorAction {
            enabled: create_action.enabled,
            route: create_action.route.clone(),
            idempotency_key: create_action.idempotency_key.clone(),
            tender_id: row.tender_id.clone(),
            deadline_token: edi_idempotency_token(&row.status),
            expected_updated_at: edi_tender_action_expected_updated_at(row),
            requires_reason: false,
            requires_change_request: false,
            requires_hold: false,
            requires_owner_assignment: false,
            requires_pricing_review: false,
            requires_capacity_review: false,
            requires_create_load: false,
            requires_link_existing_load: false,
            link_load_id: String::new(),
            requires_mark_duplicate: false,
            duplicate_target_id: String::new(),
            duplicate_reason: String::new(),
            requires_validation_resolution: false,
            validation_issue_code: String::new(),
            validation_field: String::new(),
            validation_reason: String::new(),
            requires_response_retry: false,
            requires_task_creation: false,
            task_title: String::new(),
            task_condition: String::new(),
            requires_internal_note_create: true,
        },
    ));
    rows.push(EdiInspectorRow::text("Note State", create_action.state));
    rows.push(EdiInspectorRow::text(
        "Note Route",
        &format!("{} / {}", create_action.method, create_action.route),
    ));
    rows.push(EdiInspectorRow::text(
        "Note Audit State",
        &display_summary_value(&row.internal_note_audit_state),
    ));
    rows.push(EdiInspectorRow::text(
        "Note Guard",
        &if create_action.blockers.is_empty() {
            "Body required".to_string()
        } else {
            create_action.blockers.join(", ")
        },
    ));
    rows.push(EdiInspectorRow::text(
        "Note Audit",
        &format!(
            "{} / {} / {}",
            create_action.audit_attempt, create_action.audit_success, create_action.audit_delete
        ),
    ));
    rows
}

fn edi_internal_note_summary(note: &EdiTenderInternalNote) -> String {
    format!(
        "{} / {} / {} / {}",
        display_summary_value(&note.created_at),
        display_summary_value(&note.author),
        display_summary_value(&note.visibility),
        display_summary_value(&edi_redact_internal_note_body(&note.body))
    )
}

fn edi_audit_trail_rows(row: &EdiTenderRow) -> Vec<EdiInspectorRow> {
    if row.audit_trail.is_empty() {
        return vec![
            EdiInspectorRow::text("Source", &display_summary_value(&row.source)),
            EdiInspectorRow::text("Last Update", &display_summary_value(&row.updated)),
        ];
    }

    let mut events = row.audit_trail.clone();
    events.sort_by(|left, right| right.timestamp.cmp(&left.timestamp));
    events.iter().map(edi_audit_event_row).collect()
}

fn edi_audit_event_row(event: &EdiTenderAuditEvent) -> EdiInspectorRow {
    let mut parts = vec![
        event.timestamp.clone(),
        format!("actor {}", display_summary_value(&event.actor)),
        format!("route {}", display_summary_value(&event.route)),
        format!("operation {}", display_summary_value(&event.operation)),
        format!(
            "correlation {}",
            display_summary_value(&event.correlation_id)
        ),
        format!("source {}", display_summary_value(&event.source)),
    ];
    if event.detail.trim() != "-" {
        parts.push(format!("detail {}", edi_redact_audit_detail(&event.detail)));
    }

    EdiInspectorRow {
        label: display_summary_value(&event.event),
        value: parts.join(" / "),
        href: None,
        action: None,
    }
}

fn edi_redact_audit_detail(detail: &str) -> String {
    let mut value = edi_redact_raw_payload(detail);
    for marker in ["SECRET", "TOKEN", "PASSWORD", "AUTH"] {
        value = value.replace(marker, "[redacted]");
        value = value.replace(&marker.to_ascii_lowercase(), "[redacted]");
    }
    display_text(value.trim())
}

fn edi_auto_accept_rule_rows(
    row: &EdiTenderRow,
    permissions: &[String],
    accept: &EdiTenderAcceptAction,
) -> Vec<EdiInspectorRow> {
    let mut rows = vec![
        EdiInspectorRow::text(
            "Auto Accept",
            &display_summary_value(&row.auto_accept_execution_state),
        ),
        EdiInspectorRow::text(
            "Auto Accept Guard",
            &edi_auto_accept_guard_value(row, accept),
        ),
    ];

    if row.auto_accept_rule_route.trim().is_empty() || row.auto_accept_rule_route.trim() == "-" {
        rows.push(EdiInspectorRow::text("Rules Route", "Missing"));
    } else if edi_can_manage_auto_accept_rules(permissions) {
        rows.push(EdiInspectorRow::link(
            "Rules Route",
            "Open",
            &row.auto_accept_rule_route,
        ));
    } else {
        rows.push(EdiInspectorRow::text("Rules Route", "Restricted"));
    }

    if row.auto_accept_execution_route.trim().is_empty()
        || row.auto_accept_execution_route.trim() == "-"
    {
        rows.push(EdiInspectorRow::text("Execute Route", "Missing"));
    } else {
        rows.push(EdiInspectorRow::link(
            "Execute Route",
            "Open",
            &row.auto_accept_execution_route,
        ));
    }

    rows.push(EdiInspectorRow::text(
        "Auto Accept Audit",
        &display_summary_value(&row.auto_accept_audit_state),
    ));

    if row.auto_accept_rules.is_empty() {
        rows.push(EdiInspectorRow::text("Auto Accept Rule", "Missing"));
    } else {
        rows.extend(row.auto_accept_rules.iter().map(edi_auto_accept_rule_row));
    }

    rows
}

fn edi_auto_accept_rule_row(rule: &EdiTenderAutoAcceptRule) -> EdiInspectorRow {
    let blocker = if rule.blocking {
        "blocking"
    } else {
        "advisory"
    };
    EdiInspectorRow {
        label: display_summary_value(&rule.category),
        value: format!(
            "{} / {} / {}",
            display_summary_value(&rule.state),
            blocker,
            display_summary_value(&rule.detail)
        ),
        href: None,
        action: None,
    }
}

fn edi_auto_reject_rule_rows(
    row: &EdiTenderRow,
    permissions: &[String],
    reject: &EdiTenderRejectAction,
) -> Vec<EdiInspectorRow> {
    let mut rows = vec![
        EdiInspectorRow::text(
            "Auto Reject",
            &display_summary_value(&row.auto_reject_execution_state),
        ),
        EdiInspectorRow::text(
            "Auto Reject Guard",
            &edi_auto_reject_guard_value(row, reject),
        ),
    ];

    if row.auto_reject_rule_route.trim().is_empty() || row.auto_reject_rule_route.trim() == "-" {
        rows.push(EdiInspectorRow::text("Reject Rules Route", "Missing"));
    } else if edi_can_manage_auto_reject_rules(permissions) {
        rows.push(EdiInspectorRow::link(
            "Reject Rules Route",
            "Open",
            &row.auto_reject_rule_route,
        ));
    } else {
        rows.push(EdiInspectorRow::text("Reject Rules Route", "Restricted"));
    }

    if row.auto_reject_execution_route.trim().is_empty()
        || row.auto_reject_execution_route.trim() == "-"
    {
        rows.push(EdiInspectorRow::text("Reject Execute Route", "Missing"));
    } else {
        rows.push(EdiInspectorRow::link(
            "Reject Execute Route",
            "Open",
            &row.auto_reject_execution_route,
        ));
    }

    rows.push(EdiInspectorRow::text(
        "Auto Reject Reason",
        &display_summary_value(&row.auto_reject_reason_code),
    ));
    rows.push(EdiInspectorRow::text(
        "Auto Reject Audit",
        &display_summary_value(&row.auto_reject_audit_state),
    ));

    if row.auto_reject_rules.is_empty() {
        rows.push(EdiInspectorRow::text("Auto Reject Rule", "Missing"));
    } else {
        rows.extend(row.auto_reject_rules.iter().map(edi_auto_reject_rule_row));
    }

    rows
}

fn edi_auto_reject_rule_row(rule: &EdiTenderAutoRejectRule) -> EdiInspectorRow {
    let blocker = if rule.blocking {
        "blocking"
    } else {
        "advisory"
    };
    EdiInspectorRow {
        label: display_summary_value(&rule.category),
        value: format!(
            "{} / {} / {}",
            display_summary_value(&rule.state),
            blocker,
            display_summary_value(&rule.detail)
        ),
        href: None,
        action: None,
    }
}

fn edi_lane_customer_rule_rows(row: &EdiTenderRow, permissions: &[String]) -> Vec<EdiInspectorRow> {
    let mut rows = vec![
        EdiInspectorRow::text(
            "Handling Rules",
            &display_summary_value(&row.handling_rule_conflict_state),
        ),
        EdiInspectorRow::text("Rule Guard", &edi_handling_rule_guard_value(row)),
    ];

    if row.handling_rule_route.trim().is_empty() || row.handling_rule_route.trim() == "-" {
        rows.push(EdiInspectorRow::text("Rules Route", "Missing"));
    } else if edi_can_manage_tender_handling_rules(permissions) {
        rows.push(EdiInspectorRow::link(
            "Rules Route",
            "Open",
            &row.handling_rule_route,
        ));
    } else {
        rows.push(EdiInspectorRow::text("Rules Route", "Restricted"));
    }

    if row.handling_rule_conflict_route.trim().is_empty()
        || row.handling_rule_conflict_route.trim() == "-"
    {
        rows.push(EdiInspectorRow::text("Conflict Route", "Missing"));
    } else if edi_can_manage_tender_handling_rules(permissions) {
        rows.push(EdiInspectorRow::link(
            "Conflict Route",
            "Open",
            &row.handling_rule_conflict_route,
        ));
    } else {
        rows.push(EdiInspectorRow::text("Conflict Route", "Restricted"));
    }

    rows.push(EdiInspectorRow::text(
        "Rule Audit",
        &display_summary_value(&row.handling_rule_audit_state),
    ));

    if row.handling_rules.is_empty() {
        rows.push(EdiInspectorRow::text("Handling Rule", "Missing"));
    } else {
        rows.extend(row.handling_rules.iter().map(edi_handling_rule_row));
    }

    rows
}

fn edi_handling_rule_row(rule: &EdiTenderHandlingRule) -> EdiInspectorRow {
    let blocker = if rule.blocking {
        "blocking"
    } else {
        "advisory"
    };
    EdiInspectorRow {
        label: format!(
            "{} {}",
            display_summary_value(&rule.scope),
            display_summary_value(&rule.category)
        ),
        value: format!(
            "{} / {} / {} / {}",
            display_summary_value(&rule.state),
            blocker,
            display_summary_value(&rule.action),
            display_summary_value(&rule.detail)
        ),
        href: None,
        action: None,
    }
}

fn edi_handling_rule_guard_value(row: &EdiTenderRow) -> String {
    let blockers = row
        .handling_rules
        .iter()
        .filter(|rule| rule.blocking)
        .map(|rule| display_summary_value(&rule.category))
        .collect::<Vec<_>>();
    if blockers.is_empty() {
        "None".to_string()
    } else {
        blockers.join(", ")
    }
}

fn edi_auto_accept_guard_value(row: &EdiTenderRow, accept: &EdiTenderAcceptAction) -> String {
    let mut blockers = accept
        .blockers
        .iter()
        .map(|blocker| blocker.to_string())
        .collect::<Vec<_>>();
    blockers.extend(row.auto_accept_blockers.iter().cloned());
    blockers.extend(
        row.auto_accept_rules
            .iter()
            .filter(|rule| rule.blocking)
            .map(|rule| display_summary_value(&rule.category)),
    );
    if blockers.is_empty() {
        "None".to_string()
    } else {
        blockers.join(", ")
    }
}

fn edi_auto_reject_guard_value(row: &EdiTenderRow, reject: &EdiTenderRejectAction) -> String {
    let mut blockers = reject
        .blockers
        .iter()
        .map(|blocker| blocker.to_string())
        .collect::<Vec<_>>();
    blockers.extend(
        row.auto_reject_rules
            .iter()
            .filter(|rule| rule.blocking)
            .map(|rule| display_summary_value(&rule.category)),
    );
    if edi_normalize_reject_reason_code(&row.auto_reject_reason_code).is_none() {
        blockers.push("reason".to_string());
    }
    if blockers.is_empty() {
        "None".to_string()
    } else {
        blockers.join(", ")
    }
}

fn edi_can_manage_auto_accept_rules(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.rules")
        || edi_has_permission(permissions, "loads.auto_accept_rules")
        || edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
}

fn edi_can_manage_auto_reject_rules(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.rules")
        || edi_has_permission(permissions, "loads.auto_reject_rules")
        || edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
}

fn edi_can_manage_tender_handling_rules(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.rules")
        || edi_has_permission(permissions, "loads.tender_rules")
        || edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
}

fn edi_tender_action_rows(row: &EdiTenderRow, permissions: &[String]) -> Vec<EdiInspectorRow> {
    let accept = edi_accept_tender_action(row, permissions);
    let accept_blockers = if accept.blockers.is_empty() {
        "None".to_string()
    } else {
        accept.blockers.join(", ")
    };
    let reject = edi_reject_tender_action(row, permissions, "operator_prompt", None);
    let reject_blockers = reject
        .blockers
        .iter()
        .copied()
        .filter(|blocker| *blocker != "reason")
        .collect::<Vec<_>>();
    let reject_guard = if reject_blockers.is_empty() {
        "Reason required".to_string()
    } else {
        reject_blockers.join(", ")
    };
    let version_guard = if edi_tender_version_is_current(row) {
        "Current".to_string()
    } else {
        "version".to_string()
    };
    let cancellation_guard = if edi_tender_cancellation_is_active(row) {
        "canceled".to_string()
    } else {
        "None".to_string()
    };
    let request_change =
        edi_request_change_tender_action(row, permissions, &row.request_change_fields, None);
    let request_change_guard = if request_change.blockers.is_empty() {
        "Fields required".to_string()
    } else {
        request_change.blockers.join(", ")
    };
    let request_change_fields = if row.request_change_fields.is_empty() {
        "-".to_string()
    } else {
        row.request_change_fields.join(", ")
    };
    let mark_duplicate = edi_mark_duplicate_action(row, permissions, None);
    let mark_duplicate_guard = if mark_duplicate.blockers.is_empty() {
        "None".to_string()
    } else {
        mark_duplicate.blockers.join(", ")
    };
    let validation_resolution =
        edi_validation_resolution_action(row, permissions, Some("operator_review"));
    let validation_resolution_guard = if validation_resolution.blockers.is_empty() {
        "None".to_string()
    } else {
        validation_resolution.blockers.join(", ")
    };
    let response_retry = edi_failed_response_retry_action(row, permissions);
    let response_retry_guard = if response_retry.blockers.is_empty() {
        "None".to_string()
    } else {
        response_retry.blockers.join(", ")
    };
    let hold = edi_hold_tender_action(row, permissions, "operator_prompt", &row.owner);
    let hold_guard = if hold.blockers.is_empty() {
        "Reason and owner required".to_string()
    } else {
        hold.blockers.join(", ")
    };
    let assign_owner = edi_assign_owner_action(row, permissions, &row.owner, None);
    let assign_owner_guard = if assign_owner.blockers.is_empty() {
        "Owner required".to_string()
    } else {
        assign_owner.blockers.join(", ")
    };
    let pricing_review = edi_pricing_review_action(row, permissions, Some("operator_review"));
    let pricing_review_guard = if pricing_review.blockers.is_empty() {
        "None".to_string()
    } else {
        pricing_review.blockers.join(", ")
    };
    let capacity_review = edi_capacity_review_action(row, permissions, Some("operator_review"));
    let capacity_review_guard = if capacity_review.blockers.is_empty() {
        "None".to_string()
    } else {
        capacity_review.blockers.join(", ")
    };
    let link_load = edi_link_existing_load_action(row, permissions);
    let link_load_guard = if link_load.blockers.is_empty() {
        "None".to_string()
    } else {
        link_load.blockers.join(", ")
    };
    let create_load = edi_create_load_from_tender_action(row, permissions);
    let create_load_guard = if create_load.blockers.is_empty() {
        "None".to_string()
    } else {
        create_load.blockers.join(", ")
    };
    let task_creation = edi_tender_task_creation_action(row, permissions);
    let task_creation_guard = if task_creation.blockers.is_empty() {
        "None".to_string()
    } else {
        task_creation.blockers.join(", ")
    };

    let lifecycle_actions = edi_tender_legal_next_action_labels(&row.status);
    let lifecycle_actions = if lifecycle_actions.is_empty() {
        "None".to_string()
    } else {
        lifecycle_actions.join(", ")
    };

    let mut rows = vec![
        EdiInspectorRow::action(
            accept.label,
            "Accept",
            EdiInspectorAction {
                enabled: accept.enabled,
                route: accept.route.clone(),
                idempotency_key: accept.idempotency_key.clone(),
                tender_id: row.tender_id.clone(),
                deadline_token: edi_idempotency_token(&row.response_deadline),
                expected_updated_at: edi_tender_action_expected_updated_at(row),
                requires_reason: false,
                requires_change_request: false,
                requires_hold: false,
                requires_owner_assignment: false,
                requires_pricing_review: false,
                requires_capacity_review: false,
                requires_create_load: false,
                requires_link_existing_load: false,
                link_load_id: String::new(),
                requires_mark_duplicate: false,
                duplicate_target_id: String::new(),
                duplicate_reason: String::new(),
                requires_validation_resolution: false,
                validation_issue_code: String::new(),
                validation_field: String::new(),
                validation_reason: String::new(),
                requires_response_retry: false,
                requires_task_creation: false,
                task_title: String::new(),
                task_condition: String::new(),
                requires_internal_note_create: false,
            },
        ),
        EdiInspectorRow::text("Accept State", accept.state),
        EdiInspectorRow::text(
            "Accept Route",
            &format!("{} / {}", accept.method, accept.route),
        ),
        EdiInspectorRow::text("Accept Contract", accept.route_contract),
        EdiInspectorRow::text("Accept Key", &accept.idempotency_key),
        EdiInspectorRow::text("Accept Guard", &accept_blockers),
        EdiInspectorRow::text(
            "Accept Audit",
            &format!(
                "{} / {} / {}",
                accept.audit_attempt, accept.audit_success, accept.audit_failure
            ),
        ),
        EdiInspectorRow::text("Version Guard", &version_guard),
        EdiInspectorRow::text("Cancellation Guard", &cancellation_guard),
        EdiInspectorRow::action(
            reject.label,
            "Reject",
            EdiInspectorAction {
                enabled: reject.enabled,
                route: reject.route.clone(),
                idempotency_key: reject.idempotency_key.clone(),
                tender_id: row.tender_id.clone(),
                deadline_token: edi_idempotency_token(&row.response_deadline),
                expected_updated_at: edi_tender_action_expected_updated_at(row),
                requires_reason: true,
                requires_change_request: false,
                requires_hold: false,
                requires_owner_assignment: false,
                requires_pricing_review: false,
                requires_capacity_review: false,
                requires_create_load: false,
                requires_link_existing_load: false,
                link_load_id: String::new(),
                requires_mark_duplicate: false,
                duplicate_target_id: String::new(),
                duplicate_reason: String::new(),
                requires_validation_resolution: false,
                validation_issue_code: String::new(),
                validation_field: String::new(),
                validation_reason: String::new(),
                requires_response_retry: false,
                requires_task_creation: false,
                task_title: String::new(),
                task_condition: String::new(),
                requires_internal_note_create: false,
            },
        ),
        EdiInspectorRow::text("Reject State", reject.state),
        EdiInspectorRow::text(
            "Reject Route",
            &format!("{} / {}", reject.method, reject.route),
        ),
        EdiInspectorRow::text("Reject Contract", reject.route_contract),
        EdiInspectorRow::text("Reject Reason", "Required"),
        EdiInspectorRow::text("Reject Key", &reject.idempotency_key),
        EdiInspectorRow::text("Reject Guard", &reject_guard),
        EdiInspectorRow::text(
            "Reject Audit",
            &format!(
                "{} / {} / {}",
                reject.audit_attempt, reject.audit_success, reject.audit_failure
            ),
        ),
        EdiInspectorRow::text("Lifecycle State", &row.status),
        EdiInspectorRow::text("Lifecycle Next", &lifecycle_actions),
        EdiInspectorRow::action(
            request_change.label,
            "Request",
            EdiInspectorAction {
                enabled: request_change.enabled,
                route: request_change.route.clone(),
                idempotency_key: request_change.idempotency_key.clone(),
                tender_id: row.tender_id.clone(),
                deadline_token: edi_idempotency_token(&row.response_deadline),
                expected_updated_at: edi_tender_action_expected_updated_at(row),
                requires_reason: false,
                requires_change_request: true,
                requires_hold: false,
                requires_owner_assignment: false,
                requires_pricing_review: false,
                requires_capacity_review: false,
                requires_create_load: false,
                requires_link_existing_load: false,
                link_load_id: String::new(),
                requires_mark_duplicate: false,
                duplicate_target_id: String::new(),
                duplicate_reason: String::new(),
                requires_validation_resolution: false,
                validation_issue_code: String::new(),
                validation_field: String::new(),
                validation_reason: String::new(),
                requires_response_retry: false,
                requires_task_creation: false,
                task_title: String::new(),
                task_condition: String::new(),
                requires_internal_note_create: false,
            },
        ),
        EdiInspectorRow::text("Change State", request_change.state),
        EdiInspectorRow::text(
            "Change Route",
            &format!("{} / {}", request_change.method, request_change.route),
        ),
        EdiInspectorRow::text("Change Fields", &request_change_fields),
        EdiInspectorRow::text("Change Ack", &request_change.ack_state),
        EdiInspectorRow::text("Change Key", &request_change.idempotency_key),
        EdiInspectorRow::text("Change Guard", &request_change_guard),
        EdiInspectorRow::text(
            "Change Audit",
            &format!(
                "{} / {} / {}",
                request_change.audit_attempt,
                request_change.audit_success,
                request_change.audit_failure
            ),
        ),
        EdiInspectorRow::action(
            mark_duplicate.label,
            "Mark",
            EdiInspectorAction {
                enabled: mark_duplicate.enabled,
                route: mark_duplicate.route.clone(),
                idempotency_key: mark_duplicate.idempotency_key.clone(),
                tender_id: row.tender_id.clone(),
                deadline_token: edi_idempotency_token(&row.conflict),
                expected_updated_at: edi_tender_action_expected_updated_at(row),
                requires_reason: false,
                requires_change_request: false,
                requires_hold: false,
                requires_owner_assignment: false,
                requires_pricing_review: false,
                requires_capacity_review: false,
                requires_create_load: false,
                requires_link_existing_load: false,
                link_load_id: String::new(),
                requires_mark_duplicate: true,
                duplicate_target_id: mark_duplicate.target_tender.clone(),
                duplicate_reason: mark_duplicate.reason.clone(),
                requires_validation_resolution: false,
                validation_issue_code: String::new(),
                validation_field: String::new(),
                validation_reason: String::new(),
                requires_response_retry: false,
                requires_task_creation: false,
                task_title: String::new(),
                task_condition: String::new(),
                requires_internal_note_create: false,
            },
        ),
        EdiInspectorRow::text("Duplicate State", mark_duplicate.state),
        EdiInspectorRow::text(
            "Duplicate Route",
            &format!("{} / {}", mark_duplicate.method, mark_duplicate.route),
        ),
        EdiInspectorRow::text("Duplicate Target", &mark_duplicate.target_tender),
        EdiInspectorRow::text("Duplicate Reason", &mark_duplicate.reason),
        EdiInspectorRow::text("Duplicate Conflict", &mark_duplicate.conflict_state),
        EdiInspectorRow::text("Duplicate History", mark_duplicate.history_policy),
        EdiInspectorRow::text("Duplicate Key", &mark_duplicate.idempotency_key),
        EdiInspectorRow::text("Duplicate Guard", &mark_duplicate_guard),
        EdiInspectorRow::text(
            "Duplicate Audit",
            &format!(
                "{} / {} / {}",
                mark_duplicate.audit_attempt,
                mark_duplicate.audit_success,
                mark_duplicate.audit_failure
            ),
        ),
        EdiInspectorRow::action(
            validation_resolution.label,
            "Resolve",
            EdiInspectorAction {
                enabled: validation_resolution.enabled,
                route: validation_resolution.route.clone(),
                idempotency_key: validation_resolution.idempotency_key.clone(),
                tender_id: row.tender_id.clone(),
                deadline_token: edi_idempotency_token(&row.validation),
                expected_updated_at: edi_tender_action_expected_updated_at(row),
                requires_reason: false,
                requires_change_request: false,
                requires_hold: false,
                requires_owner_assignment: false,
                requires_pricing_review: false,
                requires_capacity_review: false,
                requires_create_load: false,
                requires_link_existing_load: false,
                link_load_id: String::new(),
                requires_mark_duplicate: false,
                duplicate_target_id: String::new(),
                duplicate_reason: String::new(),
                requires_validation_resolution: true,
                validation_issue_code: validation_resolution.issue_code.clone(),
                validation_field: validation_resolution.field.clone(),
                validation_reason: validation_resolution.reason.clone(),
                requires_response_retry: false,
                requires_task_creation: false,
                task_title: String::new(),
                task_condition: String::new(),
                requires_internal_note_create: false,
            },
        ),
        EdiInspectorRow::text("Validation Resolution", validation_resolution.state),
        EdiInspectorRow::text(
            "Validation Route",
            &format!(
                "{} / {}",
                validation_resolution.method, validation_resolution.route
            ),
        ),
        EdiInspectorRow::text("Validation Issue", &validation_resolution.issue_code),
        EdiInspectorRow::text("Validation Field", &validation_resolution.field),
        EdiInspectorRow::text("Validation Reason", &validation_resolution.reason),
        EdiInspectorRow::text(
            "Validation Original",
            validation_resolution.original_payload_policy,
        ),
        EdiInspectorRow::text(
            "Validation Accept",
            validation_resolution.accept_eligibility,
        ),
        EdiInspectorRow::text("Validation Key", &validation_resolution.idempotency_key),
        EdiInspectorRow::text("Validation Guard", &validation_resolution_guard),
        EdiInspectorRow::text(
            "Validation Audit",
            &format!(
                "{} / {} / {}",
                validation_resolution.audit_attempt,
                validation_resolution.audit_success,
                validation_resolution.audit_failure
            ),
        ),
        EdiInspectorRow::action(
            response_retry.label,
            "Retry",
            EdiInspectorAction {
                enabled: response_retry.enabled,
                route: response_retry.route.clone(),
                idempotency_key: response_retry.idempotency_key.clone(),
                tender_id: row.tender_id.clone(),
                deadline_token: edi_idempotency_token(&row.edi_api),
                expected_updated_at: edi_tender_action_expected_updated_at(row),
                requires_reason: false,
                requires_change_request: false,
                requires_hold: false,
                requires_owner_assignment: false,
                requires_pricing_review: false,
                requires_capacity_review: false,
                requires_create_load: false,
                requires_link_existing_load: false,
                link_load_id: String::new(),
                requires_mark_duplicate: false,
                duplicate_target_id: String::new(),
                duplicate_reason: String::new(),
                requires_validation_resolution: false,
                validation_issue_code: String::new(),
                validation_field: String::new(),
                validation_reason: String::new(),
                requires_response_retry: true,
                requires_task_creation: false,
                task_title: String::new(),
                task_condition: String::new(),
                requires_internal_note_create: false,
            },
        ),
        EdiInspectorRow::text("Retry Response State", response_retry.state),
        EdiInspectorRow::text(
            "Retry Route",
            &format!("{} / {}", response_retry.method, response_retry.route),
        ),
        EdiInspectorRow::text("Retry State", &response_retry.retry_state),
        EdiInspectorRow::text("Retry Rate Limit", &response_retry.rate_limit_state),
        EdiInspectorRow::text("Retry Last Failure", &response_retry.last_failure),
        EdiInspectorRow::text("Retry Key", &response_retry.idempotency_key),
        EdiInspectorRow::text("Retry Guard", &response_retry_guard),
        EdiInspectorRow::text(
            "Retry Audit",
            &format!(
                "{} / {} / {}",
                response_retry.audit_attempt,
                response_retry.audit_success,
                response_retry.audit_failure
            ),
        ),
        EdiInspectorRow::action(
            hold.label,
            "Hold",
            EdiInspectorAction {
                enabled: hold.enabled,
                route: hold.route.clone(),
                idempotency_key: hold.idempotency_key.clone(),
                tender_id: row.tender_id.clone(),
                deadline_token: edi_idempotency_token(&row.response_deadline),
                expected_updated_at: edi_tender_action_expected_updated_at(row),
                requires_reason: false,
                requires_change_request: false,
                requires_hold: true,
                requires_owner_assignment: false,
                requires_pricing_review: false,
                requires_capacity_review: false,
                requires_create_load: false,
                requires_link_existing_load: false,
                link_load_id: String::new(),
                requires_mark_duplicate: false,
                duplicate_target_id: String::new(),
                duplicate_reason: String::new(),
                requires_validation_resolution: false,
                validation_issue_code: String::new(),
                validation_field: String::new(),
                validation_reason: String::new(),
                requires_response_retry: false,
                requires_task_creation: false,
                task_title: String::new(),
                task_condition: String::new(),
                requires_internal_note_create: false,
            },
        ),
        EdiInspectorRow::text("Hold State", hold.state),
        EdiInspectorRow::text("Hold Route", &format!("{} / {}", hold.method, hold.route)),
        EdiInspectorRow::text("Hold Owner", &display_summary_value(&hold.owner)),
        EdiInspectorRow::text("Hold Deadline", &hold.deadline_risk),
        EdiInspectorRow::text("Hold Release", &hold.release_route),
        EdiInspectorRow::text("Hold Key", &hold.idempotency_key),
        EdiInspectorRow::text("Hold Guard", &hold_guard),
        EdiInspectorRow::text(
            "Hold Audit",
            &format!(
                "{} / {} / {} / {}",
                hold.audit_attempt, hold.audit_success, hold.audit_failure, hold.audit_release
            ),
        ),
        EdiInspectorRow::action(
            assign_owner.label,
            "Assign",
            EdiInspectorAction {
                enabled: assign_owner.enabled,
                route: assign_owner.route.clone(),
                idempotency_key: assign_owner.idempotency_key.clone(),
                tender_id: row.tender_id.clone(),
                deadline_token: edi_idempotency_token(&row.response_deadline),
                expected_updated_at: edi_tender_action_expected_updated_at(row),
                requires_reason: false,
                requires_change_request: false,
                requires_hold: false,
                requires_owner_assignment: true,
                requires_pricing_review: false,
                requires_capacity_review: false,
                requires_create_load: false,
                requires_link_existing_load: false,
                link_load_id: String::new(),
                requires_mark_duplicate: false,
                duplicate_target_id: String::new(),
                duplicate_reason: String::new(),
                requires_validation_resolution: false,
                validation_issue_code: String::new(),
                validation_field: String::new(),
                validation_reason: String::new(),
                requires_response_retry: false,
                requires_task_creation: false,
                task_title: String::new(),
                task_condition: String::new(),
                requires_internal_note_create: false,
            },
        ),
        EdiInspectorRow::text("Owner State", assign_owner.state),
        EdiInspectorRow::text(
            "Owner Route",
            &format!("{} / {}", assign_owner.method, assign_owner.route),
        ),
        EdiInspectorRow::text("Current Owner", &assign_owner.current_owner),
        EdiInspectorRow::text("Next Owner", &assign_owner.next_owner),
        EdiInspectorRow::text("Assignment Actor", &assign_owner.actor),
        EdiInspectorRow::text("Assigned At", &assign_owner.assigned_at),
        EdiInspectorRow::text("Assignment Reason", &assign_owner.reason),
        EdiInspectorRow::text("Owner Notify", &assign_owner.notification_state),
        EdiInspectorRow::text("Owner Key", &assign_owner.idempotency_key),
        EdiInspectorRow::text("Owner Guard", &assign_owner_guard),
        EdiInspectorRow::text(
            "Owner Audit",
            &format!(
                "{} / {} / {}",
                assign_owner.audit_attempt, assign_owner.audit_success, assign_owner.audit_failure
            ),
        ),
        EdiInspectorRow::action(
            pricing_review.label,
            "Review",
            EdiInspectorAction {
                enabled: pricing_review.enabled,
                route: pricing_review.route.clone(),
                idempotency_key: pricing_review.idempotency_key.clone(),
                tender_id: row.tender_id.clone(),
                deadline_token: edi_idempotency_token(&row.response_deadline),
                expected_updated_at: edi_tender_action_expected_updated_at(row),
                requires_reason: false,
                requires_change_request: false,
                requires_hold: false,
                requires_owner_assignment: false,
                requires_pricing_review: true,
                requires_capacity_review: false,
                requires_create_load: false,
                requires_link_existing_load: false,
                link_load_id: String::new(),
                requires_mark_duplicate: false,
                duplicate_target_id: String::new(),
                duplicate_reason: String::new(),
                requires_validation_resolution: false,
                validation_issue_code: String::new(),
                validation_field: String::new(),
                validation_reason: String::new(),
                requires_response_retry: false,
                requires_task_creation: false,
                task_title: String::new(),
                task_condition: String::new(),
                requires_internal_note_create: false,
            },
        ),
        EdiInspectorRow::text("Pricing State", pricing_review.state),
        EdiInspectorRow::text(
            "Pricing Route",
            &format!("{} / {}", pricing_review.method, pricing_review.route),
        ),
        EdiInspectorRow::text("Pricing Queue", &pricing_review.queue),
        EdiInspectorRow::text("Pricing Outcome", &pricing_review.outcome),
        EdiInspectorRow::text("Pricing Notify", &pricing_review.notification_state),
        EdiInspectorRow::text("Pricing Accept", &pricing_review.accept_eligibility),
        EdiInspectorRow::text("Pricing Key", &pricing_review.idempotency_key),
        EdiInspectorRow::text("Pricing Guard", &pricing_review_guard),
        EdiInspectorRow::text(
            "Pricing Audit",
            &format!(
                "{} / {} / {}",
                pricing_review.audit_attempt,
                pricing_review.audit_success,
                pricing_review.audit_resolution
            ),
        ),
        EdiInspectorRow::action(
            capacity_review.label,
            "Review",
            EdiInspectorAction {
                enabled: capacity_review.enabled,
                route: capacity_review.route.clone(),
                idempotency_key: capacity_review.idempotency_key.clone(),
                tender_id: row.tender_id.clone(),
                deadline_token: edi_idempotency_token(&row.capacity),
                expected_updated_at: edi_tender_action_expected_updated_at(row),
                requires_reason: false,
                requires_change_request: false,
                requires_hold: false,
                requires_owner_assignment: false,
                requires_pricing_review: false,
                requires_capacity_review: true,
                requires_create_load: false,
                requires_link_existing_load: false,
                link_load_id: String::new(),
                requires_mark_duplicate: false,
                duplicate_target_id: String::new(),
                duplicate_reason: String::new(),
                requires_validation_resolution: false,
                validation_issue_code: String::new(),
                validation_field: String::new(),
                validation_reason: String::new(),
                requires_response_retry: false,
                requires_task_creation: false,
                task_title: String::new(),
                task_condition: String::new(),
                requires_internal_note_create: false,
            },
        ),
        EdiInspectorRow::text("Capacity Review State", capacity_review.state),
        EdiInspectorRow::text(
            "Capacity Review Route",
            &format!("{} / {}", capacity_review.method, capacity_review.route),
        ),
        EdiInspectorRow::text("Capacity Queue", &capacity_review.queue),
        EdiInspectorRow::text("Capacity Outcome", &capacity_review.outcome),
        EdiInspectorRow::text("Capacity Notify", &capacity_review.notification_state),
        EdiInspectorRow::text("Capacity Accept", &capacity_review.accept_eligibility),
        EdiInspectorRow::text("Capacity Reason", &capacity_review.reason),
        EdiInspectorRow::text("Capacity Key", &capacity_review.idempotency_key),
        EdiInspectorRow::text("Capacity Guard", &capacity_review_guard),
        EdiInspectorRow::text(
            "Capacity Audit",
            &format!(
                "{} / {} / {}",
                capacity_review.audit_attempt,
                capacity_review.audit_success,
                capacity_review.audit_resolution
            ),
        ),
        EdiInspectorRow::action(
            link_load.label,
            "Link",
            EdiInspectorAction {
                enabled: link_load.enabled,
                route: link_load.route.clone(),
                idempotency_key: link_load.idempotency_key.clone(),
                tender_id: row.tender_id.clone(),
                deadline_token: edi_idempotency_token(&row.status),
                expected_updated_at: edi_tender_action_expected_updated_at(row),
                requires_reason: false,
                requires_change_request: false,
                requires_hold: false,
                requires_owner_assignment: false,
                requires_pricing_review: false,
                requires_capacity_review: false,
                requires_create_load: false,
                requires_link_existing_load: true,
                link_load_id: link_load.candidate_load.clone(),
                requires_mark_duplicate: false,
                duplicate_target_id: String::new(),
                duplicate_reason: String::new(),
                requires_validation_resolution: false,
                validation_issue_code: String::new(),
                validation_field: String::new(),
                validation_reason: String::new(),
                requires_response_retry: false,
                requires_task_creation: false,
                task_title: String::new(),
                task_condition: String::new(),
                requires_internal_note_create: false,
            },
        ),
        EdiInspectorRow::text("Link Load State", link_load.state),
        EdiInspectorRow::text(
            "Link Load Route",
            &format!("{} / {}", link_load.method, link_load.route),
        ),
        EdiInspectorRow::text("Link Candidate", &link_load.candidate_load),
        EdiInspectorRow::text("Link Compatibility", &link_load.compatibility_state),
        EdiInspectorRow::text("Link Idempotency", &link_load.idempotency_key),
        EdiInspectorRow::text("Link Audit State", &link_load.audit_state),
        EdiInspectorRow::text("Link Guard", &link_load_guard),
        EdiInspectorRow::text(
            "Link Audit",
            &format!(
                "{} / {} / {}",
                link_load.audit_attempt, link_load.audit_success, link_load.audit_unlink
            ),
        ),
        EdiInspectorRow::action(
            create_load.label,
            "Create",
            EdiInspectorAction {
                enabled: create_load.enabled,
                route: create_load.route.clone(),
                idempotency_key: create_load.idempotency_key.clone(),
                tender_id: row.tender_id.clone(),
                deadline_token: edi_idempotency_token(&row.status),
                expected_updated_at: edi_tender_action_expected_updated_at(row),
                requires_reason: false,
                requires_change_request: false,
                requires_hold: false,
                requires_owner_assignment: false,
                requires_pricing_review: false,
                requires_capacity_review: false,
                requires_create_load: true,
                requires_link_existing_load: false,
                link_load_id: String::new(),
                requires_mark_duplicate: false,
                duplicate_target_id: String::new(),
                duplicate_reason: String::new(),
                requires_validation_resolution: false,
                validation_issue_code: String::new(),
                validation_field: String::new(),
                validation_reason: String::new(),
                requires_response_retry: false,
                requires_task_creation: false,
                task_title: String::new(),
                task_condition: String::new(),
                requires_internal_note_create: false,
            },
        ),
        EdiInspectorRow::text("Create Load State", create_load.state),
        EdiInspectorRow::text(
            "Create Load Route",
            &format!("{} / {}", create_load.method, create_load.route),
        ),
        EdiInspectorRow::text("Load Mapping", &create_load.mapping_state),
        EdiInspectorRow::text("Load Map Summary", &create_load.mapping_summary),
        EdiInspectorRow::text("Load Idempotency", &create_load.idempotency_key),
        EdiInspectorRow::text("Load Audit State", &create_load.audit_state),
        EdiInspectorRow::text("Load Guard", &create_load_guard),
        EdiInspectorRow::text(
            "Load Audit",
            &format!(
                "{} / {} / {}",
                create_load.audit_attempt, create_load.audit_success, create_load.audit_failure
            ),
        ),
        EdiInspectorRow::action(
            task_creation.label,
            "Task",
            EdiInspectorAction {
                enabled: task_creation.enabled,
                route: task_creation.route.clone(),
                idempotency_key: task_creation.idempotency_key.clone(),
                tender_id: row.tender_id.clone(),
                deadline_token: edi_idempotency_token(&row.status),
                expected_updated_at: edi_tender_action_expected_updated_at(row),
                requires_reason: false,
                requires_change_request: false,
                requires_hold: false,
                requires_owner_assignment: false,
                requires_pricing_review: false,
                requires_capacity_review: false,
                requires_create_load: false,
                requires_link_existing_load: false,
                link_load_id: String::new(),
                requires_mark_duplicate: false,
                duplicate_target_id: String::new(),
                duplicate_reason: String::new(),
                requires_validation_resolution: false,
                validation_issue_code: String::new(),
                validation_field: String::new(),
                validation_reason: String::new(),
                requires_response_retry: false,
                requires_task_creation: true,
                task_title: task_creation.payload.title.clone(),
                task_condition: task_creation.condition.clone(),
                requires_internal_note_create: false,
            },
        ),
        EdiInspectorRow::text("Task State", task_creation.state),
        EdiInspectorRow::text(
            "Task Route",
            &format!("{} / {}", task_creation.method, task_creation.route),
        ),
        EdiInspectorRow::text("Task Condition", &task_creation.condition),
        EdiInspectorRow::text("Task Active", &task_creation.active_task_route),
        EdiInspectorRow::text("Task Guard", &task_creation_guard),
        EdiInspectorRow::text(
            "Task Audit",
            &format!(
                "{} / {} / {}",
                task_creation.audit_attempt,
                task_creation.audit_success,
                task_creation.audit_duplicate
            ),
        ),
    ];

    let handling_rule_insert_at = rows
        .iter()
        .position(|action_row| action_row.label == "Accept Audit")
        .map(|index| index + 1)
        .unwrap_or(rows.len());
    rows.splice(
        handling_rule_insert_at..handling_rule_insert_at,
        edi_lane_customer_rule_rows(row, permissions),
    );
    let auto_accept_insert_at = rows
        .iter()
        .position(|action_row| action_row.label == "Reject")
        .unwrap_or(rows.len());
    rows.splice(
        auto_accept_insert_at..auto_accept_insert_at,
        edi_auto_accept_rule_rows(row, permissions, &accept),
    );
    let auto_reject_insert_at = rows
        .iter()
        .position(|action_row| action_row.label == "Lifecycle State")
        .unwrap_or(rows.len());
    rows.splice(
        auto_reject_insert_at..auto_reject_insert_at,
        edi_auto_reject_rule_rows(row, permissions, &reject),
    );

    rows.into_iter()
        .filter(|action_row| edi_tender_action_row_is_lifecycle_legal(action_row, &row.status))
        .collect()
}

fn edi_accept_tender_action(row: &EdiTenderRow, permissions: &[String]) -> EdiTenderAcceptAction {
    let mut blockers = Vec::new();
    let can_accept = edi_can_accept_tender(permissions);

    if !can_accept {
        blockers.push("permission");
    }
    if !edi_accept_deadline_valid(&row.response_deadline) {
        blockers.push("deadline");
    }
    if !edi_tender_lifecycle_transition_allowed(&row.status, "accepted") {
        blockers.push("lifecycle");
    }
    if !edi_accept_clear_state(&row.conflict, &["clear", "none", "-"]) {
        blockers.push("duplicate");
    }
    if !edi_accept_validation_valid(row) {
        blockers.push("validation");
    }
    if !edi_accept_clear_state(&row.pricing, &["ready", "approved", "valid", "clear"]) {
        blockers.push("pricing");
    }
    if !edi_accept_clear_state(&row.capacity, &["ready", "available", "covered", "clear"]) {
        blockers.push("capacity");
    }
    if row.related_load.trim() != "-" && !row.related_load.trim().is_empty() {
        blockers.push("related_load");
    }
    if !edi_tender_version_is_current(row) {
        blockers.push("version");
    }

    let enabled = blockers.is_empty();
    let state = if enabled {
        "Enabled"
    } else if !can_accept {
        "Restricted"
    } else {
        "Blocked"
    };

    EdiTenderAcceptAction {
        label: "Accept",
        state,
        enabled,
        method: "POST",
        route_contract: EDI_TENDER_ACCEPT_ROUTE_CONTRACT,
        route: edi_accept_tender_route(&row.tender_id),
        csrf_header: EDI_TENDER_CSRF_HEADER,
        idempotency_header: EDI_TENDER_IDEMPOTENCY_HEADER,
        idempotency_key: edi_accept_tender_idempotency_key(row),
        audit_attempt: "customer_tender_accept_attempt",
        audit_success: "customer_tender_accepted",
        audit_failure: "customer_tender_accept_failed",
        blockers,
    }
}

fn edi_reject_tender_action(
    row: &EdiTenderRow,
    permissions: &[String],
    reason_code: &str,
    notes: Option<&str>,
) -> EdiTenderRejectAction {
    let mut blockers = Vec::new();
    let can_reject = edi_can_reject_tender(permissions);
    let normalized_reason = edi_normalize_reject_reason_code(reason_code);

    if !can_reject {
        blockers.push("permission");
    }
    if !edi_accept_deadline_valid(&row.response_deadline) {
        blockers.push("deadline");
    }
    if !edi_tender_lifecycle_transition_allowed(&row.status, "rejected") {
        blockers.push("lifecycle");
    }
    if row.related_load.trim() != "-" && !row.related_load.trim().is_empty() {
        blockers.push("related_load");
    }
    if !edi_tender_version_is_current(row) {
        blockers.push("version");
    }
    if normalized_reason.is_none() {
        blockers.push("reason");
    }

    let enabled = blockers.is_empty();
    let state = if enabled {
        "Enabled"
    } else if !can_reject {
        "Restricted"
    } else {
        "Blocked"
    };
    let reason_code = normalized_reason.unwrap_or_else(|| "missing_reason".to_string());
    let deadline_token = edi_idempotency_token(&row.response_deadline);

    EdiTenderRejectAction {
        label: "Reject",
        state,
        enabled,
        method: "POST",
        route_contract: EDI_TENDER_REJECT_ROUTE_CONTRACT,
        route: edi_reject_tender_route(&row.tender_id),
        csrf_header: EDI_TENDER_CSRF_HEADER,
        idempotency_header: EDI_TENDER_IDEMPOTENCY_HEADER,
        idempotency_key: edi_reject_tender_idempotency_key_parts(
            &row.tender_id,
            &reason_code,
            &deadline_token,
        ),
        reason_code: reason_code.clone(),
        safe_notes: edi_reject_safe_notes(notes),
        audit_attempt: "customer_tender_reject_attempt",
        audit_success: "customer_tender_rejected",
        audit_failure: "customer_tender_reject_failed",
        blockers,
    }
}

fn edi_tender_version_is_current(row: &EdiTenderRow) -> bool {
    let tender_version = row.tender_version.trim();
    let current_version = row.current_tender_version.trim();
    let version_mismatch = !["", "-"].contains(&tender_version)
        && !["", "-"].contains(&current_version)
        && tender_version != current_version;
    let superseded = row.superseded_by_tender_id.trim();
    let update_state = row.tender_update_state.to_ascii_lowercase();

    !version_mismatch
        && (superseded.is_empty() || superseded == "-")
        && !update_state.contains("superseded")
        && !update_state.contains("stale")
}

fn edi_tender_cancellation_is_active(row: &EdiTenderRow) -> bool {
    let cancellation_state = row.cancellation_state.to_ascii_lowercase();
    cancellation_state.contains("cancel") || row.status.to_ascii_lowercase().contains("cancel")
}

fn edi_request_change_tender_action(
    row: &EdiTenderRow,
    permissions: &[String],
    requested_fields: &[String],
    notes: Option<&str>,
) -> EdiTenderRequestChangeAction {
    let mut blockers = Vec::new();
    let can_request_change = edi_can_request_change_tender(permissions);
    let normalized_fields =
        edi_request_change_valid_fields(requested_fields, &row.request_change_fields);

    if !can_request_change {
        blockers.push("permission");
    }
    if !row.request_change_supported {
        blockers.push("partner_support");
    }
    if row.request_change_route.trim().is_empty() || row.request_change_route.trim() == "-" {
        blockers.push("route");
    }
    if !edi_accept_deadline_valid(&row.response_deadline) {
        blockers.push("deadline");
    }
    if !edi_accept_status_valid(&row.status) {
        blockers.push("status");
    }
    if normalized_fields.is_empty() {
        blockers.push("fields");
    }

    let enabled = blockers.is_empty();
    let state = if enabled {
        "Enabled"
    } else if !can_request_change {
        "Restricted"
    } else if !row.request_change_supported {
        "Unavailable"
    } else {
        "Blocked"
    };
    let deadline_token = edi_idempotency_token(&row.response_deadline);

    EdiTenderRequestChangeAction {
        label: "Request Change",
        state,
        enabled,
        method: "POST",
        route_contract: "backend-provided tender request-change route",
        route: display_summary_value(&row.request_change_route),
        csrf_header: EDI_TENDER_CSRF_HEADER,
        idempotency_header: EDI_TENDER_IDEMPOTENCY_HEADER,
        idempotency_key: edi_request_change_idempotency_key_parts(
            &row.tender_id,
            &normalized_fields,
            &deadline_token,
        ),
        requested_fields: normalized_fields,
        safe_notes: edi_request_change_safe_notes(notes),
        ack_state: display_summary_value(&row.request_change_ack_state),
        audit_attempt: "customer_tender_request_change_attempt",
        audit_success: "customer_tender_request_change_requested",
        audit_failure: "customer_tender_request_change_failed",
        blockers,
    }
}

fn edi_hold_tender_action(
    row: &EdiTenderRow,
    permissions: &[String],
    reason: &str,
    owner: &str,
) -> EdiTenderHoldAction {
    let mut blockers = Vec::new();
    let can_hold = edi_can_hold_tender(permissions);
    let normalized_reason = edi_normalize_hold_reason(reason);
    let normalized_owner = edi_normalize_hold_owner(owner);

    if !can_hold {
        blockers.push("permission");
    }
    if row.hold_route.trim().is_empty() || row.hold_route.trim() == "-" {
        blockers.push("route");
    }
    if !edi_hold_status_valid(&row.status) {
        blockers.push("status");
    }
    if normalized_reason.is_none() {
        blockers.push("reason");
    }
    if normalized_owner.is_none() {
        blockers.push("owner");
    }

    let enabled = blockers.is_empty();
    let state = if enabled {
        "Enabled"
    } else if !can_hold {
        "Restricted"
    } else if blockers == vec!["route"] {
        "Unavailable"
    } else {
        "Blocked"
    };
    let reason = normalized_reason.unwrap_or_else(|| "missing_reason".to_string());
    let owner = normalized_owner.unwrap_or_else(|| "missing_owner".to_string());
    let deadline_token = edi_idempotency_token(&row.response_deadline);

    EdiTenderHoldAction {
        label: "Hold",
        state,
        enabled,
        method: "POST",
        route_contract: "backend-provided tender hold route",
        route: display_summary_value(&row.hold_route),
        release_route: display_summary_value(&row.hold_release_route),
        csrf_header: EDI_TENDER_CSRF_HEADER,
        idempotency_header: EDI_TENDER_IDEMPOTENCY_HEADER,
        idempotency_key: edi_hold_idempotency_key_parts(
            &row.tender_id,
            &reason,
            &owner,
            &deadline_token,
        ),
        reason,
        owner,
        deadline_risk: edi_hold_deadline_risk(row),
        audit_attempt: "customer_tender_hold_attempt",
        audit_success: "customer_tender_held",
        audit_failure: "customer_tender_hold_failed",
        audit_release: "customer_tender_hold_released",
        blockers,
    }
}

fn edi_assign_owner_action(
    row: &EdiTenderRow,
    permissions: &[String],
    owner: &str,
    reason: Option<&str>,
) -> EdiTenderAssignOwnerAction {
    let mut blockers = Vec::new();
    let can_assign = edi_can_assign_tender_owner(permissions);
    let normalized_owner = edi_normalize_assignment_owner(owner);

    if !can_assign {
        blockers.push("permission");
    }
    if row.assign_owner_route.trim().is_empty() || row.assign_owner_route.trim() == "-" {
        blockers.push("route");
    }
    if normalized_owner.is_none() {
        blockers.push("owner");
    }

    let enabled = blockers.is_empty();
    let state = if enabled {
        "Enabled"
    } else if !can_assign {
        "Restricted"
    } else if blockers == vec!["route"] {
        "Unavailable"
    } else {
        "Blocked"
    };
    let next_owner = normalized_owner.unwrap_or_else(|| "missing_owner".to_string());
    let reason = reason
        .and_then(edi_normalize_assignment_reason)
        .unwrap_or_else(|| "not_provided".to_string());

    EdiTenderAssignOwnerAction {
        label: "Assign Owner",
        state,
        enabled,
        method: "POST",
        route_contract: "backend-provided tender owner assignment route",
        route: display_summary_value(&row.assign_owner_route),
        csrf_header: EDI_TENDER_CSRF_HEADER,
        idempotency_header: EDI_TENDER_IDEMPOTENCY_HEADER,
        idempotency_key: edi_assign_owner_idempotency_key_parts(
            &row.tender_id,
            &next_owner,
            &reason,
        ),
        current_owner: display_summary_value(&row.owner),
        next_owner,
        reason,
        actor: display_summary_value(&row.owner_assignment_actor),
        assigned_at: display_summary_value(&row.owner_assignment_at),
        notification_state: display_summary_value(&row.owner_notification_state),
        audit_attempt: "customer_tender_owner_assign_attempt",
        audit_success: "customer_tender_owner_assigned",
        audit_failure: "customer_tender_owner_assign_failed",
        blockers,
    }
}

fn edi_pricing_review_action(
    row: &EdiTenderRow,
    permissions: &[String],
    reason: Option<&str>,
) -> EdiTenderPricingReviewAction {
    let mut blockers = Vec::new();
    let can_review = edi_can_request_pricing_review(permissions);

    if !can_review {
        blockers.push("permission");
    }
    if row.pricing_review_route.trim().is_empty() || row.pricing_review_route.trim() == "-" {
        blockers.push("route");
    }
    if !edi_text_has_any(&row.pricing, &["required", "review", "blocked", "pending"]) {
        blockers.push("pricing");
    }

    let enabled = blockers.is_empty();
    let state = if enabled {
        "Enabled"
    } else if !can_review {
        "Restricted"
    } else if blockers == vec!["route"] {
        "Unavailable"
    } else {
        "Blocked"
    };
    let queue = display_summary_value(&row.pricing_review_queue);
    let reason = reason
        .map(edi_idempotency_token)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "not-provided".to_string());
    let pricing_token = edi_idempotency_token(&row.pricing);
    let queue_token = edi_idempotency_token(&queue);

    EdiTenderPricingReviewAction {
        label: "Pricing Review",
        state,
        enabled,
        method: "POST",
        route: display_summary_value(&row.pricing_review_route),
        csrf_header: EDI_TENDER_CSRF_HEADER,
        idempotency_header: EDI_TENDER_IDEMPOTENCY_HEADER,
        idempotency_key: format!(
            "edi-tender:{}:pricing-review:{pricing_token}:{queue_token}:{reason}",
            row.tender_id
        ),
        queue,
        reason: reason.replace('-', "_"),
        outcome: display_summary_value(&row.pricing_review_outcome),
        notification_state: display_summary_value(&row.pricing_notification_state),
        accept_eligibility: if enabled {
            "Blocked: pricing".to_string()
        } else {
            "Not blocked".to_string()
        },
        audit_attempt: "customer_tender_pricing_review_attempt",
        audit_success: "customer_tender_pricing_review_requested",
        audit_resolution: "customer_tender_pricing_review_resolved",
        blockers,
    }
}

fn edi_capacity_review_action(
    row: &EdiTenderRow,
    permissions: &[String],
    reason: Option<&str>,
) -> EdiTenderCapacityReviewAction {
    let mut blockers = Vec::new();
    let can_review = edi_can_request_capacity_review(permissions);

    if !can_review {
        blockers.push("permission");
    }
    if row.capacity_review_route.trim().is_empty() || row.capacity_review_route.trim() == "-" {
        blockers.push("route");
    }
    if !edi_text_has_any(
        &row.capacity,
        &["required", "review", "blocked", "pending", "needs"],
    ) {
        blockers.push("capacity");
    }

    let enabled = blockers.is_empty();
    let state = if enabled {
        "Enabled"
    } else if !can_review {
        "Restricted"
    } else if blockers == vec!["route"] {
        "Unavailable"
    } else {
        "Blocked"
    };
    let queue = display_summary_value(&row.capacity_review_queue);
    let reason = reason
        .map(edi_idempotency_token)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "not-provided".to_string());
    let capacity_token = edi_idempotency_token(&row.capacity);
    let queue_token = edi_idempotency_token(&queue);

    EdiTenderCapacityReviewAction {
        label: "Capacity Review",
        state,
        enabled,
        method: "POST",
        route: display_summary_value(&row.capacity_review_route),
        csrf_header: EDI_TENDER_CSRF_HEADER,
        idempotency_header: EDI_TENDER_IDEMPOTENCY_HEADER,
        idempotency_key: format!(
            "edi-tender:{}:capacity-review:{capacity_token}:{queue_token}:{reason}",
            row.tender_id
        ),
        queue,
        reason: reason.replace('-', "_"),
        outcome: display_summary_value(&row.capacity_review_outcome),
        notification_state: display_summary_value(&row.capacity_notification_state),
        accept_eligibility: if enabled {
            "Blocked: capacity".to_string()
        } else {
            "Not blocked".to_string()
        },
        audit_attempt: "customer_tender_capacity_review_attempt",
        audit_success: "customer_tender_capacity_review_requested",
        audit_resolution: "customer_tender_capacity_review_resolved",
        blockers,
    }
}

fn edi_link_existing_load_action(
    row: &EdiTenderRow,
    permissions: &[String],
) -> EdiTenderLinkExistingLoadAction {
    let mut blockers = Vec::new();
    let can_link = edi_can_link_existing_load(permissions);

    if !can_link {
        blockers.push("permission");
    }
    if row.link_existing_load_route.trim().is_empty() || row.link_existing_load_route.trim() == "-"
    {
        blockers.push("route");
    }
    if row.link_existing_load_candidate.trim().is_empty()
        || row.link_existing_load_candidate.trim() == "-"
    {
        blockers.push("candidate");
    }
    if !edi_text_has_any(&row.status, &["accepted"]) {
        blockers.push("status");
    }
    if row.related_load.trim() != "-" && !row.related_load.trim().is_empty() {
        blockers.push("related_load");
    }
    if !edi_link_existing_load_compatible(&row.link_existing_load_state) {
        blockers.push("compatibility");
    }

    let enabled = blockers.is_empty();
    let state = if enabled {
        "Enabled"
    } else if !can_link {
        "Restricted"
    } else if blockers == vec!["route"] {
        "Unavailable"
    } else {
        "Blocked"
    };

    EdiTenderLinkExistingLoadAction {
        label: "Link Load",
        state,
        enabled,
        method: "POST",
        route: display_summary_value(&row.link_existing_load_route),
        csrf_header: EDI_TENDER_CSRF_HEADER,
        idempotency_header: EDI_TENDER_IDEMPOTENCY_HEADER,
        idempotency_key: edi_link_existing_load_idempotency_key(row),
        candidate_load: display_summary_value(&row.link_existing_load_candidate),
        compatibility_state: display_summary_value(&row.link_existing_load_state),
        audit_state: display_summary_value(&row.link_existing_load_audit_state),
        audit_attempt: "customer_tender_load_link_attempt",
        audit_success: "customer_tender_load_linked",
        audit_unlink: "customer_tender_load_unlinked",
        blockers,
    }
}

fn edi_mark_duplicate_action(
    row: &EdiTenderRow,
    permissions: &[String],
    reason: Option<&str>,
) -> EdiTenderMarkDuplicateAction {
    let mut blockers = Vec::new();
    let can_mark = edi_can_resolve_duplicate_conflict(permissions);
    let route = display_summary_value(&row.duplicate_resolution_route);
    let target = row
        .duplicate_candidates
        .first()
        .map(|candidate| display_summary_value(&candidate.tender_id))
        .unwrap_or_else(|| "-".to_string());
    let normalized_reason = reason
        .map(edi_idempotency_token)
        .filter(|value| !value.is_empty())
        .map(|value| value.replace('-', " "));
    let reason_value = if target != "-" {
        "target_match".to_string()
    } else {
        normalized_reason.unwrap_or_else(|| "target_or_reason".to_string())
    };

    if !can_mark {
        blockers.push("permission");
    }
    if route.trim().is_empty() || route.trim() == "-" {
        blockers.push("route");
    }
    if !edi_text_has_any(&row.conflict, &["duplicate", "conflict"]) {
        blockers.push("conflict");
    }
    if target == "-" && reason_value == "target_or_reason" {
        blockers.push("target_or_reason");
    }

    let enabled = blockers.is_empty();
    let state = if enabled {
        "Enabled"
    } else if !can_mark {
        "Restricted"
    } else if blockers == vec!["route"] {
        "Unavailable"
    } else {
        "Blocked"
    };
    EdiTenderMarkDuplicateAction {
        label: "Mark Duplicate",
        state,
        enabled,
        method: "POST",
        route,
        csrf_header: EDI_TENDER_CSRF_HEADER,
        idempotency_header: EDI_TENDER_IDEMPOTENCY_HEADER,
        idempotency_key: edi_mark_duplicate_idempotency_key(row, &target, &reason_value),
        target_tender: target,
        reason: reason_value,
        conflict_state: display_summary_value(&row.conflict),
        history_policy: "Preserve source tender, duplicate candidate, audit, and payload history",
        audit_attempt: "customer_tender_duplicate_mark_attempt",
        audit_success: "customer_tender_marked_duplicate",
        audit_failure: "customer_tender_duplicate_mark_failed",
        blockers,
    }
}

fn edi_validation_resolution_action(
    row: &EdiTenderRow,
    permissions: &[String],
    reason: Option<&str>,
) -> EdiTenderValidationResolutionAction {
    let mut blockers = Vec::new();
    let can_resolve = edi_can_correct_validation_errors(permissions);
    let issue = row
        .validation_errors
        .iter()
        .find(|issue| issue.correction_route.trim() != "-")
        .or_else(|| row.validation_errors.first());
    let has_validation_exception = issue.is_some()
        || edi_text_has_any(&row.validation, &["failed", "invalid", "error", "blocked"]);
    let route = issue
        .map(|issue| display_summary_value(&issue.correction_route))
        .unwrap_or_else(empty_value);
    let issue_code = issue
        .map(|issue| display_summary_value(&issue.code))
        .unwrap_or_else(empty_value);
    let field = issue
        .map(|issue| display_summary_value(&issue.field))
        .unwrap_or_else(empty_value);
    let reason = reason
        .and_then(edi_normalize_assignment_reason)
        .unwrap_or_else(empty_value);

    if !can_resolve {
        blockers.push("permission");
    }
    if !has_validation_exception {
        blockers.push("validation");
    }
    if has_validation_exception && (route.trim().is_empty() || route.trim() == "-") {
        blockers.push("route");
    }
    if reason.trim().is_empty() || reason.trim() == "-" {
        blockers.push("reason");
    }

    let enabled = blockers.is_empty();
    let state = if enabled {
        "Enabled"
    } else if !can_resolve {
        "Restricted"
    } else if blockers == vec!["route"] {
        "Unavailable"
    } else {
        "Blocked"
    };

    EdiTenderValidationResolutionAction {
        label: "Resolve Validation",
        state,
        enabled,
        method: "POST",
        route,
        csrf_header: EDI_TENDER_CSRF_HEADER,
        idempotency_header: EDI_TENDER_IDEMPOTENCY_HEADER,
        idempotency_key: edi_validation_resolution_idempotency_key(
            row,
            &issue_code,
            &field,
            &reason,
        ),
        issue_code,
        field,
        reason,
        original_payload_policy: "Preserve original payload values",
        accept_eligibility: "Recalculate after resolution",
        audit_attempt: "customer_tender_validation_resolve_attempt",
        audit_success: "customer_tender_validation_resolved",
        audit_failure: "customer_tender_validation_resolve_failed",
        blockers,
    }
}

fn edi_failed_response_retry_action(
    row: &EdiTenderRow,
    permissions: &[String],
) -> EdiTenderFailedResponseRetryAction {
    let mut blockers = Vec::new();
    let can_retry = edi_can_retry_failed_response(permissions);

    if !can_retry {
        blockers.push("permission");
    }
    if row.response_retry_route.trim().is_empty() || row.response_retry_route.trim() == "-" {
        blockers.push("route");
    }
    if !edi_failed_response_retry_state_valid(&row.edi_api) {
        blockers.push("response");
    }
    if !edi_accept_validation_valid(row) {
        blockers.push("validation");
    }
    if edi_response_retry_rate_limited(&row.response_retry_rate_limit_state) {
        blockers.push("rate_limit");
    }

    let enabled = blockers.is_empty();
    let state = if enabled {
        "Enabled"
    } else if !can_retry {
        "Restricted"
    } else if blockers == vec!["route"] {
        "Unavailable"
    } else {
        "Blocked"
    };

    EdiTenderFailedResponseRetryAction {
        label: "Retry Response",
        state,
        enabled,
        method: "POST",
        route: display_summary_value(&row.response_retry_route),
        csrf_header: EDI_TENDER_CSRF_HEADER,
        idempotency_header: EDI_TENDER_IDEMPOTENCY_HEADER,
        idempotency_key: edi_failed_response_retry_idempotency_key(row),
        retry_state: display_summary_value(&row.response_retry_state),
        rate_limit_state: display_summary_value(&row.response_retry_rate_limit_state),
        last_failure: edi_redact_audit_detail(&row.response_retry_last_failure),
        audit_attempt: "customer_tender_response_retry_attempt",
        audit_success: "customer_tender_response_retry_queued",
        audit_failure: "customer_tender_response_retry_failed",
        blockers,
    }
}

fn edi_tender_task_creation_action(
    row: &EdiTenderRow,
    permissions: &[String],
) -> EdiTenderTaskCreationAction {
    let mut blockers = Vec::new();
    let condition = edi_tender_task_condition(row).unwrap_or_else(|| "none".to_string());
    let can_create_task = edi_can_create_tender_task(permissions);

    if !can_create_task {
        blockers.push("permission");
    }
    if condition == "none" {
        blockers.push("condition");
    }
    if row.task_creation_route.trim().is_empty() || row.task_creation_route.trim() == "-" {
        blockers.push("route");
    }
    if edi_tender_has_active_task_for_condition(row, &condition) {
        blockers.push("active_task");
    }

    let enabled = blockers.is_empty();
    let state = if enabled {
        "Enabled"
    } else if !can_create_task {
        "Restricted"
    } else if blockers.iter().any(|blocker| *blocker == "active_task") {
        "Duplicate"
    } else if blockers == vec!["route"] {
        "Unavailable"
    } else {
        "Blocked"
    };
    let route =
        if row.task_creation_route.trim().is_empty() || row.task_creation_route.trim() == "-" {
            EDI_TENDER_TASK_CREATE_ROUTE.to_string()
        } else {
            display_summary_value(&row.task_creation_route)
        };
    let payload = edi_tender_task_creation_payload(row, &condition);

    EdiTenderTaskCreationAction {
        label: "Create Task",
        state,
        enabled,
        method: "POST",
        route,
        csrf_header: "x-sabertms-csrf: dashboard.v1",
        idempotency_header: EDI_TENDER_IDEMPOTENCY_HEADER,
        idempotency_key: edi_tender_task_creation_idempotency_key(row, &condition),
        condition,
        active_task_route: display_summary_value(&row.active_task_route),
        audit_state: display_summary_value(&row.task_creation_audit_state),
        payload,
        audit_attempt: "edi_tender_task_create_attempt",
        audit_success: "edi_tender_task_created",
        audit_duplicate: "edi_tender_task_duplicate_prevented",
        blockers,
    }
}

fn edi_internal_note_create_action(
    row: &EdiTenderRow,
    permissions: &[String],
    body: &str,
) -> EdiTenderInternalNoteCreateAction {
    let safe_body = edi_internal_note_safe_body(body);
    let mut blockers = Vec::new();
    let can_create = edi_can_create_internal_note(permissions);

    if !can_create {
        blockers.push("permission");
    }
    if safe_body == "-" {
        blockers.push("body");
    }
    if row.internal_note_create_route.trim().is_empty()
        || row.internal_note_create_route.trim() == "-"
    {
        blockers.push("route");
    }

    let enabled = blockers.is_empty();
    let state = if enabled {
        "Enabled"
    } else if !can_create {
        "Restricted"
    } else if blockers == vec!["route"] {
        "Unavailable"
    } else {
        "Blocked"
    };

    EdiTenderInternalNoteCreateAction {
        label: "Add Note",
        state,
        enabled,
        method: "POST",
        route: display_summary_value(&row.internal_note_create_route),
        csrf_header: EDI_TENDER_CSRF_HEADER,
        idempotency_header: EDI_TENDER_IDEMPOTENCY_HEADER,
        idempotency_key: edi_internal_note_idempotency_key_parts(&row.tender_id, &safe_body),
        safe_body,
        audit_attempt: "edi_tender_note_create_attempt",
        audit_success: "edi_tender_note_created",
        audit_delete: "edi_tender_note_deleted",
        blockers,
    }
}

fn edi_create_load_from_tender_action(
    row: &EdiTenderRow,
    permissions: &[String],
) -> EdiTenderCreateLoadAction {
    let mut blockers = Vec::new();
    let can_create = edi_can_create_load_from_tender(permissions);

    if !can_create {
        blockers.push("permission");
    }
    if row.load_creation_route.trim().is_empty() || row.load_creation_route.trim() == "-" {
        blockers.push("route");
    }
    if !edi_text_has_any(&row.status, &["accepted"]) {
        blockers.push("status");
    }
    if row.related_load.trim() != "-" && !row.related_load.trim().is_empty() {
        blockers.push("related_load");
    }

    let enabled = blockers.is_empty();
    let state = if enabled {
        "Enabled"
    } else if !can_create {
        "Restricted"
    } else if blockers == vec!["route"] {
        "Unavailable"
    } else {
        "Blocked"
    };

    EdiTenderCreateLoadAction {
        label: "Create Load",
        state,
        enabled,
        method: "POST",
        route: display_summary_value(&row.load_creation_route),
        csrf_header: EDI_TENDER_CSRF_HEADER,
        idempotency_header: EDI_TENDER_IDEMPOTENCY_HEADER,
        idempotency_key: edi_create_load_idempotency_key(row),
        mapping_state: display_summary_value(&row.load_creation_mapping_state),
        mapping_summary: edi_create_load_mapping_summary(row),
        audit_state: display_summary_value(&row.load_creation_audit_state),
        audit_attempt: "customer_tender_load_create_attempt",
        audit_success: "customer_tender_load_created",
        audit_failure: "customer_tender_load_create_failed",
        blockers,
    }
}

fn edi_can_create_load_from_tender(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.load_creation")
        || edi_can_accept_tender(permissions)
}

fn edi_can_accept_tender(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.accept")
        || edi_has_permission(permissions, "loads.create")
        || edi_has_permission(permissions, "search.loads")
}

fn edi_can_request_change_tender(permissions: &[String]) -> bool {
    edi_can_accept_tender(permissions) || edi_has_permission(permissions, "loads.update")
}

fn edi_can_hold_tender(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.hold")
        || edi_has_permission(permissions, "loads.update")
        || edi_can_accept_tender(permissions)
}

fn edi_can_assign_tender_owner(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.assign")
        || edi_has_permission(permissions, "loads.update")
        || edi_can_accept_tender(permissions)
}

fn edi_can_link_existing_load(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.update") || edi_can_accept_tender(permissions)
}

fn edi_can_retry_failed_response(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.retry")
        || edi_has_permission(permissions, "loads.update")
        || edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "edi.retry")
}

fn edi_can_create_tender_task(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "tasks.create")
        || edi_has_permission(permissions, "tasks.admin")
        || edi_has_permission(permissions, "search.admin")
}

fn edi_can_view_internal_notes(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.notes")
        || edi_has_permission(permissions, "edi.notes")
        || edi_has_permission(permissions, "loads.update")
}

fn edi_can_create_internal_note(permissions: &[String]) -> bool {
    edi_can_view_internal_notes(permissions)
}

fn edi_can_admin_internal_notes(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.admin")
        || edi_has_permission(permissions, "search.admin")
        || edi_has_permission(permissions, "edi.notes.admin")
}

fn edi_can_reject_tender(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.reject") || edi_can_accept_tender(permissions)
}

fn edi_hold_status_valid(status: &str) -> bool {
    !edi_text_has_any(status, &["accepted", "rejected", "canceled", "cancelled"])
}

fn edi_normalize_hold_reason(reason: &str) -> Option<String> {
    edi_normalize_assignment_reason(reason)
}

fn edi_normalize_hold_owner(owner: &str) -> Option<String> {
    let owner = owner.trim();
    if owner.is_empty() || owner == "-" {
        None
    } else {
        Some(edi_redact_audit_detail(owner))
    }
}

fn edi_normalize_assignment_owner(owner: &str) -> Option<String> {
    edi_normalize_hold_owner(owner)
}

fn edi_normalize_assignment_reason(reason: &str) -> Option<String> {
    let reason = edi_redact_audit_detail(reason);
    if reason.trim().is_empty() || reason.trim() == "-" {
        None
    } else {
        Some(reason)
    }
}

fn edi_normalize_pricing_review_reason(reason: &str) -> Option<String> {
    edi_normalize_assignment_reason(reason)
}

fn edi_normalize_capacity_review_reason(reason: &str) -> Option<String> {
    edi_normalize_assignment_reason(reason)
}

fn edi_hold_deadline_risk(row: &EdiTenderRow) -> String {
    if row.time_remaining.trim().is_empty() || row.time_remaining.trim() == "-" {
        format!("Visible: {}", display_summary_value(&row.response_deadline))
    } else {
        format!("Visible: {}", display_summary_value(&row.time_remaining))
    }
}

fn normalize_edi_field_token(value: &str) -> String {
    value
        .trim()
        .chars()
        .filter_map(|ch| {
            if ch.is_ascii_alphanumeric() {
                Some(ch.to_ascii_lowercase())
            } else if ch == '_' || ch == '-' || ch.is_ascii_whitespace() {
                Some('_')
            } else {
                None
            }
        })
        .collect::<String>()
        .trim_matches('_')
        .to_string()
}

fn edi_request_change_valid_fields(requested: &[String], allowed: &[String]) -> Vec<String> {
    let allowed = allowed
        .iter()
        .map(|field| normalize_edi_field_token(field))
        .collect::<Vec<_>>();
    requested
        .iter()
        .map(|field| normalize_edi_field_token(field))
        .filter(|field| !field.is_empty() && allowed.iter().any(|allowed| allowed == field))
        .fold(Vec::<String>::new(), |mut fields, field| {
            if !fields.contains(&field) {
                fields.push(field);
            }
            fields
        })
}

fn edi_normalize_request_change_fields(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(normalize_edi_field_token)
        .filter(|field| !field.is_empty())
        .collect()
}

fn edi_accept_tender_route(tender_id: &str) -> String {
    format!(
        "{}/{}/accept",
        EDI_TENDER_TABLE_ROUTE,
        tender_id.trim().trim_matches('/')
    )
}

fn edi_reject_tender_route(tender_id: &str) -> String {
    format!(
        "{}/{}/reject",
        EDI_TENDER_TABLE_ROUTE,
        tender_id.trim().trim_matches('/')
    )
}

fn edi_accept_tender_idempotency_key(row: &EdiTenderRow) -> String {
    format!(
        "edi-tender:{}:accept:{}",
        row.tender_id.trim(),
        edi_idempotency_token(&row.response_deadline)
    )
}

fn edi_reject_tender_idempotency_key_parts(
    tender_id: &str,
    reason_code: &str,
    deadline_token: &str,
) -> String {
    format!(
        "edi-tender:{}:reject:{}:{}",
        tender_id.trim(),
        edi_idempotency_token(reason_code),
        deadline_token
    )
}

fn edi_request_change_idempotency_key_parts(
    tender_id: &str,
    requested_fields: &[String],
    deadline_token: &str,
) -> String {
    let field_token = if requested_fields.is_empty() {
        "missing-fields".to_string()
    } else {
        requested_fields
            .iter()
            .map(|field| edi_idempotency_token(field))
            .collect::<Vec<_>>()
            .join("-")
    };
    format!(
        "edi-tender:{}:request-change:{}:{}",
        tender_id.trim(),
        field_token,
        deadline_token
    )
}

fn edi_hold_idempotency_key_parts(
    tender_id: &str,
    reason: &str,
    owner: &str,
    deadline_token: &str,
) -> String {
    format!(
        "edi-tender:{}:hold:{}:{}:{}",
        tender_id.trim(),
        edi_idempotency_token(reason),
        edi_idempotency_token(owner),
        deadline_token
    )
}

fn edi_assign_owner_idempotency_key_parts(tender_id: &str, owner: &str, reason: &str) -> String {
    format!(
        "edi-tender:{}:assign-owner:{}:{}",
        tender_id.trim(),
        edi_idempotency_token(owner),
        edi_idempotency_token(reason)
    )
}

fn edi_pricing_review_idempotency_key_parts(
    tender_id: &str,
    pricing_token: &str,
    reason: &str,
) -> String {
    format!(
        "edi-tender:{}:pricing-review:{}:ad-hoc:{}",
        tender_id.trim(),
        edi_idempotency_token(pricing_token),
        edi_idempotency_token(reason)
    )
}

fn edi_capacity_review_idempotency_key_parts(
    tender_id: &str,
    capacity_token: &str,
    reason: &str,
) -> String {
    format!(
        "edi-tender:{}:capacity-review:{}:ad-hoc:{}",
        tender_id.trim(),
        edi_idempotency_token(capacity_token),
        edi_idempotency_token(reason)
    )
}

fn edi_create_load_idempotency_key(row: &EdiTenderRow) -> String {
    format!(
        "edi-tender:{}:create-load:{}:{}:{}:{}",
        row.tender_id.trim(),
        edi_create_load_token(&row.status),
        edi_create_load_token(&row.origin),
        edi_create_load_token(&row.destination),
        edi_create_load_token(&row.reference_text)
    )
}

fn edi_link_existing_load_idempotency_key(row: &EdiTenderRow) -> String {
    format!(
        "edi-tender:{}:link-load:{}:{}:{}:{}:{}",
        row.tender_id.trim(),
        edi_create_load_token(&row.link_existing_load_candidate),
        edi_create_load_token(&row.status),
        edi_create_load_token(&row.origin),
        edi_create_load_token(&row.destination),
        edi_create_load_token(&row.reference_text)
    )
}

fn edi_mark_duplicate_idempotency_key(
    row: &EdiTenderRow,
    target_tender: &str,
    reason: &str,
) -> String {
    let decision_token = if target_tender.trim() == "-" || target_tender.trim().is_empty() {
        edi_create_load_token(reason)
    } else {
        edi_create_load_token(target_tender)
    };
    format!(
        "edi-tender:{}:mark-duplicate:{}:{}",
        row.tender_id.trim(),
        decision_token,
        edi_create_load_token(&row.conflict)
    )
}

fn edi_validation_resolution_idempotency_key(
    row: &EdiTenderRow,
    issue_code: &str,
    field: &str,
    reason: &str,
) -> String {
    format!(
        "edi-tender:{}:resolve-validation:{}:{}:{}",
        row.tender_id.trim(),
        edi_create_load_token(issue_code),
        edi_create_load_token(field),
        edi_create_load_token(reason)
    )
}

fn edi_failed_response_retry_idempotency_key(row: &EdiTenderRow) -> String {
    format!(
        "edi-tender:{}:retry-response:{}:{}",
        row.tender_id.trim(),
        edi_create_load_token(&row.edi_api),
        edi_create_load_token(&row.response_retry_state)
    )
}

fn edi_tender_task_condition(row: &EdiTenderRow) -> Option<String> {
    [
        (
            "pricing_required",
            edi_text_has_any(&row.pricing, &["needs", "required", "review"]),
        ),
        (
            "capacity_required",
            edi_text_has_any(&row.capacity, &["needs", "required", "review"]),
        ),
        (
            "expiring_soon",
            edi_text_has_any(&row.time_remaining, &["m", "h"])
                && !edi_text_has_any(&row.time_remaining, &["expired"]),
        ),
        (
            "validation_failed",
            edi_text_has_any(&row.validation, &["failed", "invalid", "error"]),
        ),
        (
            "duplicate_conflict",
            !edi_text_has_any(&row.conflict, &["clear", "none", "-"]),
        ),
        (
            "failed_response",
            edi_text_has_any(&row.edi_api, &["failed", "error", "response failed"]),
        ),
        (
            "partner_rejection",
            edi_text_has_any(&row.edi_api, &["partner rejected", "rejected response"]),
        ),
        (
            "cancellation_review",
            edi_text_has_any(&row.status, &["cancel", "cancellation"]),
        ),
    ]
    .into_iter()
    .find_map(|(condition, active)| active.then(|| condition.to_string()))
}

fn edi_tender_task_creation_payload(
    row: &EdiTenderRow,
    condition: &str,
) -> EdiTenderTaskCreationPayload {
    EdiTenderTaskCreationPayload {
        title: format!(
            "EDI tender {}: {}",
            row.tender_id.trim(),
            edi_tender_task_condition_label(condition)
        ),
        source_record_kind: "edi_tender".to_string(),
        source_record_id: row.tender_id.trim().to_string(),
        source_condition: condition.to_string(),
    }
}

fn edi_tender_task_condition_label(condition: &str) -> &'static str {
    match condition {
        "pricing_required" => "Pricing required",
        "capacity_required" => "Capacity required",
        "expiring_soon" => "Expiring soon",
        "validation_failed" => "Validation failed",
        "duplicate_conflict" => "Duplicate conflict",
        "failed_response" => "Failed response",
        "partner_rejection" => "Partner rejection",
        "cancellation_review" => "Cancellation review",
        _ => "Review required",
    }
}

fn edi_tender_has_active_task_for_condition(row: &EdiTenderRow, condition: &str) -> bool {
    let active_route = row.active_task_route.trim();
    if active_route.is_empty() || active_route == "-" {
        return false;
    }
    normalize_edi_condition_token(&row.active_task_condition) == condition
}

fn edi_tender_task_creation_idempotency_key(row: &EdiTenderRow, condition: &str) -> String {
    format!(
        "edi-tender:{}:create-task:{}",
        row.tender_id.trim(),
        edi_create_load_token(condition)
    )
}

fn edi_internal_note_safe_body(body: &str) -> String {
    let redacted = edi_redact_internal_note_body(&body.replace(['\r', '\n'], " "));
    if redacted.trim().is_empty() || redacted.trim() == "-" {
        "-".to_string()
    } else {
        redacted.chars().take(500).collect()
    }
}

fn edi_redact_internal_note_body(body: &str) -> String {
    let redacted = edi_redact_audit_detail(body);
    redacted
        .split_whitespace()
        .map(|part| {
            if part.starts_with("[redacted]=") {
                "[redacted]=[redacted]".to_string()
            } else {
                part.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn edi_internal_note_idempotency_key_parts(tender_id: &str, body: &str) -> String {
    format!(
        "edi-tender:{}:add-note:{}",
        tender_id.trim(),
        edi_create_load_token(body)
    )
}

fn edi_internal_note_default_route(tender_id: &str) -> String {
    format!(
        "/api/loadboard/loads/tenders/{}/notes",
        urlencoding::encode(tender_id.trim())
    )
}

fn edi_failed_response_retry_state_valid(value: &str) -> bool {
    edi_text_has_any(value, &["failed", "error", "rejected"])
}

fn edi_response_retry_rate_limited(value: &str) -> bool {
    edi_text_has_any(
        value,
        &[
            "rate limited",
            "limited",
            "cooldown",
            "blocked",
            "throttled",
        ],
    )
}

fn edi_link_existing_load_compatible(value: &str) -> bool {
    edi_text_has_any(value, &["compatible", "validated", "match"])
        && !edi_text_has_any(value, &["incompatible", "mismatch", "blocked"])
}

fn edi_create_load_token(value: &str) -> String {
    let token = value
        .trim()
        .chars()
        .filter_map(|ch| {
            if ch.is_ascii_alphanumeric() {
                Some(ch.to_ascii_lowercase())
            } else if ch == '-' || ch == '_' || ch.is_ascii_whitespace() || ch == ',' {
                Some('-')
            } else {
                None
            }
        })
        .collect::<String>();
    token
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn edi_create_load_mapping_summary(row: &EdiTenderRow) -> String {
    format!(
        "{} / {} -> {} / {} / {} / {} / {}",
        display_summary_value(&row.customer),
        display_summary_value(&row.origin),
        display_summary_value(&row.destination),
        display_summary_value(&row.equipment),
        display_summary_value(&row.commodity),
        display_summary_value(&row.reference_text),
        display_summary_value(&row.special_instructions)
    )
}

fn edi_normalize_reject_reason_code(reason_code: &str) -> Option<String> {
    let normalized = reason_code
        .trim()
        .chars()
        .filter_map(|ch| {
            if ch.is_ascii_alphanumeric() {
                Some(ch.to_ascii_lowercase())
            } else if ch == '_' || ch == '-' || ch.is_ascii_whitespace() {
                Some('_')
            } else {
                None
            }
        })
        .collect::<String>()
        .trim_matches('_')
        .to_string();

    if edi_reject_reason_code_allowed(&normalized) {
        Some(normalized)
    } else {
        None
    }
}

fn edi_reject_reason_code_allowed(reason_code: &str) -> bool {
    matches!(
        reason_code,
        "customer_declined"
            | "unsupported_requirements"
            | "lane_blackout"
            | "validation_failed"
            | "pricing_unavailable"
            | "capacity_unavailable"
            | "duplicate_tender"
            | "partner_rule"
            | "expired_tender"
            | "customer_rule"
    )
}

fn edi_reject_safe_notes(notes: Option<&str>) -> String {
    let Some(notes) = notes else {
        return "-".to_string();
    };
    let redacted = edi_redact_audit_detail(&notes.replace(['\r', '\n'], " "));
    if redacted.trim().is_empty() {
        "-".to_string()
    } else {
        redacted.chars().take(200).collect()
    }
}

fn edi_reject_note_payload(reason_code: &str, notes: Option<&str>) -> String {
    let safe_notes = edi_reject_safe_notes(notes);
    if safe_notes == "-" {
        format!("reason_code={reason_code}")
    } else {
        format!("reason_code={reason_code}; notes={safe_notes}")
    }
}

fn edi_request_change_safe_notes(notes: Option<&str>) -> String {
    edi_reject_safe_notes(notes)
}

#[cfg(target_arch = "wasm32")]
fn edi_prompt_tender_request_change_fields() -> Option<String> {
    web_sys::window().and_then(|window| {
        window
            .prompt_with_message("Request-change fields")
            .ok()
            .flatten()
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn edi_prompt_tender_request_change_fields() -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn edi_prompt_tender_request_change_notes() -> Option<String> {
    web_sys::window().and_then(|window| {
        window
            .prompt_with_message("Request-change notes")
            .ok()
            .flatten()
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn edi_prompt_tender_request_change_notes() -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn edi_prompt_tender_hold_reason() -> Option<String> {
    web_sys::window().and_then(|window| window.prompt_with_message("Hold reason").ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn edi_prompt_tender_hold_reason() -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn edi_prompt_tender_hold_owner() -> Option<String> {
    web_sys::window().and_then(|window| window.prompt_with_message("Hold owner").ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn edi_prompt_tender_hold_owner() -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn edi_prompt_tender_assignment_owner() -> Option<String> {
    web_sys::window().and_then(|window| window.prompt_with_message("Assign owner").ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn edi_prompt_tender_assignment_owner() -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn edi_prompt_tender_assignment_reason() -> Option<String> {
    web_sys::window().and_then(|window| {
        window
            .prompt_with_message("Assignment reason")
            .ok()
            .flatten()
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn edi_prompt_tender_assignment_reason() -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn edi_prompt_tender_pricing_review_reason() -> Option<String> {
    web_sys::window().and_then(|window| {
        window
            .prompt_with_message("Pricing review reason")
            .ok()
            .flatten()
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn edi_prompt_tender_pricing_review_reason() -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn edi_prompt_tender_capacity_review_reason() -> Option<String> {
    web_sys::window().and_then(|window| {
        window
            .prompt_with_message("Capacity review reason")
            .ok()
            .flatten()
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn edi_prompt_tender_capacity_review_reason() -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn edi_prompt_internal_note_body() -> Option<String> {
    web_sys::window().and_then(|window| window.prompt_with_message("Internal note").ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn edi_prompt_internal_note_body() -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn edi_prompt_tender_reject_reason_code() -> Option<String> {
    web_sys::window().and_then(|window| {
        window
            .prompt_with_message("Reject reason code")
            .ok()
            .flatten()
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn edi_prompt_tender_reject_reason_code() -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn edi_prompt_tender_reject_notes() -> Option<String> {
    web_sys::window().and_then(|window| window.prompt_with_message("Reject notes").ok().flatten())
}

#[cfg(not(target_arch = "wasm32"))]
fn edi_prompt_tender_reject_notes() -> Option<String> {
    None
}

fn edi_idempotency_token(value: &str) -> String {
    let token = value
        .trim()
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string();

    if token.is_empty() {
        "missing-deadline".to_string()
    } else {
        token
    }
}

fn edi_accept_deadline_valid(deadline: &str) -> bool {
    let normalized = deadline.trim().to_ascii_lowercase();
    !(normalized.is_empty()
        || normalized == "-"
        || normalized.contains("expired")
        || normalized.contains("overdue")
        || normalized.contains("missing"))
}

fn edi_accept_status_valid(status: &str) -> bool {
    let normalized = status.trim().to_ascii_lowercase();
    matches!(
        normalized.as_str(),
        "received" | "pending" | "pending review" | "review" | "new"
    )
}

fn edi_accept_validation_valid(row: &EdiTenderRow) -> bool {
    !row.validation_errors.iter().any(|issue| issue.blocking)
        && edi_accept_clear_state(
            &row.validation,
            &["valid", "allowed", "clear", "passed", "none", "-"],
        )
}

fn edi_accept_clear_state(value: &str, allowed: &[&str]) -> bool {
    let normalized = value.trim().to_ascii_lowercase();
    allowed.iter().any(|candidate| normalized == *candidate)
}

fn edi_validation_response_state(row: &EdiTenderRow) -> String {
    if row.validation_errors.iter().any(|issue| issue.blocking)
        || edi_text_has_any(&row.validation, &["failed", "invalid", "error"])
    {
        "Blocked".to_string()
    } else {
        "Allowed".to_string()
    }
}

fn edi_can_correct_validation_errors(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.validation_correction")
        || edi_has_permission(permissions, "loads.update")
        || edi_has_permission(permissions, "loads.admin")
}

fn edi_validation_issue_row(
    issue: &EdiTenderValidationIssue,
    can_correct: bool,
) -> EdiInspectorRow {
    let label = title_case_token(&issue.code);
    let mut value = display_summary_value(&issue.field);
    if issue.segment.trim() != "-" {
        value = format!("{} [{}]", value, issue.segment);
    }
    value = format!(
        "{} {}",
        value,
        edi_operator_safe_error_message(&issue.message)
    )
    .trim()
    .to_string();

    if can_correct && issue.correction_route.trim() != "-" {
        EdiInspectorRow {
            label,
            value,
            href: Some(issue.correction_route.clone()),
            action: None,
        }
    } else {
        EdiInspectorRow {
            label,
            value,
            href: None,
            action: None,
        }
    }
}

fn edi_operator_safe_error_message(message: &str) -> String {
    let redacted = message
        .split(|ch| ch == '\n' || ch == '\r')
        .next()
        .unwrap_or_default()
        .replace("SELECT * FROM secrets", "")
        .replace("select * from secrets", "")
        .replace("stack trace", "")
        .replace("Stack trace", "");
    display_text(redacted.trim())
}

fn edi_raw_payload_display_value(payload: &str) -> String {
    if payload.trim().is_empty() || payload.trim() == "-" {
        return "Missing".to_string();
    }

    edi_segment_payload(&edi_redact_raw_payload(payload))
}

fn edi_segment_payload(payload: &str) -> String {
    payload
        .split_inclusive('~')
        .map(str::trim)
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn edi_redact_raw_payload(payload: &str) -> String {
    payload
        .split_inclusive('~')
        .map(edi_redact_segment)
        .collect::<String>()
}

fn edi_redact_segment(segment: &str) -> String {
    let segment = segment.trim();
    if segment.is_empty() {
        return String::new();
    }
    let suffix = if segment.ends_with('~') { "~" } else { "" };
    let body = segment.trim_end_matches('~');

    if body.starts_with("ISA*") {
        let mut parts = body.split('*').map(str::to_string).collect::<Vec<_>>();
        if parts.len() > 3 {
            parts[2] = "[redacted]".to_string();
        }
        return format!("{}{}", parts.join("*"), suffix);
    }

    if body.starts_with("PER*") {
        let mut parts = body.split('*').map(str::to_string).collect::<Vec<_>>();
        for index in 0..parts.len().saturating_sub(1) {
            if matches!(
                parts[index].to_ascii_uppercase().as_str(),
                "TE" | "EM" | "FX" | "CP"
            ) {
                parts[index + 1] = "[redacted]".to_string();
            }
        }
        return format!("{}{}", parts.join("*"), suffix);
    }

    segment.to_string()
}

fn edi_customer_partner_rows(row: &EdiTenderRow, permissions: &[String]) -> Vec<EdiInspectorRow> {
    let can_view_details = edi_can_view_partner_details(permissions);
    let can_open_config = edi_can_open_partner_config(permissions);

    let mut rows = vec![EdiInspectorRow::text(
        "Customer",
        &required_summary_value(&row.customer),
    )];

    if can_view_details {
        rows.extend([
            EdiInspectorRow::text("Partner", &required_summary_value(&row.partner)),
            EdiInspectorRow::text("Acct", &required_summary_value(&row.partner_account)),
            EdiInspectorRow::text("Contact", &required_summary_value(&row.partner_contact)),
            EdiInspectorRow::text(
                "Channel",
                &required_summary_value(&row.communication_channel),
            ),
            EdiInspectorRow::text("State", &required_summary_value(&row.integration_state)),
        ]);
    } else {
        rows.extend([
            EdiInspectorRow::text("Partner", "Restricted"),
            EdiInspectorRow::text("Acct", "Restricted"),
            EdiInspectorRow::text("Contact", "Restricted"),
            EdiInspectorRow::text("Channel", "Restricted"),
            EdiInspectorRow::text("State", "Restricted"),
        ]);
    }

    if can_open_config {
        if row.partner_config_route.trim().is_empty() || row.partner_config_route.trim() == "-" {
            rows.push(EdiInspectorRow::text("Config", "Missing"));
        } else {
            rows.push(EdiInspectorRow::link(
                "Config",
                "Open",
                &row.partner_config_route,
            ));
        }
    } else {
        rows.push(EdiInspectorRow::text("Config", "Restricted"));
    }

    if edi_has_trading_partner_health_detail(row) {
        rows.extend(edi_trading_partner_health_rows(row, permissions));
    }

    rows
}

fn edi_has_trading_partner_health_detail(row: &EdiTenderRow) -> bool {
    [
        &row.partner_connection_state,
        &row.partner_last_inbound_at,
        &row.partner_last_outbound_at,
        &row.partner_failed_message_count,
        &row.partner_ack_delay,
        &row.partner_retry_backlog_count,
        &row.partner_health_route,
        &row.partner_affected_tenders_route,
        &row.partner_health_alert_state,
        &row.partner_health_alert_threshold,
    ]
    .iter()
    .any(|value| {
        let value = value.trim();
        !value.is_empty() && value != "-"
    })
}

fn edi_trading_partner_health_rows(
    row: &EdiTenderRow,
    permissions: &[String],
) -> Vec<EdiInspectorRow> {
    let can_view_health = edi_can_view_partner_details(permissions);
    vec![
        EdiInspectorRow::text(
            "Connection",
            &display_summary_value(&row.partner_connection_state),
        ),
        EdiInspectorRow::text(
            "Last Inbound",
            &display_summary_value(&row.partner_last_inbound_at),
        ),
        EdiInspectorRow::text(
            "Last Outbound",
            &display_summary_value(&row.partner_last_outbound_at),
        ),
        EdiInspectorRow::text(
            "Failed Msgs",
            &display_summary_value(&row.partner_failed_message_count),
        ),
        EdiInspectorRow::text("Ack Delay", &display_summary_value(&row.partner_ack_delay)),
        EdiInspectorRow::text(
            "Retry Backlog",
            &display_summary_value(&row.partner_retry_backlog_count),
        ),
        edi_partner_health_route_row("Partner Health", &row.partner_health_route, can_view_health),
        edi_partner_health_route_row(
            "Affected Tenders",
            &row.partner_affected_tenders_route,
            can_view_health,
        ),
        EdiInspectorRow::text(
            "Health Alert",
            &display_summary_value(&row.partner_health_alert_state),
        ),
        EdiInspectorRow::text(
            "Alert Threshold",
            &display_summary_value(&row.partner_health_alert_threshold),
        ),
    ]
}

fn edi_partner_health_route_row(
    label: &'static str,
    route: &str,
    can_view_health: bool,
) -> EdiInspectorRow {
    if route.trim().is_empty() || route.trim() == "-" {
        EdiInspectorRow::text(label, "Missing")
    } else if can_view_health {
        EdiInspectorRow::link(label, "Open", route)
    } else {
        EdiInspectorRow::text(label, "Restricted")
    }
}

fn edi_route_stop_rows(row: &EdiTenderRow) -> Vec<EdiInspectorRow> {
    let mut rows = vec![
        EdiInspectorRow::text("Origin", &required_summary_value(&row.origin)),
        EdiInspectorRow::text("Dest", &required_summary_value(&row.destination)),
        EdiInspectorRow::text("Pickup", &required_summary_value(&row.pickup)),
        EdiInspectorRow::text("Delivery", &required_summary_value(&row.delivery)),
        EdiInspectorRow::text("TZ", &display_summary_value(&row.route_timezone)),
    ];

    if row.stops.is_empty() {
        rows.push(EdiInspectorRow::text("Stops", "Missing"));
    } else {
        for stop in &row.stops {
            rows.push(EdiInspectorRow {
                label: format!("Stop {}", stop.sequence),
                value: edi_stop_summary(stop),
                href: None,
                action: None,
            });
        }
    }

    rows.push(EdiInspectorRow::text(
        "Order",
        if edi_route_stop_order_valid(row) {
            "Valid"
        } else {
            "Review"
        },
    ));

    rows
}

fn edi_stop_summary(stop: &EdiTenderStop) -> String {
    let window = if stop.window_end.trim().is_empty() || stop.window_end.trim() == "-" {
        display_summary_value(&stop.window_start)
    } else {
        format!(
            "{}-{}",
            display_summary_value(&stop.window_start),
            display_summary_value(&stop.window_end)
        )
    };

    [
        required_summary_value(&stop.kind),
        required_summary_value(&stop.location),
        required_summary_value(&window),
        display_summary_value(&stop.facility),
        display_summary_value(&stop.appointment),
    ]
    .join(" | ")
}

fn edi_route_stop_order_valid(row: &EdiTenderRow) -> bool {
    if row.stops.is_empty() {
        return false;
    }

    let mut previous = 0;
    for stop in &row.stops {
        if stop.sequence == 0 || stop.sequence <= previous {
            return false;
        }
        previous = stop.sequence;
    }

    true
}

fn edi_shipment_requirement_rows(
    row: &EdiTenderRow,
    permissions: &[String],
) -> Vec<EdiInspectorRow> {
    vec![
        EdiInspectorRow::text("Mode", &required_summary_value(&row.mode)),
        EdiInspectorRow::text("Equip", &required_summary_value(&row.equipment)),
        EdiInspectorRow::text("Weight", &required_summary_value(&row.weight)),
        EdiInspectorRow::text("Commodity", &required_summary_value(&row.commodity)),
        EdiInspectorRow::text("Dims", &display_summary_value(&row.dimensions)),
        EdiInspectorRow::text("Temp", &display_summary_value(&row.temperature)),
        EdiInspectorRow::text("Hazmat", &display_summary_value(&row.hazmat)),
        EdiInspectorRow::text("Access", &edi_requirement_list_value(&row.accessorials)),
        EdiInspectorRow::text("Refs", &display_summary_value(&row.reference_text)),
        EdiInspectorRow::text(
            "Instr",
            &edi_restricted_instruction_value(&row.special_instructions, permissions),
        ),
        EdiInspectorRow::text(
            "Block",
            &edi_requirement_list_value(&row.auto_accept_blockers),
        ),
    ]
}

fn edi_requirement_list_value(values: &[String]) -> String {
    let visible = values
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty() && *value != "-")
        .collect::<Vec<_>>();
    if visible.is_empty() {
        empty_value()
    } else {
        visible.join(", ")
    }
}

fn edi_restricted_instruction_value(value: &str, permissions: &[String]) -> String {
    if edi_can_view_restricted_instructions(permissions) {
        display_summary_value(value)
    } else if value.trim().is_empty() || value.trim() == "-" {
        empty_value()
    } else {
        "Restricted".to_string()
    }
}

fn edi_can_view_restricted_instructions(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.read")
        || edi_has_permission(permissions, "loads.read")
        || edi_has_permission(permissions, "search.read")
}

fn edi_can_view_partner_details(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.read")
        || edi_has_permission(permissions, "loads.read")
        || edi_has_permission(permissions, "search.read")
}

fn edi_can_open_partner_config(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.partner_admin")
        || edi_has_permission(permissions, "loads.admin")
}

fn edi_tender_summary_rows(
    row: &EdiTenderRow,
    permissions: &[String],
) -> Vec<(&'static str, String)> {
    vec![
        ("Tender", required_summary_value(&row.tender_id)),
        ("Status", required_summary_value(&row.status)),
        ("Customer", required_summary_value(&row.customer)),
        ("Partner", required_summary_value(&row.partner)),
        ("Deadline", required_summary_value(&row.response_deadline)),
        ("Left", required_summary_value(&row.time_remaining)),
        ("Owner", display_summary_value(&row.owner)),
        ("Source", required_summary_value(&row.source)),
        ("Created", required_summary_value(&row.created)),
        ("Updated", required_summary_value(&row.updated)),
        (
            "Load",
            if edi_has_permission(permissions, "loads.read") {
                display_summary_value(&row.related_load)
            } else {
                "Restricted".to_string()
            },
        ),
    ]
}

fn required_summary_value(value: &str) -> String {
    if value.trim().is_empty() || value.trim() == "-" {
        "Missing".to_string()
    } else {
        value.to_string()
    }
}

fn display_summary_value(value: &str) -> String {
    if value.trim().is_empty() || value.trim() == "-" {
        empty_value()
    } else {
        value.to_string()
    }
}

fn edi_revision_display_value(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        empty_value()
    } else if trimmed.contains('T') {
        compact_timestamp(trimmed)
    } else {
        display_text(trimmed)
    }
}

fn edi_selected_tender<'a>(
    selected_id: &str,
    rows: &'a [EdiTenderRow],
) -> Option<&'a EdiTenderRow> {
    let selected_id = selected_id.trim();
    if selected_id.is_empty() {
        return None;
    }
    rows.iter().find(|row| row.tender_id == selected_id)
}

fn edi_next_selected_tender(
    selected_id: &str,
    rows: &[EdiTenderRow],
    direction: EdiSelectionDirection,
) -> Option<String> {
    if rows.is_empty() {
        return None;
    }

    let Some(current_index) = rows
        .iter()
        .position(|row| row.tender_id == selected_id.trim())
    else {
        return Some(rows[0].tender_id.clone());
    };
    let next_index = match direction {
        EdiSelectionDirection::Previous => current_index.saturating_sub(1),
        EdiSelectionDirection::Next => (current_index + 1).min(rows.len() - 1),
    };
    Some(rows[next_index].tender_id.clone())
}

fn schedule_edi_search_navigation(
    handle: Rc<RefCell<Option<Timeout>>>,
    filters: EdiCommandFilters,
) {
    if let Some(timeout) = handle.borrow_mut().take() {
        timeout.cancel();
    }

    *handle.borrow_mut() = Some(Timeout::new(EDI_SEARCH_DEBOUNCE_MS, move || {
        edi_replace_command_route(&filters);
    }));
}

fn edi_replace_command_route(filters: &EdiCommandFilters) {
    let route = edi_command_route(filters);
    if let Some(history) = web_sys::window().and_then(|window| window.history().ok()) {
        let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&route));
    }
}

fn edi_blocks_broad_empty_search(filters: &EdiCommandFilters) -> bool {
    filters.query.trim().is_empty()
        && filters.status.trim().is_empty()
        && filters.customer.trim().is_empty()
        && filters.partner.trim().is_empty()
        && filters.owner.trim().is_empty()
        && filters.date_range.trim().is_empty()
        && filters.deadline.trim().is_empty()
        && filters.pickup_window.trim().is_empty()
        && filters.delivery_window.trim().is_empty()
        && filters.updated.trim().is_empty()
        && filters.lane.trim().is_empty()
        && filters.mode.trim().is_empty()
        && filters.equipment.trim().is_empty()
        && filters.commodity.trim().is_empty()
        && filters.pricing_state.trim().is_empty()
        && filters.capacity_state.trim().is_empty()
        && filters.duplicate_state.trim().is_empty()
        && filters.validation_state.trim().is_empty()
        && filters.edi_api_state.trim().is_empty()
        && filters.exception.trim().is_empty()
        && filters.archive_scope.trim().is_empty()
}

fn edi_apply_command_filters(
    rows: &[EdiTenderRow],
    filters: &EdiCommandFilters,
) -> Vec<EdiTenderRow> {
    if edi_blocks_broad_empty_search(filters) && rows.len() > EDI_BROAD_EMPTY_SEARCH_ROW_LIMIT {
        return Vec::new();
    }

    rows.iter()
        .filter(|row| edi_row_matches_command_filters(row, filters))
        .cloned()
        .collect()
}

#[cfg(test)]
fn filter_edi_rows(rows: &[EdiTenderRow], filters: &EdiCommandFilters) -> Vec<EdiTenderRow> {
    edi_apply_command_filters(rows, filters)
}

fn edi_row_matches_command_filters(row: &EdiTenderRow, filters: &EdiCommandFilters) -> bool {
    edi_matches_query(row, &filters.query)
        && edi_matches_archive_scope(row, &filters.archive_scope)
        && edi_matches_token(&row.status, &filters.status)
        && edi_matches_text(&row.customer, &filters.customer)
        && edi_matches_text(&row.partner, &filters.partner)
        && edi_matches_text(&row.owner, &filters.owner)
        && edi_matches_deadline(row, &filters.deadline)
        && edi_matches_text(&row.pickup, &filters.pickup_window)
        && edi_matches_text(&row.delivery, &filters.delivery_window)
        && edi_matches_text(&row.updated, &filters.updated)
        && edi_matches_lane(row, &filters.lane)
        && edi_matches_token(&row.mode, &filters.mode)
        && edi_matches_token(&row.equipment, &filters.equipment)
        && edi_matches_text(&row.commodity, &filters.commodity)
        && edi_matches_token(&row.pricing, &filters.pricing_state)
        && edi_matches_token(&row.capacity, &filters.capacity_state)
        && edi_matches_duplicate_state(row, &filters.duplicate_state)
        && edi_matches_token(&row.validation, &filters.validation_state)
        && edi_matches_token(&row.edi_api, &filters.edi_api_state)
        && edi_matches_exception(row, &filters.exception)
        && edi_matches_date_range(row, &filters.date_range)
}

fn edi_matches_archive_scope(row: &EdiTenderRow, scope: &str) -> bool {
    match normalize_edi_archive_scope(scope) {
        "all" => true,
        "archived" => edi_tender_status_is_archived(&row.status),
        _ => !edi_tender_status_is_archived(&row.status),
    }
}

fn edi_tender_status_is_archived(status: &str) -> bool {
    matches!(
        normalize_edi_filter_token(status).as_str(),
        "accepted" | "rejected" | "canceled" | "cancelled" | "duplicate" | "closed" | "archived"
    )
}

fn edi_matches_query(row: &EdiTenderRow, query: &str) -> bool {
    if query.trim().is_empty() {
        return true;
    }
    let haystack = [
        row.tender_id.as_str(),
        row.customer.as_str(),
        row.partner.as_str(),
        row.origin.as_str(),
        row.destination.as_str(),
        row.commodity.as_str(),
        row.reference_text.as_str(),
        row.related_load.as_str(),
        row.owner.as_str(),
    ]
    .join(" ");
    let normalized_haystack = edi_search_text(&haystack);
    let normalized_query = edi_search_text(query);
    if normalized_haystack.contains(&normalized_query) {
        return true;
    }

    let query_parts = normalized_query.split_whitespace().collect::<Vec<_>>();
    if query_parts.iter().any(|part| part.len() <= 1) {
        return false;
    }

    query_parts
        .iter()
        .all(|part| normalized_haystack.contains(part))
}

fn edi_matches_text(value: &str, expected: &str) -> bool {
    let expected = expected.trim();
    expected.is_empty()
        || value
            .to_ascii_lowercase()
            .contains(&expected.to_ascii_lowercase())
}

fn edi_matches_token(value: &str, expected: &str) -> bool {
    let expected = expected.trim();
    if expected.is_empty() {
        return true;
    }
    normalize_edi_filter_token(value).contains(&normalize_edi_filter_token(expected))
}

fn edi_matches_lane(row: &EdiTenderRow, lane: &str) -> bool {
    if lane.trim().is_empty() {
        return true;
    }
    let lane_text = format!("{} {}", row.origin, row.destination);
    let normalized_lane = lane_text.to_ascii_lowercase();
    lane.split_whitespace()
        .all(|part| normalized_lane.contains(&part.to_ascii_lowercase()))
}

fn edi_matches_deadline(row: &EdiTenderRow, deadline: &str) -> bool {
    match deadline {
        "" => true,
        "expired" => edi_text_has_any(&row.time_remaining, &["expired"]),
        "expiring_soon" => edi_text_has_any(&row.time_remaining, &["m", "h"]),
        _ => true,
    }
}

fn edi_matches_exception(row: &EdiTenderRow, exception: &str) -> bool {
    match exception {
        "" => true,
        "needs_pricing" => edi_text_has_any(&row.pricing, &["needs", "required", "review"]),
        "needs_capacity" => edi_text_has_any(&row.capacity, &["needs", "required", "review"]),
        "duplicate_conflict" => !edi_text_has_any(&row.conflict, &["clear", "none", "-"]),
        "failed_responses" => edi_text_has_any(&row.edi_api, &["failed", "error", "rejected"]),
        _ => true,
    }
}

fn edi_matches_duplicate_state(row: &EdiTenderRow, duplicate_state: &str) -> bool {
    match duplicate_state {
        "" => true,
        "duplicate_conflict" => !edi_text_has_any(&row.conflict, &["clear", "none", "-"]),
        "clear" => edi_text_has_any(&row.conflict, &["clear", "none", "-"]),
        _ => edi_matches_token(&row.conflict, duplicate_state),
    }
}

fn edi_matches_date_range(_row: &EdiTenderRow, _date_range: &str) -> bool {
    true
}

fn active_edi_filter_chips(
    filters: &EdiCommandFilters,
    permissions: &[String],
) -> Vec<EdiFilterChip> {
    let can_view_pricing = edi_can_view_financials(permissions);
    [
        ("q", "Search", !filters.query.trim().is_empty(), true),
        ("status", "Status", !filters.status.trim().is_empty(), true),
        (
            "customer",
            "Customer",
            !filters.customer.trim().is_empty(),
            true,
        ),
        (
            "partner",
            "Partner",
            !filters.partner.trim().is_empty(),
            true,
        ),
        ("owner", "Owner", !filters.owner.trim().is_empty(), true),
        (
            "deadline",
            "Deadline",
            !filters.deadline.trim().is_empty(),
            true,
        ),
        (
            "pickup_window",
            "Pickup",
            !filters.pickup_window.trim().is_empty(),
            true,
        ),
        (
            "delivery_window",
            "Delivery",
            !filters.delivery_window.trim().is_empty(),
            true,
        ),
        (
            "updated",
            "Updated",
            !filters.updated.trim().is_empty(),
            true,
        ),
        ("lane", "Lane", !filters.lane.trim().is_empty(), true),
        ("mode", "Mode", !filters.mode.trim().is_empty(), true),
        (
            "equipment",
            "Equip",
            !filters.equipment.trim().is_empty(),
            true,
        ),
        (
            "commodity",
            "Commodity",
            !filters.commodity.trim().is_empty(),
            true,
        ),
        (
            "pricing_state",
            "Pricing",
            !filters.pricing_state.trim().is_empty(),
            can_view_pricing,
        ),
        (
            "capacity_state",
            "Capacity",
            !filters.capacity_state.trim().is_empty(),
            true,
        ),
        (
            "duplicate_state",
            "Duplicate",
            !filters.duplicate_state.trim().is_empty(),
            true,
        ),
        (
            "validation_state",
            "Validation",
            !filters.validation_state.trim().is_empty(),
            true,
        ),
        (
            "edi_api_state",
            "EDI/API",
            !filters.edi_api_state.trim().is_empty(),
            true,
        ),
        (
            "exception",
            "Exception",
            !filters.exception.trim().is_empty(),
            true,
        ),
        (
            "archive_scope",
            "Archive",
            !filters.archive_scope.trim().is_empty(),
            true,
        ),
    ]
    .into_iter()
    .filter(|(_, _, active, permitted)| *active && *permitted)
    .map(|(id, label, _, _)| EdiFilterChip { id, label })
    .collect()
}

fn clear_edi_filter(mut filters: EdiCommandFilters, filter_id: &str) -> EdiCommandFilters {
    if filter_id == "all" {
        return EdiCommandFilters::default();
    }

    match filter_id {
        "q" => filters.query.clear(),
        "status" => filters.status.clear(),
        "customer" => filters.customer.clear(),
        "partner" => filters.partner.clear(),
        "owner" => filters.owner.clear(),
        "date_range" => filters.date_range.clear(),
        "deadline" => filters.deadline.clear(),
        "pickup_window" => filters.pickup_window.clear(),
        "delivery_window" => filters.delivery_window.clear(),
        "updated" => filters.updated.clear(),
        "lane" => filters.lane.clear(),
        "mode" => filters.mode.clear(),
        "equipment" => filters.equipment.clear(),
        "commodity" => filters.commodity.clear(),
        "pricing_state" => filters.pricing_state.clear(),
        "capacity_state" => filters.capacity_state.clear(),
        "duplicate_state" => filters.duplicate_state.clear(),
        "validation_state" => filters.validation_state.clear(),
        "edi_api_state" => filters.edi_api_state.clear(),
        "exception" => filters.exception.clear(),
        "archive_scope" => filters.archive_scope.clear(),
        _ => {}
    }
    filters
}

fn edi_reference_text(references: &[String]) -> String {
    let value = references
        .iter()
        .map(|reference| reference.trim())
        .filter(|reference| !reference.is_empty())
        .collect::<Vec<_>>()
        .join(" ");

    if value.is_empty() {
        empty_value()
    } else {
        value
    }
}

fn edi_search_text(value: &str) -> String {
    value
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalize_edi_filter_token(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect::<String>()
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

fn edi_sort_options(permissions: &[String]) -> Vec<(&'static str, &'static str)> {
    let mut options = vec![
        ("updated_desc", "Updated"),
        ("updated_asc", "Updated Old"),
        ("deadline_asc", "Deadline"),
        ("time_remaining_asc", "Time Left"),
        ("pickup_asc", "Pickup"),
        ("delivery_asc", "Delivery"),
        ("tender_id_asc", "Tender"),
        ("customer_asc", "Customer"),
        ("partner_asc", "Partner"),
        ("status_asc", "Status"),
        ("pricing_state_asc", "Pricing"),
        ("capacity_state_asc", "Capacity"),
        ("edi_api_state_asc", "EDI/API"),
        ("owner_asc", "Owner"),
    ];
    if edi_can_view_financials(permissions) {
        options.extend([("rate_desc", "Rate"), ("margin_desc", "Margin")]);
    }
    options
}

fn normalize_edi_sort_token(value: &str) -> String {
    match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "tender_id_asc" => "tender_id_asc",
        "tender_id_desc" => "tender_id_desc",
        "status_asc" => "status_asc",
        "status_desc" => "status_desc",
        "deadline_asc" => "deadline_asc",
        "deadline_desc" => "deadline_desc",
        "time_remaining_asc" => "time_remaining_asc",
        "time_remaining_desc" => "time_remaining_desc",
        "pickup_asc" => "pickup_asc",
        "pickup_desc" => "pickup_desc",
        "delivery_asc" => "delivery_asc",
        "delivery_desc" => "delivery_desc",
        "customer_asc" => "customer_asc",
        "customer_desc" => "customer_desc",
        "partner_asc" => "partner_asc",
        "partner_desc" => "partner_desc",
        "rate_desc" => "rate_desc",
        "rate_asc" => "rate_asc",
        "margin_desc" => "margin_desc",
        "margin_asc" => "margin_asc",
        "pricing_state_asc" => "pricing_state_asc",
        "pricing_state_desc" => "pricing_state_desc",
        "capacity_state_asc" => "capacity_state_asc",
        "capacity_state_desc" => "capacity_state_desc",
        "edi_api_state_asc" => "edi_api_state_asc",
        "edi_api_state_desc" => "edi_api_state_desc",
        "owner_asc" => "owner_asc",
        "owner_desc" => "owner_desc",
        "updated_asc" => "updated_asc",
        "updated_desc" => "updated_desc",
        _ => "updated_desc",
    }
    .to_string()
}

fn edi_sort_storage_key(scope: &str) -> String {
    format!(
        "sabertms.edi.sort.{}",
        edi_user_scope(scope).to_ascii_lowercase()
    )
}

fn edi_save_sort_preference(scope: &str, sort: &str) {
    let sort = normalize_edi_sort_token(sort);
    if let Some(storage) = browser_local_storage() {
        let _ = storage.set_item(&edi_sort_storage_key(scope), &sort);
    }
    edi_store_user_preferences(scope, |preferences| {
        preferences.sort = sort.clone();
        preferences.filters.sort = sort;
    });
}

fn edi_load_sort_preference(scope: &str) -> String {
    browser_local_storage()
        .and_then(|storage| {
            storage
                .get_item(&edi_sort_storage_key(scope))
                .ok()
                .flatten()
        })
        .map(|value| normalize_edi_sort_token(&value))
        .unwrap_or_else(|| "updated_desc".to_string())
}

fn edi_apply_sort(rows: &[EdiTenderRow], sort: &str) -> Vec<EdiTenderRow> {
    let sort = normalize_edi_sort_token(sort);
    let mut sorted = rows.to_vec();
    sorted.sort_by(|left, right| {
        let ordering = match sort.as_str() {
            "tender_id_asc" => left.tender_id.cmp(&right.tender_id),
            "tender_id_desc" => right.tender_id.cmp(&left.tender_id),
            "status_asc" => left.status.cmp(&right.status),
            "status_desc" => right.status.cmp(&left.status),
            "deadline_asc" => left.response_deadline.cmp(&right.response_deadline),
            "deadline_desc" => right.response_deadline.cmp(&left.response_deadline),
            "time_remaining_asc" => left.time_remaining.cmp(&right.time_remaining),
            "time_remaining_desc" => right.time_remaining.cmp(&left.time_remaining),
            "pickup_asc" => left.pickup.cmp(&right.pickup),
            "pickup_desc" => right.pickup.cmp(&left.pickup),
            "delivery_asc" => left.delivery.cmp(&right.delivery),
            "delivery_desc" => right.delivery.cmp(&left.delivery),
            "customer_asc" => left.customer.cmp(&right.customer),
            "customer_desc" => right.customer.cmp(&left.customer),
            "partner_asc" => left.partner.cmp(&right.partner),
            "partner_desc" => right.partner.cmp(&left.partner),
            "rate_desc" => edi_money_cents(&right.rate).cmp(&edi_money_cents(&left.rate)),
            "rate_asc" => edi_money_cents(&left.rate).cmp(&edi_money_cents(&right.rate)),
            "margin_desc" => edi_money_cents(&right.margin).cmp(&edi_money_cents(&left.margin)),
            "margin_asc" => edi_money_cents(&left.margin).cmp(&edi_money_cents(&right.margin)),
            "pricing_state_asc" => left.pricing.cmp(&right.pricing),
            "pricing_state_desc" => right.pricing.cmp(&left.pricing),
            "capacity_state_asc" => left.capacity.cmp(&right.capacity),
            "capacity_state_desc" => right.capacity.cmp(&left.capacity),
            "edi_api_state_asc" => left.edi_api.cmp(&right.edi_api),
            "edi_api_state_desc" => right.edi_api.cmp(&left.edi_api),
            "owner_asc" => left.owner.cmp(&right.owner),
            "owner_desc" => right.owner.cmp(&left.owner),
            "updated_asc" => left.updated.cmp(&right.updated),
            _ => right.updated.cmp(&left.updated),
        };
        ordering
            .then_with(|| left.customer.cmp(&right.customer))
            .then_with(|| left.tender_id.cmp(&right.tender_id))
    });
    sorted
}

fn edi_money_cents(value: &str) -> i64 {
    let cleaned = value
        .chars()
        .filter(|ch| ch.is_ascii_digit() || *ch == '.' || *ch == '-')
        .collect::<String>();
    let (whole, cents) = cleaned.split_once('.').unwrap_or((cleaned.as_str(), ""));
    let whole = whole.parse::<i64>().unwrap_or(0);
    let cents = cents
        .chars()
        .take(2)
        .collect::<String>()
        .parse::<i64>()
        .unwrap_or(0);
    whole * 100 + cents
}

fn edi_table_body(
    loading: bool,
    error: Option<String>,
    tenders: Vec<EdiTenderRow>,
    columns: Vec<EdiTenderTableColumn>,
    selected_tender_id: RwSignal<String>,
) -> impl IntoView {
    if loading {
        return view! {
            <tr role="row">
                <td role="gridcell" colspan=columns.len().to_string() class="empty-row">"Loading tenders"</td>
            </tr>
        }
        .into_view();
    }

    if let Some(message) = error {
        return view! {
            <tr role="row">
                <td role="gridcell" colspan=columns.len().to_string() class="empty-row">{message}</td>
            </tr>
        }
        .into_view();
    }

    if tenders.is_empty() {
        return view! {
            <tr role="row">
                <td role="gridcell" colspan=columns.len().to_string() class="empty-row">"No EDI tenders"</td>
            </tr>
        }
        .into_view();
    }

    tenders
        .into_iter()
        .map(|row| {
            let columns = columns.clone();
            let tender_id = row.tender_id.clone();
            let selected_id = row.tender_id.clone();
            let aria_id = row.tender_id.clone();
            let severity_class = edi_tender_severity_class(&row);
            view! {
                <tr
                    class=format!("edi-tender-row {severity_class}")
                    class:selected=move || selected_tender_id.get() == tender_id
                    role="row"
                    aria-selected=move || (selected_tender_id.get() == aria_id).to_string()
                    tabindex="0"
                    on:click=move |_| selected_tender_id.set(selected_id.clone())
                >
                    {columns.into_iter().map(|column| edi_row_cell(&row, column)).collect_view()}
                </tr>
            }
        })
        .collect_view()
        .into_view()
}

fn edi_visible_table_columns(permissions: &[String]) -> Vec<EdiTenderTableColumn> {
    EDI_TENDER_TABLE_COLUMNS
        .iter()
        .copied()
        .filter(|column| {
            column
                .permission
                .map(|permission| edi_has_permission(permissions, permission))
                .unwrap_or(true)
        })
        .collect()
}

fn edi_visible_preference_columns(
    permissions: &[String],
    hidden_columns: &[String],
) -> Vec<EdiTenderTableColumn> {
    let hidden = normalize_edi_hidden_columns(hidden_columns);
    edi_visible_table_columns(permissions)
        .into_iter()
        .filter(|column| column.id == "tender_id" || !hidden.iter().any(|id| id == column.id))
        .collect()
}

fn edi_tender_severity_class(row: &EdiTenderRow) -> &'static str {
    if edi_text_has_any(&row.status, &["cancelled", "canceled"]) {
        "edi-severity-canceled"
    } else if edi_text_has_any(&row.response_sla_state, &["expired"])
        || edi_text_has_any(&row.time_remaining, &["expired"])
    {
        "edi-severity-expired"
    } else if edi_text_has_any(&row.validation, &["failed", "invalid", "error"]) {
        "edi-severity-validation-failed"
    } else if !edi_text_has_any(&row.conflict, &["clear", "none", "-"]) {
        "edi-severity-duplicate-conflict"
    } else if edi_text_has_any(&row.edi_api, &["partner rejected", "rejected response"]) {
        "edi-severity-partner-rejected"
    } else if edi_text_has_any(&row.edi_api, &["failed", "error", "response failed"]) {
        "edi-severity-response-failed"
    } else if edi_text_has_any(&row.pricing, &["needs", "required", "review"]) {
        "edi-severity-pricing-required"
    } else if edi_text_has_any(&row.capacity, &["needs", "required", "review"]) {
        "edi-severity-capacity-required"
    } else if edi_text_has_any(&row.response_sla_state, &["expiring soon"])
        || edi_text_has_any(&row.time_remaining, &["m", "h"])
    {
        "edi-severity-expiring-soon"
    } else {
        "edi-severity-normal"
    }
}

fn edi_has_permission(permissions: &[String], permission: &str) -> bool {
    permissions.iter().any(|candidate| {
        candidate == permission
            || candidate == "loads.tenders.admin"
            || candidate == "loads.admin"
            || candidate == "search.admin"
            || (permission == "loads.accounting" && candidate == "search.accounting")
            || (permission == "loads.tenders.read"
                && matches!(
                    candidate.as_str(),
                    "loads.read" | "search.read" | "search.loads"
                ))
            || (permission == "loads.tenders.payload"
                && matches!(
                    candidate.as_str(),
                    "loads.read" | "search.read" | "search.loads"
                ))
            || (permission == "loads.tenders.raw_payload"
                && matches!(candidate.as_str(), "loads.raw_payload" | "edi.raw_payload"))
            || (permission == "loads.tenders.pricing"
                && matches!(candidate.as_str(), "loads.accounting" | "search.accounting"))
            || (permission == "loads.tenders.margin"
                && matches!(candidate.as_str(), "loads.accounting" | "search.accounting"))
            || (permission == "loads.tenders.export"
                && matches!(candidate.as_str(), "loads.export" | "search.export"))
    })
}

fn edi_can_view_financials(permissions: &[String]) -> bool {
    edi_has_permission(permissions, "loads.tenders.pricing")
        || edi_has_permission(permissions, "loads.tenders.margin")
        || edi_has_permission(permissions, "loads.accounting")
}

fn edi_row_cell(row: &EdiTenderRow, column: EdiTenderTableColumn) -> View {
    match column.id {
        "tender_id" => view! {
            <td role="gridcell" data-label=column.label>
                <a
                    href=row.route_target.clone()
                    aria-label=format!("Open EDI tender {}", row.tender_id)
                >
                    {row.tender_id.clone()}
                </a>
            </td>
        }
        .into_view(),
        "status" => view! {
            <td role="gridcell" data-label=column.label><span class="edi-status-pill">{row.status.clone()}</span></td>
        }
        .into_view(),
        _ => view! { <td role="gridcell" data-label=column.label>{edi_row_value(row, column.id)}</td> }.into_view(),
    }
}

fn edi_row_value(row: &EdiTenderRow, column_id: &str) -> String {
    match column_id {
        "customer" => row.customer.clone(),
        "partner" => row.partner.clone(),
        "response_deadline" => row.response_deadline.clone(),
        "time_remaining" => row.time_remaining.clone(),
        "origin" => row.origin.clone(),
        "destination" => row.destination.clone(),
        "pickup" => row.pickup.clone(),
        "delivery" => row.delivery.clone(),
        "mode" => row.mode.clone(),
        "equipment" => row.equipment.clone(),
        "weight" => row.weight.clone(),
        "commodity" => row.commodity.clone(),
        "rate" => row.rate.clone(),
        "margin" => row.margin.clone(),
        "capacity" => row.capacity.clone(),
        "pricing" => row.pricing.clone(),
        "conflict" => row.conflict.clone(),
        "edi_api" => row.edi_api.clone(),
        "owner" => row.owner.clone(),
        "source" => row.source.clone(),
        "updated" => row.updated.clone(),
        "next_action" => edi_tender_next_action_label(row),
        _ => empty_value(),
    }
}

fn edi_tender_next_action_label(row: &EdiTenderRow) -> String {
    if edi_text_has_any(&row.edi_api, &["failed", "error", "response failed"]) {
        "Retry response".to_string()
    } else if !edi_text_has_any(&row.conflict, &["clear", "none", "-"]) {
        "Resolve duplicate".to_string()
    } else if edi_text_has_any(&row.validation, &["failed", "invalid", "error"]) {
        "Resolve validation".to_string()
    } else if edi_text_has_any(&row.pricing, &["needs", "required", "review"]) {
        "Request pricing".to_string()
    } else if edi_text_has_any(&row.capacity, &["needs", "required", "review"]) {
        "Request capacity".to_string()
    } else if edi_text_has_any(&row.time_remaining, &["expired"]) {
        "Review deadline".to_string()
    } else if edi_text_has_any(&row.status, &["accepted"]) {
        "Accepted".to_string()
    } else if edi_text_has_any(&row.status, &["rejected"]) {
        "Rejected".to_string()
    } else {
        "Review tender".to_string()
    }
}

fn display_text(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        empty_value()
    } else {
        trimmed.to_string()
    }
}

fn normalize_edi_condition_token(value: &str) -> String {
    let token = value.trim().to_ascii_lowercase().replace('-', "_");
    token
        .split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

fn empty_value() -> String {
    "-".to_string()
}

fn compact_timestamp(value: &str) -> String {
    let compact = value
        .split_once('.')
        .map(|(prefix, _)| prefix)
        .unwrap_or(value)
        .trim_end_matches('Z')
        .replace('T', " ");

    if compact.len() >= 16 {
        compact[..16].to_string()
    } else {
        compact
    }
}

fn uppercase_token(value: &str) -> String {
    let token = display_text(value);
    if token == "-" {
        token
    } else {
        token.replace('_', " ").to_ascii_uppercase()
    }
}

fn title_case_token(value: &str) -> String {
    let normalized = value.trim().replace('_', " ");
    if normalized.is_empty() {
        return empty_value();
    }

    normalized
        .split_whitespace()
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn time_remaining_label(value: &str) -> String {
    time_remaining_label_at(value, browser_utc_now())
}

fn time_remaining_label_at(value: &str, now: DateTime<Utc>) -> String {
    let Ok(deadline) = DateTime::parse_from_rfc3339(value) else {
        return empty_value();
    };
    let remaining = deadline.with_timezone(&Utc) - now;
    if remaining.num_minutes() < 0 {
        return "Expired".to_string();
    }

    let hours = remaining.num_hours();
    if hours >= 24 {
        format!("{}d", hours / 24)
    } else if hours > 0 {
        format!("{hours}h")
    } else {
        format!("{}m", remaining.num_minutes())
    }
}

fn edi_response_sla_state(value: &str) -> String {
    edi_response_sla_state_at(value, browser_utc_now())
}

fn edi_response_sla_state_at(value: &str, now: DateTime<Utc>) -> String {
    let Ok(deadline) = DateTime::parse_from_rfc3339(value) else {
        return "Missing".to_string();
    };
    let remaining = deadline.with_timezone(&Utc) - now;
    if remaining.num_minutes() < 0 {
        "Expired".to_string()
    } else if remaining.num_minutes() <= 60 {
        "Expiring Soon".to_string()
    } else {
        "Open".to_string()
    }
}

fn edi_response_sla_alert_required(
    response_sla_state: &str,
    priority: &str,
    customer_critical: bool,
) -> bool {
    edi_text_has_any(response_sla_state, &["expired"])
        || (edi_text_has_any(response_sla_state, &["expiring soon"])
            && (customer_critical || edi_text_has_any(priority, &["high", "critical"])))
}

#[cfg(test)]
fn edi_business_deadline_at(
    received_at: &str,
    response_minutes: i64,
    calendar: &EdiTenderBusinessDeadlineCalendar,
) -> Option<String> {
    let mut cursor = DateTime::parse_from_rfc3339(received_at).ok()?;
    if response_minutes <= 0 {
        return Some(edi_business_deadline_label(cursor, calendar));
    }

    let mut remaining = response_minutes;
    let max_iterations = response_minutes.saturating_add(14 * 24 * 60).max(1);
    let mut iterations = 0;
    while remaining > 0 && iterations < max_iterations {
        iterations += 1;
        if !edi_business_calendar_is_open(cursor, calendar) {
            cursor = edi_business_calendar_next_open(cursor, calendar);
            continue;
        }

        let close = cursor
            .with_hour(calendar.business_end_hour)
            .and_then(|value| value.with_minute(0))
            .and_then(|value| value.with_second(0))?;
        let available = (close - cursor).num_minutes().max(0);
        if available == 0 {
            cursor = edi_business_calendar_next_open(cursor + Duration::minutes(1), calendar);
            continue;
        }

        let step = available.min(remaining);
        cursor += Duration::minutes(step);
        remaining -= step;
    }

    (remaining == 0).then(|| edi_business_deadline_label(cursor, calendar))
}

#[cfg(test)]
fn edi_business_deadline_label(
    deadline: DateTime<FixedOffset>,
    calendar: &EdiTenderBusinessDeadlineCalendar,
) -> String {
    format!(
        "{} {}",
        deadline.format("%Y-%m-%d %H:%M"),
        display_summary_value(&calendar.timezone)
    )
}

#[cfg(test)]
fn edi_business_calendar_is_open(
    value: DateTime<FixedOffset>,
    calendar: &EdiTenderBusinessDeadlineCalendar,
) -> bool {
    let day = value.weekday().number_from_monday();
    let date = value.format("%Y-%m-%d").to_string();
    !calendar.weekend_days.contains(&day)
        && !calendar.holidays.iter().any(|holiday| holiday == &date)
        && value.hour() >= calendar.business_start_hour
        && value.hour() < calendar.business_end_hour
}

#[cfg(test)]
fn edi_business_calendar_next_open(
    value: DateTime<FixedOffset>,
    calendar: &EdiTenderBusinessDeadlineCalendar,
) -> DateTime<FixedOffset> {
    let mut cursor = value;
    for _ in 0..14 {
        let open = cursor
            .with_hour(calendar.business_start_hour)
            .and_then(|value| value.with_minute(0))
            .and_then(|value| value.with_second(0))
            .unwrap_or(cursor);
        let candidate = if cursor <= open {
            open
        } else {
            (cursor + Duration::days(1))
                .with_hour(calendar.business_start_hour)
                .and_then(|value| value.with_minute(0))
                .and_then(|value| value.with_second(0))
                .unwrap_or(cursor + Duration::days(1))
        };
        if edi_business_calendar_is_open(candidate, calendar) {
            return candidate;
        }
        cursor = candidate + Duration::days(1);
    }
    cursor
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edi_tender_table_contract_uses_backend_tender_route_and_dense_columns() {
        assert_eq!(EDI_TENDER_TABLE_ROUTE, "/api/loadboard/loads/tenders");

        let labels: Vec<&str> = edi_visible_table_columns(&["loads.accounting".to_string()])
            .iter()
            .map(|column| column.label)
            .collect();

        assert_eq!(
            labels,
            vec![
                "Tender",
                "Customer",
                "Partner",
                "Status",
                "Deadline",
                "Time Left",
                "Origin",
                "Destination",
                "Equipment",
                "Rate",
                "Next Action",
            ]
        );
        assert_eq!(
            edi_row_value(&test_edi_row(), "next_action"),
            "Review tender"
        );
        let pricing_row = EdiTenderRow {
            pricing: "Needs Pricing".to_string(),
            ..test_edi_row()
        };
        assert_eq!(
            edi_row_value(&pricing_row, "next_action"),
            "Request pricing"
        );

        assert!(
            EDI_TENDER_TABLE_COLUMNS
                .iter()
                .all(|column| column.min_width_px >= 110),
            "operator columns must keep a readable minimum width"
        );
    }

    #[test]
    fn edi_tender_queue_note_uses_plain_operator_copy() {
        let source = include_str!("edi.rs");

        assert!(source.contains("<p class=\"edi-route-note\">\"Incoming customer tenders\"</p>"));
        assert!(
            !source.contains("<p class=\"edi-route-note\">{EDI_TENDER_TABLE_ROUTE}</p>"),
            "EDI tender queue note must not expose raw API route text"
        );
    }

    #[test]
    fn edi_tenders_use_deadline_driven_queue_shell() {
        let source = include_str!("edi.rs");
        let styles = include_str!("../../styles.css");
        let page_source = source
            .split("pub fn EdiPage")
            .nth(1)
            .expect("EDI page source")
            .split("fn edi_default_saved_views")
            .next()
            .expect("EDI page boundary");

        for marker in [
            "edi-deadline-route-header",
            "edi-deadline-status-strip",
            "edi-deadline-queue-shell",
            "edi-compact-filter-row",
            "edi-queue-table-region",
            "edi-deadline-inspector",
            "\"Deadline-driven tender queue\"",
            "\"Next tender deadline\"",
            "\"Response Issues\"",
            "edi_next_tender_deadline_label(&visible_tenders.get())",
            "edi_queue_count(&visible_tenders.get(), \"expiring_soon\")",
        ] {
            assert!(
                page_source.contains(marker),
                "missing queue shell marker {marker}"
            );
        }
        for selector in [
            ".edi-deadline-route-header",
            ".edi-deadline-status-strip",
            ".edi-deadline-queue-shell",
            ".edi-compact-filter-row",
            ".edi-queue-table-region",
        ] {
            assert!(styles.contains(selector), "missing {selector}");
        }
        assert!(source.contains("fn edi_next_tender_deadline_label"));
        assert!(source.contains("fn edi_queue_count"));
    }

    #[test]
    fn edi_tender_status_indicators_show_required_operator_states() {
        let source = include_str!("edi.rs");
        let styles = include_str!("../../styles.css");
        let page_source = source
            .split("pub fn EdiPage")
            .nth(1)
            .expect("EDI page source")
            .split("fn edi_default_saved_views")
            .next()
            .expect("EDI page boundary");

        for marker in [
            "edi-status-indicator-row",
            "edi-status-indicator-new",
            "edi-status-indicator-review",
            "edi-status-indicator-pricing",
            "edi-status-indicator-capacity",
            "edi-status-indicator-expiring",
            "edi-status-indicator-failed",
            "\"New\"",
            "\"Pending Review\"",
            "\"Needs Pricing\"",
            "\"Needs Capacity\"",
            "\"Expiring Soon\"",
            "\"Failed Response\"",
            "edi_queue_count(&visible_tenders.get(), \"needs_pricing\")",
            "edi_queue_count(&visible_tenders.get(), \"needs_capacity\")",
        ] {
            assert!(
                page_source.contains(marker),
                "missing status indicator marker {marker}"
            );
        }
        for selector in [
            ".edi-status-indicator-row",
            ".edi-status-indicator",
            ".edi-status-indicator-new",
            ".edi-status-indicator-review",
            ".edi-status-indicator-pricing",
            ".edi-status-indicator-capacity",
            ".edi-status-indicator-expiring",
            ".edi-status-indicator-failed",
        ] {
            assert!(styles.contains(selector), "missing {selector}");
        }
    }

    #[test]
    fn edi_tender_columns_hide_restricted_financial_fields_without_permission() {
        let labels: Vec<&str> = edi_visible_table_columns(&[])
            .iter()
            .map(|column| column.label)
            .collect();

        assert!(!labels.contains(&"Rate"));
        assert!(labels.contains(&"Next Action"));
    }

    #[test]
    fn edi_tender_rows_are_mapped_from_backend_records_without_demo_values() {
        let row = EdiTenderRow::from_record(EdiTenderRecord {
            id: "tender-123".to_string(),
            source: "edi".to_string(),
            customer: "Acme Foods".to_string(),
            inbound_receipt: Some(EdiTenderInboundReceiptRecord {
                source: Some("edi".to_string()),
                partner: Some("Acme AS2".to_string()),
                control_number: Some("ISA000000088".to_string()),
                payload_hash: Some("sha256:payload-42".to_string()),
                received_at: Some("2026-05-25T12:05:00Z".to_string()),
                correlation_id: Some("corr-inbound-1".to_string()),
                malformed: false,
                malformed_reason: None,
                retention_policy: Some("90 days".to_string()),
                raw_payload_stored: true,
                audit_route: Some(
                    "/api/loadboard/loads/tenders/tender-123/inbound-receipt/audit".to_string(),
                ),
            }),
            trading_partner: Some("Acme 204".to_string()),
            partner_account: Some("ACME-204".to_string()),
            partner_contact: Some("edi@acme.example".to_string()),
            communication_channel: Some("as2".to_string()),
            integration_state: Some("connected".to_string()),
            partner_config_route: Some("/edi/partners/acme-204".to_string()),
            partner_connection_state: Some("degraded".to_string()),
            partner_last_inbound_at: Some("2026-05-27T14:10:00Z".to_string()),
            partner_last_outbound_at: Some("2026-05-27T14:05:00Z".to_string()),
            partner_failed_message_count: Some(7),
            partner_ack_delay: Some("18 min".to_string()),
            partner_retry_backlog_count: Some(4),
            partner_health_route: Some(
                "/api/loadboard/loads/tenders/partners/health?customer=Acme%20Foods&partner=Acme%20204"
                    .to_string(),
            ),
            partner_affected_tenders_route: Some(
                "/edi?customer=Acme%20Foods&partner=Acme%20204&exception=partner_health"
                    .to_string(),
            ),
            partner_health_alert_state: Some("threshold_exceeded".to_string()),
            partner_health_alert_threshold: Some(
                "5 failed messages or 15 min ack delay".to_string(),
            ),
            request_change_supported: true,
            request_change_route: Some(
                "/api/loadboard/loads/tenders/tender-123/request-change".to_string(),
            ),
            request_change_fields: vec!["rate".to_string(), "pickup_at".to_string()],
            request_change_ack_state: Some("ack_pending".to_string()),
            hold_route: Some("/api/loadboard/loads/tenders/tender-123/hold".to_string()),
            hold_release_route: Some(
                "/api/loadboard/loads/tenders/tender-123/hold/release".to_string(),
            ),
            hold_state: Some("not_held".to_string()),
            assign_owner_route: Some("/api/loadboard/loads/tenders/tender-123/owner".to_string()),
            owner_assignment_actor: Some("dispatcher@sabertms.com".to_string()),
            owner_assignment_at: Some("2026-05-25T12:50:00Z".to_string()),
            owner_assignment_reason: Some("pricing_review".to_string()),
            owner_notification_state: Some("queued".to_string()),
            origin: "Dallas, TX".to_string(),
            destination: "Atlanta, GA".to_string(),
            pickup_at: "2026-05-25T14:00:00Z".to_string(),
            delivery_at: "2026-05-26T09:30:00Z".to_string(),
            route_timezone: Some("America/Chicago".to_string()),
            stops: vec![EdiTenderStopRecord {
                sequence: 1,
                kind: Some("pickup".to_string()),
                location: Some("Dallas, TX".to_string()),
                window_start: Some("2026-05-25T14:00:00Z".to_string()),
                window_end: Some("2026-05-25T15:00:00Z".to_string()),
                facility: Some("Dallas DC".to_string()),
                appointment: Some("Required".to_string()),
            }],
            response_deadline_at: Some("2026-05-25T13:00:00Z".to_string()),
            response_sla_state: Some("expiring_soon".to_string()),
            response_sla_alert_route: Some(
                "/api/loadboard/loads/tenders/tender-123/response-sla/alerts".to_string(),
            ),
            response_sla_priority: Some("high".to_string()),
            response_sla_customer_critical: true,
            response_sla_audit_state: Some("recorded".to_string()),
            response_sla_alerts: vec![EdiTenderResponseSlaAlertRecord {
                kind: "deadline".to_string(),
                state: Some("active".to_string()),
                priority: Some("high".to_string()),
                detail: Some("Customer-critical tender expires inside thirty minutes".to_string()),
                route: Some(
                    "/api/loadboard/loads/tenders/tender-123/response-sla/alerts/alert-1"
                        .to_string(),
                ),
            }],
            tender_version: Some(3),
            current_tender_version: Some(4),
            previous_tender_version: Some(2),
            superseded_by_tender_id: Some("tender-123-v4".to_string()),
            tender_revision_route: Some(
                "/api/loadboard/loads/tenders/tender-123/revisions".to_string(),
            ),
            tender_revision_audit_state: Some("recorded".to_string()),
            tender_update_state: Some("superseded".to_string()),
            tender_revision_changes: vec![EdiTenderRevisionChangeRecord {
                field: "pickup_at".to_string(),
                previous: Some("2026-05-25T14:00:00Z".to_string()),
                current: Some("2026-05-25T16:00:00Z".to_string()),
                source: Some("customer_204_update".to_string()),
                changed_at: Some("2026-05-25T12:55:00Z".to_string()),
            }],
            cancellation_state: Some("canceled".to_string()),
            cancellation_received_at: Some("2026-05-25T13:05:00Z".to_string()),
            cancellation_reason_code: Some("customer_canceled".to_string()),
            cancellation_source: Some("edi_204_cancellation".to_string()),
            cancellation_route: Some(
                "/api/loadboard/loads/tenders/tender-123/cancellation".to_string(),
            ),
            cancellation_audit_state: Some("recorded".to_string()),
            cancellation_notification_state: Some("owner_notified".to_string()),
            cancellation_related_load_state: Some("cancel_pending_dispatch_review".to_string()),
            partner_ack_state: Some("acknowledged".to_string()),
            partner_ack_control_number: Some("ACK-204-77".to_string()),
            partner_ack_payload_route: Some(
                "/api/loadboard/loads/tenders/tender-123/acknowledgments/ACK-204-77/payload"
                    .to_string(),
            ),
            partner_ack_received_at: Some("2026-05-25T13:10:00Z".to_string()),
            partner_ack_deadline_at: Some("2026-05-25T13:30:00Z".to_string()),
            partner_ack_timeout_state: Some("on_time".to_string()),
            partner_ack_rejection_reason: None,
            partner_ack_audit_state: Some("recorded".to_string()),
            partner_ack_route: Some(
                "/api/loadboard/loads/tenders/tender-123/acknowledgments".to_string(),
            ),
            response_deadline_source: Some("customer_calendar".to_string()),
            response_deadline_timezone: Some("America/Chicago".to_string()),
            response_deadline_business_window: Some("Mon-Fri 08:00-17:00".to_string()),
            response_deadline_after_hours_rule: Some("next_business_open".to_string()),
            response_deadline_calendar_state: Some("business_hours_applied".to_string()),
            response_deadline_holiday_name: Some("Memorial Day observed".to_string()),
            mode: Some("truckload".to_string()),
            equipment: Some("dry_van".to_string()),
            weight: Some("43000".to_string()),
            commodity: Some("Frozen meals".to_string()),
            dimensions: Some("48x40 pallets".to_string()),
            temperature: Some("-10F to 0F".to_string()),
            hazmat: Some("No".to_string()),
            accessorials: vec!["Liftgate".to_string()],
            special_instructions: Some("Maintain seal".to_string()),
            auto_accept_blockers: vec!["Temperature requirement".to_string()],
            auto_accept_rule_route: Some(
                "/api/loadboard/loads/tenders/auto-accept-rules".to_string(),
            ),
            auto_accept_execution_route: Some(
                "/api/loadboard/loads/tenders/tender-123/auto-accept".to_string(),
            ),
            auto_accept_execution_state: Some("blocked".to_string()),
            auto_accept_audit_state: Some("recorded".to_string()),
            auto_accept_rules: vec![EdiTenderAutoAcceptRuleRecord {
                category: "customer".to_string(),
                state: Some("passed".to_string()),
                detail: Some("Customer allows auto-accept".to_string()),
                blocking: false,
            }],
            auto_reject_rule_route: Some(
                "/api/loadboard/loads/tenders/auto-reject-rules".to_string(),
            ),
            auto_reject_execution_route: Some(
                "/api/loadboard/loads/tenders/tender-123/auto-reject".to_string(),
            ),
            auto_reject_execution_state: Some("eligible".to_string()),
            auto_reject_audit_state: Some("recorded".to_string()),
            auto_reject_reason_code: Some("unsupported_requirements".to_string()),
            auto_reject_rules: vec![EdiTenderAutoRejectRuleRecord {
                category: "requirements".to_string(),
                state: Some("blocked".to_string()),
                detail: Some("Customer requested unsupported hazmat handling".to_string()),
                blocking: true,
            }],
            handling_rule_route: Some("/api/loadboard/loads/tenders/handling-rules".to_string()),
            handling_rule_conflict_route: Some(
                "/api/loadboard/loads/tenders/handling-rules/conflicts".to_string(),
            ),
            handling_rule_conflict_state: Some("clear".to_string()),
            handling_rule_audit_state: Some("recorded".to_string()),
            handling_rules: vec![
                EdiTenderHandlingRuleRecord {
                    scope: "customer".to_string(),
                    category: "deadline".to_string(),
                    state: Some("passed".to_string()),
                    detail: Some("Customer allows two hour response window".to_string()),
                    action: Some("deadline_policy".to_string()),
                    blocking: false,
                },
                EdiTenderHandlingRuleRecord {
                    scope: "lane".to_string(),
                    category: "load_creation".to_string(),
                    state: Some("blocked".to_string()),
                    detail: Some("Dallas to Atlanta requires manual load creation".to_string()),
                    action: Some("manual_create_load".to_string()),
                    blocking: true,
                },
            ],
            rate: Some("2450.00".to_string()),
            expected_revenue: Some("2900.00".to_string()),
            fuel_surcharge: Some("350.00".to_string()),
            accessorial_total: Some("100.00".to_string()),
            margin_estimate: Some("14%".to_string()),
            pricing_notes: Some("Fuel index pending confirmation".to_string()),
            pricing_review_route: Some("/edi?tender=tender-123&action=pricing_review".to_string()),
            pricing_review_queue: Some("pricing-desk".to_string()),
            pricing_review_outcome: Some("pending".to_string()),
            pricing_notification_state: Some("queued".to_string()),
            pricing_audit_state: Some("recorded".to_string()),
            pricing_rules: vec![EdiTenderPricingRuleRecord {
                category: "missing_rate".to_string(),
                state: Some("blocked".to_string()),
                detail: Some("Tendered rate missing from customer 204".to_string()),
                blocking: true,
            }],
            capacity_state: Some("needs_capacity".to_string()),
            lane_capacity: Some("Tight Dallas to Atlanta".to_string()),
            carrier_availability: Some("2 eligible carriers".to_string()),
            equipment_availability: Some("Dry van available".to_string()),
            internal_constraints: vec!["Driver hours review".to_string()],
            capacity_source: Some("Capacity service 2026-05-25 12:10".to_string()),
            capacity_review_route: Some(
                "/edi?tender=tender-123&action=capacity_review".to_string(),
            ),
            capacity_review_queue: Some("capacity-desk".to_string()),
            capacity_review_outcome: Some("pending".to_string()),
            capacity_notification_state: Some("configured".to_string()),
            capacity_blocker_task_route: Some(
                "/tasks?source=edi_tender&tender=tender-123".to_string(),
            ),
            capacity_audit_state: Some("recorded".to_string()),
            capacity_rules: vec![EdiTenderCapacityRuleRecord {
                category: "carrier_coverage".to_string(),
                state: Some("review".to_string()),
                detail: Some("Two eligible carriers require confirmation".to_string()),
                blocking: true,
            }],
            pricing_state: Some("ready".to_string()),
            conflict_state: Some("clear".to_string()),
            payload_identifier: Some("ISA-88 GS-44 ST-204".to_string()),
            duplicate_candidates: vec![EdiTenderDuplicateCandidateRecord {
                id: "tender-122".to_string(),
                customer: Some("Acme Foods".to_string()),
                trading_partner: Some("Acme 204".to_string()),
                references: vec!["ISA-88".to_string()],
                origin: Some("Dallas, TX".to_string()),
                destination: Some("Atlanta, GA".to_string()),
                pickup_at: Some("2026-05-25T14:00:00Z".to_string()),
                delivery_at: Some("2026-05-26T09:30:00Z".to_string()),
                payload_identifier: Some("ISA-88 GS-44 ST-204".to_string()),
                state: Some("received".to_string()),
                route_target: Some("/edi?tender=tender-122".to_string()),
            }],
            duplicate_resolution_route: Some(
                "/edi?tender=tender-123&action=resolve_duplicate".to_string(),
            ),
            validation_state: Some("valid".to_string()),
            validation_route: Some("/api/loadboard/loads/tenders/tender-123/validate".to_string()),
            validation_audit_state: Some("recorded".to_string()),
            validation_checks: vec![EdiTenderValidationCheckRecord {
                category: "required".to_string(),
                state: Some("passed".to_string()),
                detail: Some("Required tender fields present".to_string()),
            }],
            validation_errors: vec![EdiTenderValidationIssueRecord {
                code: "invalid_equipment".to_string(),
                field: Some("equipment".to_string()),
                message: Some("Equipment code is invalid".to_string()),
                segment: Some("N7".to_string()),
                blocking: true,
                correction_route: Some("/edi?tender=tender-123&field=equipment".to_string()),
            }],
            edi_api_state: Some("parsed".to_string()),
            response_retry_route: Some(
                "/api/loadboard/loads/tenders/tender-123/responses/retry".to_string(),
            ),
            response_retry_state: Some("ready".to_string()),
            response_retry_rate_limit_state: Some("available".to_string()),
            response_retry_last_failure: Some("HTTP 503 TOKEN=abc".to_string()),
            task_creation_route: Some("/api/dashboard/actions/create-task".to_string()),
            active_task_route: None,
            active_task_condition: None,
            task_creation_audit_state: Some("Ready".to_string()),
            internal_notes: vec![EdiTenderInternalNoteRecord {
                id: "note-1".to_string(),
                author: Some("ops@sabertms.com".to_string()),
                created_at: Some("2026-05-25T12:55:00Z".to_string()),
                body: Some("Review TOKEN=abc before accept".to_string()),
                visibility: Some("internal".to_string()),
                restricted: false,
                delete_route: Some(
                    "/api/loadboard/loads/tenders/tender-123/notes/note-1".to_string(),
                ),
            }],
            internal_note_create_route: Some(
                "/api/loadboard/loads/tenders/tender-123/notes".to_string(),
            ),
            internal_note_audit_state: Some("recorded".to_string()),
            parser_version: Some("x12-204-v3".to_string()),
            parse_result: Some("parsed".to_string()),
            parse_route: Some("/api/loadboard/loads/tenders/tender-123/parse".to_string()),
            parse_failure_route: Some(
                "/api/loadboard/loads/tenders/tender-123/dead-letter".to_string(),
            ),
            parse_failure_destination: Some("validation".to_string()),
            parse_audit_state: Some("recorded".to_string()),
            control_numbers: vec![
                "ISA-88".to_string(),
                "GS-44".to_string(),
                "ST-204".to_string(),
            ],
            parsed_payload_fields: vec![EdiTenderParsedFieldRecord {
                field: "customer".to_string(),
                value: Some("Acme Foods".to_string()),
                segment: Some("N1*BT".to_string()),
                raw_path: Some("N1[BT].name".to_string()),
                validation_errors: Vec::new(),
            }],
            raw_payload: Some("ISA*00*SECRET~B2**LOAD-42~".to_string()),
            raw_payload_audit_route: Some(
                "/api/loadboard/loads/tenders/tender-123/raw-payload/audit".to_string(),
            ),
            raw_payload_retention_window: Some("90 days".to_string()),
            parsed_payload_retention_window: Some("1 year".to_string()),
            acknowledgment_retention_window: Some("1 year".to_string()),
            response_payload_retention_window: Some("1 year".to_string()),
            parser_log_retention_window: Some("30 days".to_string()),
            payload_retention_hold_state: Some("none".to_string()),
            payload_retention_hold_reason: None,
            payload_cleanup_route: Some(
                "/api/loadboard/loads/tenders/tender-123/payload-retention/cleanup".to_string(),
            ),
            payload_hard_delete_route: Some(
                "/api/loadboard/loads/tenders/tender-123/payload-retention/hard-delete".to_string(),
            ),
            payload_hard_delete_state: Some("restricted".to_string()),
            payload_retention_audit_state: Some("recorded".to_string()),
            payload_replay_state: Some("ready".to_string()),
            payload_replay_scope: Some("inbound_and_outbound".to_string()),
            payload_replay_route: Some(
                "/api/loadboard/loads/tenders/tender-123/payload-replay".to_string(),
            ),
            payload_replay_idempotency_key: Some(
                "edi-tender:tender-123:payload-replay:inbound_and_outbound".to_string(),
            ),
            payload_backfill_state: Some("queued".to_string()),
            payload_backfill_route: Some(
                "/api/loadboard/loads/tenders/payload-backfill".to_string(),
            ),
            payload_backfill_idempotency_key: Some(
                "edi-tenders:payload-backfill:parser-v4:migration".to_string(),
            ),
            payload_replay_success_count: Some(12),
            payload_replay_skipped_count: Some(3),
            payload_replay_conflict_count: Some(1),
            payload_replay_failure_count: Some(0),
            payload_replay_audit_state: Some("recorded".to_string()),
            dead_letter_state: Some("queued".to_string()),
            dead_letter_direction: Some("inbound".to_string()),
            dead_letter_reason: Some("Malformed N1 segment TOKEN=abc".to_string()),
            dead_letter_retry_eligible: Some("yes".to_string()),
            dead_letter_retry_count: Some(2),
            dead_letter_next_retry_at: Some("2026-05-27T16:30:00Z".to_string()),
            dead_letter_retry_route: Some(
                "/api/loadboard/loads/tenders/tender-123/dead-letter/retry".to_string(),
            ),
            dead_letter_suppress_route: Some(
                "/api/loadboard/loads/tenders/tender-123/dead-letter/suppress".to_string(),
            ),
            dead_letter_correction_route: Some(
                "/api/loadboard/loads/tenders/tender-123/dead-letter/correct".to_string(),
            ),
            dead_letter_audit_state: Some("recorded".to_string()),
            owner: Some("ops@sabertms.com".to_string()),
            references: vec!["ISA-88".to_string(), "BOL-42".to_string()],
            state: "received".to_string(),
            load_id: None,
            related_load_route: Some("/loads/load-42".to_string()),
            link_existing_load_route: Some(
                "/api/loadboard/loads/tenders/tender-123/link-load".to_string(),
            ),
            link_existing_load_candidate: Some("LD-42".to_string()),
            link_existing_load_state: Some("compatible".to_string()),
            link_existing_load_audit_state: Some("recorded".to_string()),
            load_creation_route: Some(
                "/api/loadboard/loads/tenders/tender-123/create-load".to_string(),
            ),
            load_creation_state: Some("created".to_string()),
            load_creation_mapping_state: Some("complete".to_string()),
            load_creation_audit_state: Some("recorded".to_string()),
            load_rollback_state: Some("not_required".to_string()),
            load_rollback_route: Some(
                "/api/loadboard/loads/tenders/tender-123/load-rollback".to_string(),
            ),
            load_rollback_reason: Some("No rollback required TOKEN=abc".to_string()),
            load_rollback_outcome: Some("not_required".to_string()),
            load_rollback_audit_state: Some("recorded".to_string()),
            load_rollback_orphan_guard: Some("clear".to_string()),
            load_rollback_duplicate_guard: Some("clear".to_string()),
            load_rollback_acceptance_guard: Some("clear".to_string()),
            response_history: vec![EdiTenderResponseEventRecord {
                kind: "accept".to_string(),
                actor: Some("ops@sabertms.com".to_string()),
                source: Some("Saber TMS".to_string()),
                timestamp: Some("2026-05-25T12:46:00Z".to_string()),
                channel: Some("AS2".to_string()),
                control_number: Some("ST204".to_string()),
                result: Some("sent".to_string()),
                detail: Some("ACK queued".to_string()),
            }],
            audit_trail: vec![EdiTenderAuditEventRecord {
                event: "pricing_action".to_string(),
                actor: Some("ops@sabertms.com".to_string()),
                route: Some("PATCH /api/loadboard/loads/tenders/tender-123".to_string()),
                operation: Some("rate_update".to_string()),
                timestamp: Some("2026-05-25T12:47:00Z".to_string()),
                correlation_id: Some("corr-rate-1".to_string()),
                source: Some("Saber TMS".to_string()),
                detail: Some("rate TOKEN abc".to_string()),
            }],
            created_at: "2026-05-25T12:15:00Z".to_string(),
            updated_at: "2026-05-25T12:45:00Z".to_string(),
            route_target: Some("/loads/tenders/tender-123".to_string()),
        });

        assert_eq!(row.tender_id, "tender-123");
        assert_eq!(row.customer, "Acme Foods");
        assert_eq!(
            row.inbound_receipt,
            EdiTenderInboundReceipt {
                source: "EDI".to_string(),
                partner: "Acme AS2".to_string(),
                control_number: "ISA000000088".to_string(),
                payload_hash: "sha256:payload-42".to_string(),
                received_at: "2026-05-25 12:05".to_string(),
                correlation_id: "corr-inbound-1".to_string(),
                malformed: false,
                malformed_reason: "-".to_string(),
                retention_policy: "90 days".to_string(),
                raw_payload_stored: true,
                audit_route: "/api/loadboard/loads/tenders/tender-123/inbound-receipt/audit"
                    .to_string(),
            }
        );
        assert_eq!(row.partner, "Acme 204");
        assert_eq!(row.partner_account, "ACME-204");
        assert_eq!(row.partner_contact, "edi@acme.example");
        assert_eq!(row.communication_channel, "AS2");
        assert_eq!(row.integration_state, "Connected");
        assert_eq!(row.partner_config_route, "/edi/partners/acme-204");
        assert_eq!(row.partner_connection_state, "Degraded");
        assert_eq!(row.partner_last_inbound_at, "2026-05-27 14:10");
        assert_eq!(row.partner_last_outbound_at, "2026-05-27 14:05");
        assert_eq!(row.partner_failed_message_count, "7");
        assert_eq!(row.partner_ack_delay, "18 min");
        assert_eq!(row.partner_retry_backlog_count, "4");
        assert_eq!(
            row.partner_health_route,
            "/api/loadboard/loads/tenders/partners/health?customer=Acme%20Foods&partner=Acme%20204"
        );
        assert_eq!(
            row.partner_affected_tenders_route,
            "/edi?customer=Acme%20Foods&partner=Acme%20204&exception=partner_health"
        );
        assert_eq!(row.partner_health_alert_state, "Threshold Exceeded");
        assert_eq!(
            row.partner_health_alert_threshold,
            "5 failed messages or 15 min ack delay"
        );
        assert!(row.request_change_supported);
        assert_eq!(
            row.request_change_route,
            "/api/loadboard/loads/tenders/tender-123/request-change"
        );
        assert_eq!(
            row.request_change_fields,
            vec!["rate".to_string(), "pickup_at".to_string()]
        );
        assert_eq!(row.request_change_ack_state, "Ack Pending");
        assert_eq!(
            row.hold_route,
            "/api/loadboard/loads/tenders/tender-123/hold"
        );
        assert_eq!(
            row.hold_release_route,
            "/api/loadboard/loads/tenders/tender-123/hold/release"
        );
        assert_eq!(row.hold_state, "Not Held");
        assert_eq!(
            row.assign_owner_route,
            "/api/loadboard/loads/tenders/tender-123/owner"
        );
        assert_eq!(row.owner_assignment_actor, "dispatcher@sabertms.com");
        assert_eq!(row.owner_assignment_at, "2026-05-25 12:50");
        assert_eq!(row.owner_assignment_reason, "pricing_review");
        assert_eq!(row.owner_notification_state, "Queued");
        assert_eq!(row.status, "Received");
        assert_eq!(row.response_deadline, "2026-05-25 13:00");
        assert_eq!(row.response_sla_state, "Expiring Soon");
        assert_eq!(
            row.response_sla_alert_route,
            "/api/loadboard/loads/tenders/tender-123/response-sla/alerts"
        );
        assert_eq!(row.response_sla_priority, "High");
        assert!(row.response_sla_customer_critical);
        assert_eq!(row.response_sla_audit_state, "Recorded");
        assert_eq!(
            row.response_sla_alerts,
            vec![EdiTenderResponseSlaAlert {
                kind: "Deadline".to_string(),
                state: "Active".to_string(),
                priority: "High".to_string(),
                detail: "Customer-critical tender expires inside thirty minutes".to_string(),
                route: "/api/loadboard/loads/tenders/tender-123/response-sla/alerts/alert-1"
                    .to_string(),
            }]
        );
        assert_eq!(row.tender_version, "3");
        assert_eq!(row.current_tender_version, "4");
        assert_eq!(row.previous_tender_version, "2");
        assert_eq!(row.superseded_by_tender_id, "tender-123-v4");
        assert_eq!(
            row.tender_revision_route,
            "/api/loadboard/loads/tenders/tender-123/revisions"
        );
        assert_eq!(row.tender_revision_audit_state, "Recorded");
        assert_eq!(row.tender_update_state, "Superseded");
        assert_eq!(
            row.tender_revision_changes,
            vec![EdiTenderRevisionChange {
                field: "Pickup At".to_string(),
                previous: "2026-05-25 14:00".to_string(),
                current: "2026-05-25 16:00".to_string(),
                source: "Customer 204 Update".to_string(),
                changed_at: "2026-05-25 12:55".to_string(),
            }]
        );
        assert_eq!(row.cancellation_state, "Canceled");
        assert_eq!(row.cancellation_received_at, "2026-05-25 13:05");
        assert_eq!(row.cancellation_reason_code, "customer_canceled");
        assert_eq!(row.cancellation_source, "EDI 204 Cancellation");
        assert_eq!(
            row.cancellation_route,
            "/api/loadboard/loads/tenders/tender-123/cancellation"
        );
        assert_eq!(row.cancellation_audit_state, "Recorded");
        assert_eq!(row.cancellation_notification_state, "Owner Notified");
        assert_eq!(
            row.cancellation_related_load_state,
            "Cancel Pending Dispatch Review"
        );
        assert_eq!(row.partner_ack_state, "Acknowledged");
        assert_eq!(row.partner_ack_control_number, "ACK-204-77");
        assert_eq!(
            row.partner_ack_payload_route,
            "/api/loadboard/loads/tenders/tender-123/acknowledgments/ACK-204-77/payload"
        );
        assert_eq!(row.partner_ack_received_at, "2026-05-25 13:10");
        assert_eq!(row.partner_ack_deadline_at, "2026-05-25 13:30");
        assert_eq!(row.partner_ack_timeout_state, "On Time");
        assert_eq!(row.partner_ack_rejection_reason, "-");
        assert_eq!(row.partner_ack_audit_state, "Recorded");
        assert_eq!(
            row.partner_ack_route,
            "/api/loadboard/loads/tenders/tender-123/acknowledgments"
        );
        assert_eq!(row.response_deadline_source, "Customer Calendar");
        assert_eq!(row.response_deadline_timezone, "America/Chicago");
        assert_eq!(row.response_deadline_business_window, "Mon-Fri 08:00-17:00");
        assert_eq!(row.response_deadline_after_hours_rule, "Next Business Open");
        assert_eq!(
            row.response_deadline_calendar_state,
            "Business Hours Applied"
        );
        assert_eq!(row.response_deadline_holiday_name, "Memorial Day observed");
        assert_eq!(row.pickup, "2026-05-25 14:00");
        assert_eq!(row.delivery, "2026-05-26 09:30");
        assert_eq!(row.route_timezone, "America/Chicago");
        assert_eq!(
            row.stops,
            vec![EdiTenderStop::new(
                1,
                "Pickup",
                "Dallas, TX",
                "2026-05-25 14:00",
                "2026-05-25 15:00",
                "Dallas DC",
                "Required",
            )]
        );
        assert_eq!(row.mode, "Truckload");
        assert_eq!(row.equipment, "Dry Van");
        assert_eq!(row.weight, "43000");
        assert_eq!(row.commodity, "Frozen meals");
        assert_eq!(row.dimensions, "48x40 pallets");
        assert_eq!(row.temperature, "-10F to 0F");
        assert_eq!(row.hazmat, "No");
        assert_eq!(row.accessorials, vec!["Liftgate".to_string()]);
        assert_eq!(row.special_instructions, "Maintain seal");
        assert_eq!(
            row.auto_accept_blockers,
            vec!["Temperature requirement".to_string()]
        );
        assert_eq!(
            row.auto_accept_rule_route,
            "/api/loadboard/loads/tenders/auto-accept-rules"
        );
        assert_eq!(
            row.auto_accept_execution_route,
            "/api/loadboard/loads/tenders/tender-123/auto-accept"
        );
        assert_eq!(row.auto_accept_execution_state, "Blocked");
        assert_eq!(row.auto_accept_audit_state, "Recorded");
        assert_eq!(
            row.auto_accept_rules,
            vec![EdiTenderAutoAcceptRule {
                category: "Customer".to_string(),
                state: "Passed".to_string(),
                detail: "Customer allows auto-accept".to_string(),
                blocking: false,
            }]
        );
        assert_eq!(
            row.auto_reject_rule_route,
            "/api/loadboard/loads/tenders/auto-reject-rules"
        );
        assert_eq!(
            row.auto_reject_execution_route,
            "/api/loadboard/loads/tenders/tender-123/auto-reject"
        );
        assert_eq!(row.auto_reject_execution_state, "Eligible");
        assert_eq!(row.auto_reject_audit_state, "Recorded");
        assert_eq!(row.auto_reject_reason_code, "unsupported_requirements");
        assert_eq!(
            row.auto_reject_rules,
            vec![EdiTenderAutoRejectRule {
                category: "Requirements".to_string(),
                state: "Blocked".to_string(),
                detail: "Customer requested unsupported hazmat handling".to_string(),
                blocking: true,
            }]
        );
        assert_eq!(
            row.handling_rule_route,
            "/api/loadboard/loads/tenders/handling-rules"
        );
        assert_eq!(
            row.handling_rule_conflict_route,
            "/api/loadboard/loads/tenders/handling-rules/conflicts"
        );
        assert_eq!(row.handling_rule_conflict_state, "Clear");
        assert_eq!(row.handling_rule_audit_state, "Recorded");
        assert_eq!(
            row.handling_rules,
            vec![
                EdiTenderHandlingRule {
                    scope: "Customer".to_string(),
                    category: "Deadline".to_string(),
                    state: "Passed".to_string(),
                    detail: "Customer allows two hour response window".to_string(),
                    action: "deadline_policy".to_string(),
                    blocking: false,
                },
                EdiTenderHandlingRule {
                    scope: "Lane".to_string(),
                    category: "Load Creation".to_string(),
                    state: "Blocked".to_string(),
                    detail: "Dallas to Atlanta requires manual load creation".to_string(),
                    action: "manual_create_load".to_string(),
                    blocking: true,
                },
            ]
        );
        assert_eq!(row.rate, "2450.00");
        assert_eq!(row.expected_revenue, "2900.00");
        assert_eq!(row.fuel_surcharge, "350.00");
        assert_eq!(row.accessorial_total, "100.00");
        assert_eq!(row.margin, "14%");
        assert_eq!(row.pricing_notes, "Fuel index pending confirmation");
        assert_eq!(
            row.pricing_review_route,
            "/edi?tender=tender-123&action=pricing_review"
        );
        assert_eq!(row.pricing_review_queue, "pricing-desk");
        assert_eq!(row.pricing_review_outcome, "Pending");
        assert_eq!(row.pricing_notification_state, "Queued");
        assert_eq!(row.pricing_audit_state, "Recorded");
        assert_eq!(
            row.pricing_rules,
            vec![EdiTenderPricingRule {
                category: "Missing Rate".to_string(),
                state: "Blocked".to_string(),
                detail: "Tendered rate missing from customer 204".to_string(),
                blocking: true,
            }]
        );
        assert_eq!(row.capacity, "Needs Capacity");
        assert_eq!(row.lane_capacity, "Tight Dallas to Atlanta");
        assert_eq!(row.carrier_availability, "2 eligible carriers");
        assert_eq!(row.equipment_availability, "Dry van available");
        assert_eq!(
            row.internal_constraints,
            vec!["Driver hours review".to_string()]
        );
        assert_eq!(row.capacity_source, "Capacity service 2026-05-25 12:10");
        assert_eq!(
            row.capacity_review_route,
            "/edi?tender=tender-123&action=capacity_review"
        );
        assert_eq!(row.capacity_review_queue, "capacity-desk");
        assert_eq!(row.capacity_review_outcome, "Pending");
        assert_eq!(row.capacity_notification_state, "Configured");
        assert_eq!(
            row.capacity_blocker_task_route,
            "/tasks?source=edi_tender&tender=tender-123"
        );
        assert_eq!(row.capacity_audit_state, "Recorded");
        assert_eq!(
            row.capacity_rules,
            vec![EdiTenderCapacityRule {
                category: "Carrier Coverage".to_string(),
                state: "Review".to_string(),
                detail: "Two eligible carriers require confirmation".to_string(),
                blocking: true,
            }]
        );
        assert_eq!(row.pricing, "Ready");
        assert_eq!(row.conflict, "Clear");
        assert_eq!(row.payload_identifier, "ISA-88 GS-44 ST-204");
        assert_eq!(
            row.duplicate_candidates,
            vec![EdiTenderDuplicateCandidate {
                tender_id: "tender-122".to_string(),
                customer: "Acme Foods".to_string(),
                partner: "Acme 204".to_string(),
                reference_text: "ISA-88".to_string(),
                origin: "Dallas, TX".to_string(),
                destination: "Atlanta, GA".to_string(),
                pickup: "2026-05-25 14:00".to_string(),
                delivery: "2026-05-26 09:30".to_string(),
                payload_identifier: "ISA-88 GS-44 ST-204".to_string(),
                status: "Received".to_string(),
                route: "/edi?tender=tender-122".to_string(),
            }]
        );
        assert_eq!(
            row.duplicate_resolution_route,
            "/edi?tender=tender-123&action=resolve_duplicate"
        );
        assert_eq!(
            row.validation_route,
            "/api/loadboard/loads/tenders/tender-123/validate"
        );
        assert_eq!(row.validation_audit_state, "Recorded");
        assert_eq!(
            row.validation_checks,
            vec![EdiTenderValidationCheck {
                category: "Required".to_string(),
                state: "Passed".to_string(),
                detail: "Required tender fields present".to_string(),
            }]
        );
        assert_eq!(
            row.validation_errors,
            vec![EdiTenderValidationIssue {
                code: "invalid_equipment".to_string(),
                field: "equipment".to_string(),
                message: "Equipment code is invalid".to_string(),
                segment: "N7".to_string(),
                blocking: true,
                correction_route: "/edi?tender=tender-123&field=equipment".to_string(),
            }]
        );
        assert_eq!(row.edi_api, "Parsed");
        assert_eq!(
            row.response_retry_route,
            "/api/loadboard/loads/tenders/tender-123/responses/retry"
        );
        assert_eq!(row.response_retry_state, "Ready");
        assert_eq!(row.response_retry_rate_limit_state, "Available");
        assert_eq!(row.response_retry_last_failure, "HTTP 503 [redacted]=abc");
        assert_eq!(row.parser_version, "x12-204-v3");
        assert_eq!(row.parse_result, "Parsed");
        assert_eq!(
            row.parse_route,
            "/api/loadboard/loads/tenders/tender-123/parse"
        );
        assert_eq!(
            row.parse_failure_route,
            "/api/loadboard/loads/tenders/tender-123/dead-letter"
        );
        assert_eq!(row.parse_failure_destination, "Validation");
        assert_eq!(row.parse_audit_state, "Recorded");
        assert_eq!(
            row.control_numbers,
            vec![
                "ISA-88".to_string(),
                "GS-44".to_string(),
                "ST-204".to_string()
            ]
        );
        assert_eq!(
            row.parsed_payload_fields,
            vec![EdiTenderParsedField {
                field: "customer".to_string(),
                value: "Acme Foods".to_string(),
                segment: "N1*BT".to_string(),
                raw_path: "N1[BT].name".to_string(),
                validation_errors: Vec::new(),
            }]
        );
        assert_eq!(row.raw_payload, "ISA*00*SECRET~B2**LOAD-42~");
        assert_eq!(
            row.raw_payload_audit_route,
            "/api/loadboard/loads/tenders/tender-123/raw-payload/audit"
        );
        assert_eq!(row.raw_payload_retention_window, "90 days");
        assert_eq!(row.parsed_payload_retention_window, "1 year");
        assert_eq!(row.acknowledgment_retention_window, "1 year");
        assert_eq!(row.response_payload_retention_window, "1 year");
        assert_eq!(row.parser_log_retention_window, "30 days");
        assert_eq!(row.payload_retention_hold_state, "None");
        assert_eq!(row.payload_retention_hold_reason, "-");
        assert_eq!(
            row.payload_cleanup_route,
            "/api/loadboard/loads/tenders/tender-123/payload-retention/cleanup"
        );
        assert_eq!(
            row.payload_hard_delete_route,
            "/api/loadboard/loads/tenders/tender-123/payload-retention/hard-delete"
        );
        assert_eq!(row.payload_hard_delete_state, "Restricted");
        assert_eq!(row.payload_retention_audit_state, "Recorded");
        assert_eq!(row.payload_replay_state, "Ready");
        assert_eq!(row.payload_replay_scope, "Inbound And Outbound");
        assert_eq!(
            row.payload_replay_route,
            "/api/loadboard/loads/tenders/tender-123/payload-replay"
        );
        assert_eq!(
            row.payload_replay_idempotency_key,
            "edi-tender:tender-123:payload-replay:inbound_and_outbound"
        );
        assert_eq!(row.payload_backfill_state, "Queued");
        assert_eq!(
            row.payload_backfill_route,
            "/api/loadboard/loads/tenders/payload-backfill"
        );
        assert_eq!(
            row.payload_backfill_idempotency_key,
            "edi-tenders:payload-backfill:parser-v4:migration"
        );
        assert_eq!(row.payload_replay_success_count, "12");
        assert_eq!(row.payload_replay_skipped_count, "3");
        assert_eq!(row.payload_replay_conflict_count, "1");
        assert_eq!(row.payload_replay_failure_count, "0");
        assert_eq!(row.payload_replay_audit_state, "Recorded");
        assert_eq!(row.dead_letter_state, "Queued");
        assert_eq!(row.dead_letter_direction, "Inbound");
        assert_eq!(
            row.dead_letter_reason,
            "Malformed N1 segment [redacted]=abc"
        );
        assert_eq!(row.dead_letter_retry_eligible, "Yes");
        assert_eq!(row.dead_letter_retry_count, "2");
        assert_eq!(row.dead_letter_next_retry_at, "2026-05-27 16:30");
        assert_eq!(
            row.dead_letter_retry_route,
            "/api/loadboard/loads/tenders/tender-123/dead-letter/retry"
        );
        assert_eq!(
            row.dead_letter_suppress_route,
            "/api/loadboard/loads/tenders/tender-123/dead-letter/suppress"
        );
        assert_eq!(
            row.dead_letter_correction_route,
            "/api/loadboard/loads/tenders/tender-123/dead-letter/correct"
        );
        assert_eq!(row.dead_letter_audit_state, "Recorded");
        assert_eq!(row.owner, "ops@sabertms.com");
        assert_eq!(row.created, "2026-05-25 12:15");
        assert_eq!(row.updated, "2026-05-25 12:45");
        assert_eq!(row.related_load_route, "/loads/load-42");
        assert_eq!(
            row.link_existing_load_route,
            "/api/loadboard/loads/tenders/tender-123/link-load"
        );
        assert_eq!(row.link_existing_load_candidate, "LD-42");
        assert_eq!(row.link_existing_load_state, "Compatible");
        assert_eq!(row.link_existing_load_audit_state, "Recorded");
        assert_eq!(
            row.load_creation_route,
            "/api/loadboard/loads/tenders/tender-123/create-load"
        );
        assert_eq!(row.load_creation_state, "Created");
        assert_eq!(row.load_creation_mapping_state, "Complete");
        assert_eq!(row.load_creation_audit_state, "Recorded");
        assert_eq!(row.load_rollback_state, "Not Required");
        assert_eq!(
            row.load_rollback_route,
            "/api/loadboard/loads/tenders/tender-123/load-rollback"
        );
        assert_eq!(
            row.load_rollback_reason,
            "No rollback required [redacted]=abc"
        );
        assert_eq!(row.load_rollback_outcome, "Not Required");
        assert_eq!(row.load_rollback_audit_state, "Recorded");
        assert_eq!(row.load_rollback_orphan_guard, "Clear");
        assert_eq!(row.load_rollback_duplicate_guard, "Clear");
        assert_eq!(row.load_rollback_acceptance_guard, "Clear");
        assert_eq!(
            row.response_history,
            vec![EdiTenderResponseEvent {
                kind: "Accept".to_string(),
                actor: "ops@sabertms.com".to_string(),
                source: "Saber TMS".to_string(),
                timestamp: "2026-05-25 12:46".to_string(),
                channel: "AS2".to_string(),
                control_number: "ST204".to_string(),
                result: "Sent".to_string(),
                detail: "ACK queued".to_string(),
            }]
        );
        assert_eq!(
            row.audit_trail,
            vec![EdiTenderAuditEvent {
                event: "Pricing Action".to_string(),
                actor: "ops@sabertms.com".to_string(),
                route: "PATCH /api/loadboard/loads/tenders/tender-123".to_string(),
                operation: "Rate Update".to_string(),
                timestamp: "2026-05-25 12:47".to_string(),
                correlation_id: "corr-rate-1".to_string(),
                source: "Saber TMS".to_string(),
                detail: "rate [redacted] abc".to_string(),
            }]
        );
        assert_eq!(row.route_target, "/loads/tenders/tender-123");
    }

    #[test]
    fn edi_tender_saved_views_include_required_operator_queues() {
        let labels: Vec<String> = edi_default_saved_views()
            .iter()
            .map(|view| view.label.clone())
            .collect();

        assert_eq!(
            labels,
            vec![
                "New".to_string(),
                "Pending Review".to_string(),
                "Auto Accept".to_string(),
                "Needs Pricing".to_string(),
                "Needs Capacity".to_string(),
                "Rejected".to_string(),
                "Accepted".to_string(),
                "Expiring Soon".to_string(),
                "Failed Responses".to_string(),
                "Ack Issues".to_string(),
                "Duplicate / Conflict".to_string(),
            ]
        );

        assert!(
            edi_default_saved_views()
                .iter()
                .all(|view| !view.filter.is_empty() && !view.label.contains("Tenders")),
            "saved views should use compact operator-facing labels"
        );
    }

    #[test]
    fn edi_tender_queue_tabs_are_clickable_saved_view_filters() {
        assert_eq!(edi_tender_tab_filter("Incoming"), Some("new_tenders"));
        assert_eq!(
            edi_tender_tab_filter("Pending Review"),
            Some("pending_review")
        );
        assert_eq!(edi_tender_tab_filter("Accepted"), Some("accepted"));
        assert_eq!(edi_tender_tab_filter("Rejected"), Some("rejected"));
        assert_eq!(
            edi_tender_tab_filter("Response Issues"),
            Some("failed_responses")
        );

        let mut selected = "new_tenders".to_string();
        assert!(edi_apply_tender_tab("Rejected", &mut selected));
        assert_eq!(selected, "rejected");
        assert!(!edi_apply_tender_tab("Unknown", &mut selected));
        assert_eq!(selected, "rejected");
    }

    #[test]
    fn edi_tender_primary_queue_tabs_stay_exact_and_ordered() {
        assert_eq!(
            EDI_TENDER_TABS,
            &[
                "Incoming",
                "Pending Review",
                "Accepted",
                "Rejected",
                "Response Issues"
            ]
        );

        let source = include_str!("edi.rs");
        let page_source = source
            .split("pub fn EdiPage")
            .nth(1)
            .expect("EDI page source")
            .split("fn edi_default_saved_views")
            .next()
            .expect("EDI page boundary");

        assert!(page_source.contains("<nav class=\"queue-tabs\" aria-label=\"EDI tender queues\">"));
        assert!(page_source.contains("EDI_TENDER_TABS.iter().map(|tab|"));
        assert!(!page_source.contains("Auto Accept</button>"));
        assert!(!page_source.contains("Needs Pricing</button>"));
        assert!(!page_source.contains("Needs Capacity</button>"));
    }

    #[test]
    fn edi_tender_table_is_first_useful_queue_surface() {
        let source = include_str!("edi.rs");
        let page_source = source
            .split("pub fn EdiPage")
            .nth(1)
            .expect("EDI page source")
            .split("fn edi_default_saved_views")
            .next()
            .expect("EDI page boundary");

        let table_index = page_source
            .find("edi-queue-table-region")
            .expect("table region should exist");
        for delayed_surface in [
            "edi-preference-bar",
            "edi-command-bar",
            "edi-advanced-filter-panel",
            "edi-filter-chip-row",
            "edi-pagination-footer",
            "edi-saved-view-bar",
            "edi-selected-tender-summary",
        ] {
            let delayed_index = page_source
                .find(delayed_surface)
                .unwrap_or_else(|| panic!("missing delayed surface {delayed_surface}"));
            assert!(
                table_index < delayed_index,
                "table should appear before {delayed_surface}"
            );
        }
        assert_eq!(page_source.matches("edi-queue-table-region").count(), 1);
    }

    #[test]
    fn edi_tender_view_controls_live_inside_table_settings() {
        let source = include_str!("edi.rs");
        let styles = include_str!("../../styles.css");
        let page_source = source
            .split("pub fn EdiPage")
            .nth(1)
            .expect("EDI page source")
            .split("fn edi_default_saved_views")
            .next()
            .expect("EDI page boundary");
        let preference_source = page_source
            .split("class=\"edi-preference-bar\"")
            .nth(1)
            .expect("preference bar")
            .split("class=\"edi-command-bar\"")
            .next()
            .expect("preference bar boundary");

        for marker in [
            "class=\"edi-table-settings\"",
            "aria-label=\"EDI tender table settings\"",
            "\"View\"",
            "\"Table settings\"",
            "\"Density\"",
            "\"Inspector\"",
            "\"Compact\"",
            "\"Comfort\"",
            "\"Columns\"",
            "\"Standard\"",
            "\"Wide\"",
        ] {
            assert!(
                preference_source.contains(marker),
                "table settings missing {marker}"
            );
        }
        assert!(
            preference_source.find("\"View\"").unwrap()
                < preference_source.find("\"Compact\"").unwrap()
        );
        assert!(
            preference_source.find("\"View\"").unwrap()
                < preference_source.find("\"Columns\"").unwrap()
        );
        assert!(
            preference_source.find("\"View\"").unwrap()
                < preference_source.find("\"Standard\"").unwrap()
        );

        for selector in [
            ".edi-table-settings",
            ".edi-table-settings-panel",
            ".edi-table-settings-group",
            ".edi-table-settings-label",
        ] {
            assert!(styles.contains(selector), "missing {selector}");
        }
    }

    #[test]
    fn edi_tender_bulk_actions_only_show_after_selection() {
        let source = include_str!("edi.rs");
        let styles = include_str!("../../styles.css");
        let page_source = source
            .split("pub fn EdiPage")
            .nth(1)
            .expect("EDI page source")
            .split("fn edi_default_saved_views")
            .next()
            .expect("EDI page boundary");
        let command_actions = page_source
            .split("class=\"edi-command-actions\"")
            .nth(1)
            .expect("command actions")
            .split("class=\"edi-advanced-filter-disclosure\"")
            .next()
            .expect("command actions boundary");

        for marker in [
            "selected_tender.get().map(|row|",
            "class=\"edi-selected-action-bar\"",
            "class=\"edi-selected-count\"",
            "\"1 selected\"",
            "\"Assign task\"",
            "\"Accept\"",
            "\"Reject\"",
            "\"Request pricing\"",
            "\"More\"",
            "class=\"edi-selected-more-menu\"",
            "\"Bulk preview\"",
        ] {
            assert!(
                command_actions.contains(marker),
                "missing selected action marker {marker}"
            );
        }
        assert!(!command_actions.contains(">\"Task\"</button>"));
        assert!(!command_actions.contains(">\"Bulk\"</button>"));

        for selector in [
            ".edi-selected-action-bar",
            ".edi-selected-count",
            ".edi-selected-more-menu",
        ] {
            assert!(styles.contains(selector), "missing {selector}");
        }
    }

    #[test]
    fn edi_secondary_chip_rows_are_filters_or_saved_views_only() {
        let source = include_str!("edi.rs");
        let styles = include_str!("../../styles.css");
        let page_source = source
            .split("pub fn EdiPage")
            .nth(1)
            .expect("EDI page source")
            .split("fn edi_default_saved_views")
            .next()
            .expect("EDI page boundary");

        for marker in [
            "edi-secondary-filter-surface",
            "edi-active-filter-surface",
            "edi-saved-view-surface",
            "edi-secondary-filter-label",
            "\"Active filters\"",
            "\"Saved view presets\"",
            "aria-label=\"Active EDI tender filter chips\"",
            "aria-label=\"EDI tender saved view presets\"",
            "active_edi_filter_chips(&command_filters.get(), &permissions.get())",
            "edi_all_saved_views(&custom_saved_views.get())",
        ] {
            assert!(
                page_source.contains(marker),
                "missing secondary chip marker {marker}"
            );
        }

        let primary_tabs_index = page_source.find("<nav class=\"queue-tabs\"").unwrap();
        let filter_surface_index = page_source.find("edi-active-filter-surface").unwrap();
        let saved_view_index = page_source.find("edi-saved-view-surface").unwrap();
        assert!(primary_tabs_index < filter_surface_index);
        assert!(primary_tabs_index < saved_view_index);
        assert_eq!(page_source.matches("<nav class=\"queue-tabs\"").count(), 1);
        assert!(!page_source.contains("aria-label=\"EDI tender saved view navigation\""));

        for selector in [
            ".edi-secondary-filter-surface",
            ".edi-secondary-filter-label",
            ".edi-saved-view-list button.active",
        ] {
            assert!(styles.contains(selector), "missing {selector}");
        }
    }

    #[test]
    fn edi_compact_filter_row_keeps_only_primary_filters() {
        let source = include_str!("edi.rs");
        let styles = include_str!("../../styles.css");
        let page_source = source
            .split("pub fn EdiPage")
            .nth(1)
            .expect("EDI page source")
            .split("fn edi_default_saved_views")
            .next()
            .expect("EDI page boundary");
        let compact_source = page_source
            .split("edi-command-filters edi-compact-filter-row")
            .nth(1)
            .expect("compact filter row")
            .split("<div class=\"edi-command-actions\">")
            .next()
            .expect("compact filter row boundary");
        let advanced_source = page_source
            .split("edi-advanced-filter-disclosure")
            .nth(1)
            .expect("advanced filter disclosure")
            .split("edi-secondary-filter-surface edi-active-filter-surface")
            .next()
            .expect("advanced filter disclosure boundary");

        for marker in [
            "Search EDI tenders",
            "aria-label=\"Status\"",
            "aria-label=\"Customer\"",
            "aria-label=\"Partner\"",
            "aria-label=\"Response deadline\"",
            "aria-label=\"Lane\"",
        ] {
            assert!(
                compact_source.contains(marker),
                "missing compact filter {marker}"
            );
        }
        for advanced_marker in [
            "aria-label=\"Date range\"",
            "aria-label=\"Mode\"",
            "aria-label=\"Exception\"",
            "aria-label=\"Sort EDI tenders\"",
            "aria-label=\"Owner\"",
            "aria-label=\"Pickup window\"",
            "aria-label=\"Delivery window\"",
            "aria-label=\"Updated\"",
            "aria-label=\"Equipment\"",
            "aria-label=\"Commodity\"",
            "aria-label=\"Pricing state\"",
            "aria-label=\"Capacity state\"",
            "aria-label=\"Duplicate state\"",
        ] {
            assert!(
                !compact_source.contains(advanced_marker),
                "advanced filter {advanced_marker} should not be in the compact row"
            );
            assert!(
                advanced_source.contains(advanced_marker),
                "advanced disclosure missing {advanced_marker}"
            );
        }
        assert!(advanced_source.contains("\"More filters\""));
        assert!(styles.contains(".edi-advanced-filter-disclosure"));
    }

    #[test]
    fn edi_tender_saved_view_storage_keys_are_user_scoped() {
        assert_eq!(
            edi_saved_views_storage_key("ops@saber.test"),
            "sabertms.edi.saved-views.ops@saber.test"
        );
        assert_eq!(
            edi_selected_view_storage_key("ops@saber.test"),
            "sabertms.edi.selected-view.ops@saber.test"
        );
        assert_eq!(
            edi_saved_views_storage_key(""),
            "sabertms.edi.saved-views.workspace"
        );
    }

    #[test]
    fn edi_tender_user_preferences_are_scoped_normalized_and_resettable() {
        let defaults = edi_default_user_preferences();
        assert_eq!(defaults.density, "compact");
        assert_eq!(defaults.selected_view, "new_tenders");
        assert_eq!(defaults.sort, "updated_desc");
        assert_eq!(defaults.inspector_width, "standard");
        assert_eq!(
            edi_preferences_storage_key("Ops@Saber.Test"),
            "sabertms.edi.preferences.ops@saber.test"
        );
        assert_eq!(edi_backend_preferences_route(), EDI_USER_PREFERENCES_ROUTE);

        let preferences = normalize_edi_user_preferences(EdiUserPreferences {
            hidden_columns: vec![
                "rate".to_string(),
                "tender_id".to_string(),
                "bad_column".to_string(),
                "rate".to_string(),
            ],
            density: "Comfort".to_string(),
            selected_view: "needs_pricing".to_string(),
            sort: "deadline-asc".to_string(),
            filters: EdiCommandFilters {
                sort: "pickup-desc".to_string(),
                limit: "1000".to_string(),
                cursor: "-10".to_string(),
                ..Default::default()
            },
            inspector_width: "expanded".to_string(),
            custom_saved_views: vec![
                EdiSavedView {
                    id: "custom_lane".to_string(),
                    label: "Lane".to_string(),
                    filter: "needs_capacity".to_string(),
                    custom: true,
                },
                EdiSavedView {
                    id: "bad".to_string(),
                    label: String::new(),
                    filter: String::new(),
                    custom: true,
                },
            ],
        });

        assert_eq!(preferences.hidden_columns, vec!["rate".to_string()]);
        assert_eq!(preferences.density, "comfortable");
        assert_eq!(preferences.sort, "deadline_asc");
        assert_eq!(preferences.filters.sort, "pickup_desc");
        assert_eq!(preferences.filters.limit, "100");
        assert_eq!(preferences.filters.cursor, "0");
        assert_eq!(preferences.inspector_width, "wide");
        assert_eq!(preferences.custom_saved_views.len(), 1);
    }

    #[test]
    fn edi_tender_preference_columns_preserve_required_and_permissioned_fields() {
        let permissions = vec!["loads.tenders.pricing".to_string()];
        let hidden = vec![
            "tender_id".to_string(),
            "customer".to_string(),
            "rate".to_string(),
        ];
        let columns = edi_visible_preference_columns(&permissions, &hidden);
        let ids = columns.iter().map(|column| column.id).collect::<Vec<_>>();

        assert!(ids.contains(&"tender_id"));
        assert!(!ids.contains(&"customer"));
        assert!(!ids.contains(&"rate"));
        assert!(!ids.contains(&"margin"));
        assert_eq!(
            edi_toggle_hidden_column(&["customer".to_string()], "customer"),
            Vec::<String>::new()
        );
        assert_eq!(
            edi_toggle_hidden_column(&[], "customer"),
            vec!["customer".to_string()]
        );
    }

    #[test]
    fn edi_tender_saved_views_filter_backend_rows_without_demo_data() {
        let rows = vec![
            EdiTenderRow {
                tender_id: "new-1".to_string(),
                status: "Received".to_string(),
                pricing: "Ready".to_string(),
                capacity: "Ready".to_string(),
                conflict: "Clear".to_string(),
                edi_api: "Parsed".to_string(),
                response_deadline: "2099-05-25 13:00".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "blocked-auto-1".to_string(),
                status: "Received".to_string(),
                pricing: "Ready".to_string(),
                capacity: "Ready".to_string(),
                conflict: "Clear".to_string(),
                edi_api: "Parsed".to_string(),
                response_deadline: "2099-05-25 13:00".to_string(),
                auto_accept_blockers: vec!["Lane rule failed".to_string()],
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "pricing-1".to_string(),
                status: "Pending Review".to_string(),
                pricing: "Needs Pricing".to_string(),
                capacity: "Ready".to_string(),
                conflict: "Clear".to_string(),
                edi_api: "Parsed".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "conflict-1".to_string(),
                status: "Received".to_string(),
                pricing: "Ready".to_string(),
                capacity: "Ready".to_string(),
                conflict: "Duplicate".to_string(),
                edi_api: "Parsed".to_string(),
                ..test_edi_row()
            },
        ];

        let needs_pricing = edi_apply_saved_view(&rows, "needs_pricing");
        assert_eq!(needs_pricing.len(), 1);
        assert_eq!(needs_pricing[0].tender_id, "pricing-1");

        let conflicts = edi_apply_saved_view(&rows, "duplicate_conflict");
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].tender_id, "conflict-1");

        let auto_accept = edi_apply_saved_view(&rows, "auto_accept");
        assert_eq!(auto_accept.len(), 1);
        assert_eq!(auto_accept[0].tender_id, "new-1");
    }

    #[test]
    fn edi_tender_custom_saved_views_reuse_their_persisted_filter() {
        let rows = vec![
            EdiTenderRow {
                tender_id: "accepted-1".to_string(),
                status: "Accepted".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "received-1".to_string(),
                status: "Received".to_string(),
                ..test_edi_row()
            },
        ];
        let custom = vec![EdiSavedView {
            id: "custom_customer_accepts".to_string(),
            label: "Customer Accepts".to_string(),
            filter: "accepted".to_string(),
            custom: true,
        }];

        let filtered = edi_apply_saved_view_with_custom(&rows, "custom_customer_accepts", &custom);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].tender_id, "accepted-1");
    }

    #[test]
    fn edi_tender_command_bar_exposes_compact_required_controls() {
        let controls: Vec<&str> = edi_command_bar_controls()
            .iter()
            .map(|control| control.id)
            .collect();

        assert_eq!(
            controls,
            vec![
                "q",
                "lifecycle",
                "customer",
                "partner",
                "date_range",
                "deadline",
                "lane",
                "mode",
                "exception",
                "refresh",
                "export",
                "bulk",
                "create_task",
            ]
        );
        assert!(
            edi_command_bar_controls()
                .iter()
                .all(|control| control.label.len() <= 11),
            "command labels must stay compact"
        );
    }

    #[test]
    fn edi_tender_command_filters_round_trip_through_url() {
        let filters = EdiCommandFilters {
            query: "ACME 204".to_string(),
            status: "pending_review".to_string(),
            customer: "Acme".to_string(),
            partner: "Partner A".to_string(),
            date_range: "this_week".to_string(),
            deadline: "expiring_soon".to_string(),
            lane: "DAL-ATL".to_string(),
            mode: "truckload".to_string(),
            exception: "needs_pricing".to_string(),
            ..Default::default()
        };

        let route = edi_command_route(&filters);
        assert!(route.starts_with("/edi?"));
        assert!(route.contains("q=ACME%20204"));
        assert!(route.contains("status=pending_review"));
        assert!(route.contains("partner=Partner%20A"));
        assert!(route.contains("exception=needs_pricing"));

        let parsed = EdiCommandFilters::from_pairs(&[
            ("q", "ACME 204"),
            ("status", "pending_review"),
            ("customer", "Acme"),
            ("partner", "Partner A"),
            ("date_range", "this_week"),
            ("deadline", "expiring_soon"),
            ("lane", "DAL-ATL"),
            ("mode", "truckload"),
            ("exception", "needs_pricing"),
        ]);
        assert_eq!(parsed, filters);
    }

    #[test]
    fn edi_tender_command_actions_are_permission_gated() {
        let no_export = edi_command_permissions(&["documents.read".to_string()]);
        assert!(!no_export.can_export);
        assert!(!no_export.can_bulk_review);
        assert!(!no_export.can_create_task);

        let export = edi_command_permissions(&["loads.export".to_string()]);
        assert!(export.can_export);

        let bulk = edi_command_permissions(&["loads.tenders.read".to_string()]);
        assert!(bulk.can_bulk_review);

        let task_create = edi_command_permissions(&["tasks.create".to_string()]);
        assert!(task_create.can_create_task);

        let admin = edi_command_permissions(&["search.admin".to_string()]);
        assert!(admin.can_export);
        assert!(admin.can_bulk_review);
        assert!(admin.can_create_task);
    }

    #[test]
    fn edi_tender_bulk_action_uses_route_preview_confirmation_permissions_and_idempotency() {
        let tenders = vec![
            "T-100".to_string(),
            "T-100".to_string(),
            "T-200".to_string(),
            " ".to_string(),
        ];
        let preview = edi_tender_bulk_action(
            "bulk accept",
            &tenders,
            &[
                "loads.tenders.read".to_string(),
                "loads.tenders.accept".to_string(),
            ],
            false,
        );

        assert_eq!(preview.action, "accept");
        assert_eq!(preview.method, "POST");
        assert_eq!(preview.route, EDI_TENDER_BULK_ROUTE);
        assert_eq!(preview.csrf_header, "x-sabertms-csrf: loads.v1");
        assert_eq!(preview.idempotency_header, "idempotency-key");
        assert_eq!(
            preview.idempotency_key,
            "edi-tender:bulk:accept:t-100-t-200:preview"
        );
        assert!(!preview.confirmed);
        assert_eq!(preview.tender_ids, vec!["T-100", "T-200"]);
        assert_eq!(preview.duplicate_count, 1);
        assert_eq!(preview.disabled_reason, None);
        assert_eq!(preview.audit_preview, "customer_tender_bulk_preview");
        assert_eq!(preview.audit_confirmed, "customer_tender_bulk_confirmed");

        let confirmed = edi_tender_bulk_action(
            "mark reviewed",
            &["T-300".to_string()],
            &[
                "loads.tenders.read".to_string(),
                "loads.tenders.validation_correction".to_string(),
            ],
            true,
        );
        assert_eq!(confirmed.action, "mark_reviewed");
        assert!(confirmed.confirmed);
        assert_eq!(
            confirmed.idempotency_key,
            "edi-tender:bulk:mark_reviewed:t-300:confirmed"
        );

        let no_permission = edi_tender_bulk_action(
            "reject",
            &["T-400".to_string()],
            &["documents.read".to_string()],
            false,
        );
        assert_eq!(
            no_permission.disabled_reason,
            Some("Bulk review requires permission")
        );

        let no_action_permission = edi_tender_bulk_action(
            "reject",
            &["T-400".to_string()],
            &["loads.tenders.read".to_string()],
            false,
        );
        assert_eq!(
            no_action_permission.disabled_reason,
            Some("Bulk action requires permission")
        );

        let empty =
            edi_tender_bulk_action("export", &[], &["loads.tenders.export".to_string()], false);
        assert_eq!(empty.disabled_reason, Some("No tender selected"));
    }

    #[test]
    fn edi_tender_permission_policy_gates_controls_and_hides_restricted_data() {
        let row = EdiTenderRow {
            tender_id: "T-PERM".to_string(),
            status: "Pending Review".to_string(),
            response_deadline: "2026-05-25 13:45".to_string(),
            time_remaining: "15m".to_string(),
            pricing: "Pricing Required".to_string(),
            pricing_review_route: "/api/loadboard/loads/tenders/T-PERM/pricing-review".to_string(),
            pricing_review_queue: "pricing-desk".to_string(),
            capacity: "Capacity Required".to_string(),
            capacity_review_route: "/api/loadboard/loads/tenders/T-PERM/capacity-review"
                .to_string(),
            capacity_review_queue: "capacity-desk".to_string(),
            duplicate_resolution_route: "/api/loadboard/loads/tenders/T-PERM/duplicates"
                .to_string(),
            validation_route: "/api/loadboard/loads/tenders/T-PERM/validate".to_string(),
            validation: "Validation Failed".to_string(),
            validation_errors: vec![EdiTenderValidationIssue {
                code: "missing_weight".to_string(),
                field: "weight".to_string(),
                message: "Weight is required".to_string(),
                segment: "L5".to_string(),
                blocking: true,
                correction_route: "/api/loadboard/loads/tenders/T-PERM/validation/missing_weight"
                    .to_string(),
            }],
            response_retry_route: "/api/loadboard/loads/tenders/T-PERM/retry-response".to_string(),
            response_retry_state: "Ready".to_string(),
            response_retry_rate_limit_state: "Available".to_string(),
            edi_api: "Response Failed".to_string(),
            hold_route: "/api/loadboard/loads/tenders/T-PERM/hold".to_string(),
            assign_owner_route: "/api/loadboard/loads/tenders/T-PERM/owner".to_string(),
            load_creation_route: "/api/loadboard/loads/tenders/T-PERM/create-load".to_string(),
            partner_config_route: "/api/loadboard/loads/tenders/partners/stloads/config"
                .to_string(),
            handling_rule_route: "/api/loadboard/loads/tenders/handling-rules".to_string(),
            raw_payload: "ISA*00*SECRET~".to_string(),
            raw_payload_audit_route: "/api/loadboard/loads/tenders/T-PERM/raw/audit".to_string(),
            rate: "2450.00".to_string(),
            margin: "18%".to_string(),
            ..test_edi_row()
        };
        let read_only = vec!["loads.read".to_string()];

        assert_eq!(
            edi_tender_export_action(&EdiCommandFilters::default(), &read_only, 1).disabled_reason,
            Some("Export requires permission")
        );
        assert_eq!(
            edi_accept_tender_action(&row, &read_only).state,
            "Restricted"
        );
        assert_eq!(
            edi_reject_tender_action(&row, &read_only, "customer_declined", None).state,
            "Restricted"
        );
        assert_eq!(
            edi_hold_tender_action(&row, &read_only, "capacity_review", "ops@sabertms.com").state,
            "Restricted"
        );
        assert_eq!(
            edi_assign_owner_action(&row, &read_only, "ops@sabertms.com", None).state,
            "Restricted"
        );
        assert_eq!(
            edi_pricing_review_action(&row, &read_only, Some("rate_validation")).state,
            "Restricted"
        );
        assert_eq!(
            edi_capacity_review_action(&row, &read_only, Some("coverage_validation")).state,
            "Restricted"
        );
        assert_eq!(
            edi_mark_duplicate_action(&row, &read_only, Some("same reference")).state,
            "Restricted"
        );
        assert_eq!(
            edi_validation_resolution_action(&row, &read_only, Some("fix")).state,
            "Restricted"
        );
        assert_eq!(
            edi_failed_response_retry_action(&row, &read_only).state,
            "Restricted"
        );
        assert_eq!(
            edi_create_load_from_tender_action(&row, &read_only).state,
            "Restricted"
        );

        let pricing_rows = edi_pricing_revenue_rows(&row, &["loads.accounting".to_string()]);
        assert!(pricing_rows
            .iter()
            .any(|row| row.label == "Rate" && row.value == "2450.00"));
        assert!(pricing_rows
            .iter()
            .any(|row| row.label == "Review" && row.value == "Restricted"));

        let capacity_rows = edi_capacity_check_rows(&row, &read_only);
        assert!(capacity_rows
            .iter()
            .any(|row| row.label == "Review" && row.value == "Restricted"));

        let payload_rows = edi_payload_rows(&row, &read_only);
        assert!(payload_rows
            .iter()
            .any(|row| row.label == "Raw" && row.value == "Restricted"));

        let partner_rows = edi_customer_partner_rows(&row, &read_only);
        assert!(partner_rows
            .iter()
            .any(|row| row.label == "Config" && row.value == "Restricted"));

        let rule_rows = edi_tender_action_rows(&row, &read_only);
        assert!(rule_rows
            .iter()
            .any(|row| row.label == "Rules Route" && row.value == "Restricted"));
    }

    #[test]
    fn edi_tender_specific_permissions_gate_each_control_family() {
        let row = EdiTenderRow {
            tender_id: "T-SPECIFIC".to_string(),
            status: "Pending Review".to_string(),
            pricing: "Pricing Required".to_string(),
            rate: "2450.00".to_string(),
            margin: "18%".to_string(),
            pricing_review_route: "/api/loadboard/loads/tenders/T-SPECIFIC/pricing-review"
                .to_string(),
            capacity: "Capacity Required".to_string(),
            capacity_review_route: "/api/loadboard/loads/tenders/T-SPECIFIC/capacity-review"
                .to_string(),
            conflict: "Duplicate".to_string(),
            duplicate_resolution_route:
                "/api/loadboard/loads/tenders/T-SPECIFIC/duplicate-resolution".to_string(),
            validation: "Validation Failed".to_string(),
            validation_route: "/api/loadboard/loads/tenders/T-SPECIFIC/validation-resolution"
                .to_string(),
            validation_errors: vec![EdiTenderValidationIssue {
                code: "missing_weight".to_string(),
                field: "weight".to_string(),
                message: "Weight is required".to_string(),
                segment: "L5".to_string(),
                blocking: true,
                correction_route: "/api/loadboard/loads/tenders/T-SPECIFIC/validation-resolution"
                    .to_string(),
            }],
            edi_api: "Response Failed".to_string(),
            response_retry_route: "/api/loadboard/loads/tenders/T-SPECIFIC/retry-response"
                .to_string(),
            response_retry_state: "Ready".to_string(),
            response_retry_rate_limit_state: "Available".to_string(),
            hold_route: "/api/loadboard/loads/tenders/T-SPECIFIC/hold".to_string(),
            assign_owner_route: "/api/loadboard/loads/tenders/T-SPECIFIC/owner".to_string(),
            load_creation_route: "/api/loadboard/loads/tenders/T-SPECIFIC/create-load".to_string(),
            raw_payload: "ISA*00*SECRET~".to_string(),
            handling_rule_route: "/api/loadboard/loads/tenders/auto-reject-rules".to_string(),
            partner_config_route: "/api/loadboard/loads/tenders/partners/stloads/config"
                .to_string(),
            ..test_edi_row()
        };

        assert!(edi_has_permission(
            &["loads.tenders.admin".to_string()],
            "loads.tenders.read"
        ));
        assert!(
            edi_visible_table_columns(&["loads.tenders.pricing".to_string()])
                .iter()
                .any(|column| column.id == "rate")
        );
        assert!(
            edi_visible_table_columns(&["loads.tenders.margin".to_string()])
                .iter()
                .any(|column| column.id == "margin")
        );
        assert_eq!(
            edi_tender_export_action(
                &EdiCommandFilters::default(),
                &["loads.tenders.export".to_string()],
                1,
            )
            .disabled_reason,
            None
        );
        assert!(
            edi_payload_rows(&row, &["loads.tenders.raw_payload".to_string()])
                .iter()
                .any(|payload_row| payload_row.label == "Raw" && payload_row.value != "Restricted")
        );
        assert!(
            edi_pricing_revenue_rows(&row, &["loads.tenders.pricing_review".to_string()])
                .iter()
                .any(|pricing_row| pricing_row.label == "Review"
                    && pricing_row.value != "Restricted")
        );
        assert!(
            edi_capacity_check_rows(&row, &["loads.tenders.capacity_review".to_string()])
                .iter()
                .any(|capacity_row| capacity_row.label == "Review"
                    && capacity_row.value != "Restricted")
        );
        assert!(edi_duplicate_conflict_rows(
            &row,
            &["loads.tenders.duplicate_resolution".to_string()],
        )
        .iter()
        .any(
            |duplicate_row| duplicate_row.label == "Resolve" && duplicate_row.value != "Restricted"
        ));
        assert!(edi_validation_error_rows(
            &row,
            &["loads.tenders.validation_correction".to_string()],
        )
        .iter()
        .any(|validation_row| validation_row.label == "Validate Route"
            && validation_row.value != "Restricted"));
        let eligible = EdiTenderRow {
            status: "Received".to_string(),
            response_deadline: "2099-05-25 13:45".to_string(),
            time_remaining: "2h".to_string(),
            pricing: "Ready".to_string(),
            capacity: "Ready".to_string(),
            conflict: "Clear".to_string(),
            validation: "Valid".to_string(),
            validation_errors: Vec::new(),
            related_load: "-".to_string(),
            ..row.clone()
        };
        assert!(edi_accept_tender_action(&eligible, &["loads.tenders.accept".to_string()]).enabled);
        assert!(
            edi_reject_tender_action(
                &eligible,
                &["loads.tenders.reject".to_string()],
                "customer_declined",
                None
            )
            .enabled
        );
        assert!(
            edi_hold_tender_action(
                &eligible,
                &["loads.tenders.hold".to_string()],
                "customer_declined",
                "ops@sabertms.com",
            )
            .enabled
        );
        assert!(
            edi_assign_owner_action(
                &eligible,
                &["loads.tenders.assign".to_string()],
                "ops@sabertms.com",
                None,
            )
            .enabled
        );
        assert!(
            edi_failed_response_retry_action(
                &EdiTenderRow {
                    edi_api: "Response Failed".to_string(),
                    validation: "Valid".to_string(),
                    validation_errors: Vec::new(),
                    ..eligible.clone()
                },
                &["loads.tenders.retry".to_string()],
            )
            .enabled
        );
        assert!(
            edi_create_load_from_tender_action(
                &EdiTenderRow {
                    status: "Accepted".to_string(),
                    pricing: "Ready".to_string(),
                    capacity: "Ready".to_string(),
                    load_creation_state: "Ready".to_string(),
                    related_load: "-".to_string(),
                    ..eligible.clone()
                },
                &["loads.tenders.load_creation".to_string()],
            )
            .enabled
        );
        assert!(
            edi_lane_customer_rule_rows(&row, &["loads.tenders.rules".to_string()])
                .iter()
                .any(|rule_row| rule_row.value != "Restricted")
        );
        assert!(
            edi_customer_partner_rows(&row, &["loads.tenders.partner_admin".to_string()])
                .iter()
                .any(|partner_row| partner_row.label == "Config"
                    && partner_row.value != "Restricted")
        );
    }

    #[test]
    fn edi_tender_export_action_uses_filtered_sorted_route_columns_redaction_and_audit() {
        let filters = EdiCommandFilters {
            query: "STLoads 204".to_string(),
            status: "pending_review".to_string(),
            customer: "Acme Foods".to_string(),
            partner: "Partner A".to_string(),
            owner: "ops@sabertms.com".to_string(),
            lane: "Dallas Atlanta".to_string(),
            pricing_state: "needs_pricing".to_string(),
            sort: "deadline_asc".to_string(),
            limit: "25".to_string(),
            cursor: "50".to_string(),
            ..Default::default()
        };

        let no_export = edi_tender_export_action(&filters, &["loads.read".to_string()], 4);
        assert_eq!(
            no_export.disabled_reason,
            Some("Export requires permission")
        );

        let empty = edi_tender_export_action(&filters, &["loads.export".to_string()], 0);
        assert_eq!(empty.disabled_reason, Some("No tender rows to export"));

        let action = edi_tender_export_action(&filters, &["loads.export".to_string()], 4);
        assert_eq!(
            action.route,
            "/api/loadboard/loads/tenders/export?q=STLoads%20204&status=pending_review&customer=Acme%20Foods&partner=Partner%20A&owner=ops%40sabertms.com&lane=Dallas%20Atlanta&pricing_state=needs_pricing&sort=deadline_asc"
        );
        assert!(action.audit_required);
        assert_eq!(action.disabled_reason, None);
        assert!(action.columns.contains(&"tender_id"));
        assert!(action.columns.contains(&"pricing"));
        assert!(!action.columns.contains(&"rate"));
        assert!(!action.columns.contains(&"margin"));
        assert!(action.redacted_fields.contains(&"raw_payload"));
        assert!(action.redacted_fields.contains(&"partner_contact"));
        assert!(action.redacted_fields.contains(&"financial_details"));

        let accounting = edi_tender_export_action(
            &filters,
            &["loads.export".to_string(), "loads.accounting".to_string()],
            4,
        );
        assert!(accounting.columns.contains(&"rate"));
        assert!(accounting.columns.contains(&"margin"));
    }

    #[test]
    fn edi_tender_command_filters_apply_to_backend_rows() {
        let rows = vec![
            EdiTenderRow {
                tender_id: "edi-1".to_string(),
                customer: "Acme Foods".to_string(),
                partner: "Partner A".to_string(),
                status: "Pending Review".to_string(),
                origin: "Dallas, TX".to_string(),
                destination: "Atlanta, GA".to_string(),
                mode: "Truckload".to_string(),
                pricing: "Needs Pricing".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "edi-2".to_string(),
                customer: "Beta Retail".to_string(),
                partner: "Partner B".to_string(),
                status: "Accepted".to_string(),
                origin: "Austin, TX".to_string(),
                destination: "Denver, CO".to_string(),
                mode: "Intermodal".to_string(),
                pricing: "Ready".to_string(),
                ..test_edi_row()
            },
        ];
        let filters = EdiCommandFilters {
            query: "acme".to_string(),
            status: "pending_review".to_string(),
            partner: "Partner A".to_string(),
            lane: "Dallas Atlanta".to_string(),
            mode: "truckload".to_string(),
            exception: "needs_pricing".to_string(),
            ..Default::default()
        };

        let filtered = edi_apply_command_filters(&rows, &filters);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].tender_id, "edi-1");
    }

    #[test]
    fn edi_tender_search_matches_reference_control_related_load_lane_and_owner() {
        let rows = vec![
            EdiTenderRow {
                tender_id: "edi-1".to_string(),
                customer: "Acme Foods".to_string(),
                partner: "Partner A".to_string(),
                origin: "Dallas, TX".to_string(),
                destination: "Atlanta, GA".to_string(),
                commodity: "Frozen meals".to_string(),
                owner: "edi.ops@sabertms.com".to_string(),
                reference_text: "BOL-42 ISA-000088".to_string(),
                related_load: "LD-7788".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "edi-2".to_string(),
                customer: "Beta Retail".to_string(),
                partner: "Partner B".to_string(),
                origin: "Austin, TX".to_string(),
                destination: "Denver, CO".to_string(),
                commodity: "Dry goods".to_string(),
                owner: "capacity@sabertms.com".to_string(),
                reference_text: "PO-19".to_string(),
                related_load: "-".to_string(),
                ..test_edi_row()
            },
        ];

        for query in [
            "edi-1",
            "Acme",
            "Partner A",
            "Dallas Atlanta",
            "Frozen",
            "BOL-42",
            "ISA-000088",
            "LD-7788",
            "edi.ops",
        ] {
            let filtered = edi_apply_command_filters(
                &rows,
                &EdiCommandFilters {
                    query: query.to_string(),
                    ..Default::default()
                },
            );
            assert_eq!(filtered.len(), 1, "query {query} should match one tender");
            assert_eq!(filtered[0].tender_id, "edi-1");
        }
    }

    #[test]
    fn edi_tender_search_url_omits_empty_query_and_blocks_unfiltered_broad_search() {
        assert_eq!(edi_command_route(&EdiCommandFilters::default()), "/edi");
        assert!(!edi_command_route(&EdiCommandFilters::default()).contains("q="));
        assert!(edi_blocks_broad_empty_search(&EdiCommandFilters::default()));

        let filtered = EdiCommandFilters {
            status: "pending_review".to_string(),
            ..Default::default()
        };
        assert!(!edi_blocks_broad_empty_search(&filtered));
        assert_eq!(edi_command_route(&filtered), "/edi?status=pending_review");
    }

    #[test]
    fn edi_tender_search_input_is_debounced_before_url_navigation() {
        let source = include_str!("edi.rs");

        assert!(source.contains("Timeout::new(350"));
        assert!(source.contains("schedule_edi_search_navigation"));
        assert!(source.contains("let schedule_search_navigation"));
        assert!(source.contains("on:input"));
    }

    #[test]
    fn edi_tender_advanced_filters_round_trip_chips_and_clear_actions() {
        let filters = EdiCommandFilters {
            status: "pending_review".to_string(),
            customer: "Acme".to_string(),
            partner: "Partner A".to_string(),
            owner: "ops@sabertms.com".to_string(),
            deadline: "expiring_soon".to_string(),
            pickup_window: "2026-05-25".to_string(),
            delivery_window: "2026-05-26".to_string(),
            updated: "2026-05-27".to_string(),
            lane: "Dallas Atlanta".to_string(),
            mode: "truckload".to_string(),
            equipment: "dry_van".to_string(),
            commodity: "Frozen".to_string(),
            pricing_state: "needs_pricing".to_string(),
            capacity_state: "needs_capacity".to_string(),
            duplicate_state: "duplicate_conflict".to_string(),
            validation_state: "validation_failed".to_string(),
            edi_api_state: "failed".to_string(),
            exception: "failed_responses".to_string(),
            ..Default::default()
        };

        let route = edi_command_route(&filters);
        assert!(route.contains("owner=ops%40sabertms.com"));
        assert!(route.contains("pickup_window=2026-05-25"));
        assert!(route.contains("delivery_window=2026-05-26"));
        assert!(route.contains("updated=2026-05-27"));
        assert!(route.contains("equipment=dry_van"));
        assert!(route.contains("commodity=Frozen"));
        assert!(route.contains("pricing_state=needs_pricing"));
        assert!(route.contains("capacity_state=needs_capacity"));
        assert!(route.contains("duplicate_state=duplicate_conflict"));
        assert!(route.contains("validation_state=validation_failed"));
        assert!(route.contains("edi_api_state=failed"));
        assert_eq!(
            EdiCommandFilters::from_query_string(route.trim_start_matches("/edi?")),
            filters
        );

        let chips = active_edi_filter_chips(&filters, &["loads.accounting".to_string()]);
        assert_eq!(
            chips
                .iter()
                .map(|chip| (chip.id, chip.label))
                .collect::<Vec<_>>(),
            vec![
                ("status", "Status"),
                ("customer", "Customer"),
                ("partner", "Partner"),
                ("owner", "Owner"),
                ("deadline", "Deadline"),
                ("pickup_window", "Pickup"),
                ("delivery_window", "Delivery"),
                ("updated", "Updated"),
                ("lane", "Lane"),
                ("mode", "Mode"),
                ("equipment", "Equip"),
                ("commodity", "Commodity"),
                ("pricing_state", "Pricing"),
                ("capacity_state", "Capacity"),
                ("duplicate_state", "Duplicate"),
                ("validation_state", "Validation"),
                ("edi_api_state", "EDI/API"),
                ("exception", "Exception"),
            ]
        );

        let cleared = clear_edi_filter(filters.clone(), "equipment");
        assert!(cleared.equipment.is_empty());
        assert_eq!(cleared.customer, filters.customer);
        let updated_cleared = clear_edi_filter(filters.clone(), "updated");
        assert!(updated_cleared.updated.is_empty());
        assert_eq!(updated_cleared.delivery_window, filters.delivery_window);
        assert_eq!(
            clear_edi_filter(filters, "all"),
            EdiCommandFilters::default()
        );
    }

    #[test]
    fn edi_tender_advanced_filters_apply_to_backend_rows_and_hide_restricted_chips() {
        let rows = vec![
            EdiTenderRow {
                tender_id: "edi-advanced-1".to_string(),
                customer: "Acme Foods".to_string(),
                partner: "Partner A".to_string(),
                status: "Pending Review".to_string(),
                response_deadline: "2026-05-25 14:00".to_string(),
                time_remaining: "45m".to_string(),
                origin: "Dallas, TX".to_string(),
                destination: "Atlanta, GA".to_string(),
                pickup: "2026-05-25 18:00".to_string(),
                delivery: "2026-05-26 08:00".to_string(),
                mode: "Truckload".to_string(),
                equipment: "Dry Van".to_string(),
                commodity: "Frozen meals".to_string(),
                pricing: "Needs Pricing".to_string(),
                capacity: "Needs Capacity".to_string(),
                conflict: "Duplicate".to_string(),
                validation: "Validation Failed".to_string(),
                edi_api: "Failed".to_string(),
                owner: "ops@sabertms.com".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "edi-advanced-2".to_string(),
                customer: "Beta Retail".to_string(),
                partner: "Partner B".to_string(),
                status: "Accepted".to_string(),
                response_deadline: "2026-05-27 14:00".to_string(),
                time_remaining: "2d".to_string(),
                origin: "Austin, TX".to_string(),
                destination: "Denver, CO".to_string(),
                pickup: "2026-05-28 18:00".to_string(),
                delivery: "2026-05-29 08:00".to_string(),
                mode: "Intermodal".to_string(),
                equipment: "Reefer".to_string(),
                commodity: "Dry goods".to_string(),
                pricing: "Ready".to_string(),
                capacity: "Ready".to_string(),
                conflict: "Clear".to_string(),
                validation: "Valid".to_string(),
                edi_api: "Parsed".to_string(),
                owner: "capacity@sabertms.com".to_string(),
                ..test_edi_row()
            },
        ];
        let filters = EdiCommandFilters {
            status: "pending_review".to_string(),
            owner: "ops@sabertms.com".to_string(),
            pickup_window: "2026-05-25".to_string(),
            delivery_window: "2026-05-26".to_string(),
            lane: "Dallas Atlanta".to_string(),
            equipment: "dry_van".to_string(),
            commodity: "Frozen".to_string(),
            pricing_state: "needs_pricing".to_string(),
            capacity_state: "needs_capacity".to_string(),
            duplicate_state: "duplicate_conflict".to_string(),
            validation_state: "validation_failed".to_string(),
            edi_api_state: "failed".to_string(),
            ..Default::default()
        };

        let filtered = edi_apply_command_filters(&rows, &filters);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].tender_id, "edi-advanced-1");

        let restricted = active_edi_filter_chips(&filters, &[]);
        assert!(!restricted.iter().any(|chip| chip.id == "pricing_state"));
        assert!(restricted.iter().any(|chip| chip.id == "capacity_state"));
    }

    #[test]
    fn edi_tender_advanced_filters_have_compact_enterprise_controls() {
        let source = include_str!("edi.rs");
        let styles = include_str!("../../styles.css");

        assert!(source.contains("edi-advanced-filter-panel"));
        assert!(source.contains("aria-label=\"Owner\""));
        assert!(source.contains("aria-label=\"Pickup window\""));
        assert!(source.contains("aria-label=\"Delivery window\""));
        assert!(source.contains("aria-label=\"Equipment\""));
        assert!(source.contains("aria-label=\"Commodity\""));
        assert!(source.contains("aria-label=\"Pricing state\""));
        assert!(source.contains("aria-label=\"Capacity state\""));
        assert!(source.contains("aria-label=\"Duplicate state\""));
        assert!(source.contains("aria-label=\"Validation state\""));
        assert!(source.contains("aria-label=\"EDI/API state\""));
        assert!(source.contains("active_edi_filter_chips"));
        assert!(source.contains("clear_edi_filter"));
        assert!(styles.contains(".edi-filter-chip-row"));
        assert!(styles.contains(".edi-advanced-filter-panel"));
    }

    #[test]
    fn edi_tender_overflow_stays_inside_queue_surfaces() {
        let source = include_str!("edi.rs");
        let styles = include_str!("../../styles.css");

        for marker in [
            "class=\"table-wrap edi-table-scroll edi-queue-table-region\"",
            "class=\"edi-command-filters edi-compact-filter-row\"",
            "class=\"edi-advanced-filter-panel\"",
            "class=\"edi-filter-chip-row\"",
            "class=\"edi-saved-view-list\"",
            "class=\"edi-table-settings-panel\"",
        ] {
            assert!(source.contains(marker), "missing overflow surface {marker}");
        }

        for selector in [
            ".edi-page,\n.edi-layout",
            ".edi-work-area",
            ".edi-deadline-queue-shell",
            ".edi-preference-bar",
            ".edi-command-bar",
            ".edi-command-filters",
            ".edi-advanced-filter-disclosure",
            ".edi-advanced-filter-panel",
            ".edi-secondary-filter-surface",
            ".edi-filter-chip-row",
            ".edi-saved-view-bar",
            ".edi-saved-view-list",
            ".edi-table-scroll",
            ".edi-queue-table-region",
        ] {
            assert!(
                styles.contains(selector),
                "missing overflow selector {selector}"
            );
        }

        for rule in [
            "overflow-x: clip",
            "overflow-x: auto",
            "overscroll-behavior-x: contain",
            "max-width: 100%",
            "min-width: 0",
            "scrollbar-gutter: stable",
        ] {
            assert!(styles.contains(rule), "missing overflow rule {rule}");
        }
    }

    #[test]
    fn edi_tender_sort_round_trips_url_and_user_preference_key() {
        let filters = EdiCommandFilters {
            sort: "deadline_asc".to_string(),
            ..Default::default()
        };

        assert_eq!(edi_command_route(&filters), "/edi?sort=deadline_asc");
        assert_eq!(
            EdiCommandFilters::from_query_string("sort=deadline_asc").sort,
            "deadline_asc"
        );
        assert_eq!(
            edi_sort_storage_key("Ops@SaberTMS.com"),
            "sabertms.edi.sort.ops@sabertms.com"
        );
        assert_eq!(edi_sort_storage_key(""), "sabertms.edi.sort.workspace");
        assert_eq!(normalize_edi_sort_token("bad desc"), "updated_desc");
    }

    #[test]
    fn edi_tender_sort_orders_rows_with_deterministic_tie_breakers() {
        let rows = vec![
            EdiTenderRow {
                tender_id: "T-200".to_string(),
                customer: "Beta".to_string(),
                response_deadline: "2026-05-25 10:00".to_string(),
                pickup: "2026-05-25 08:00".to_string(),
                updated: "2026-05-25 12:00".to_string(),
                rate: "2000.00".to_string(),
                margin: "8".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "T-100".to_string(),
                customer: "Acme".to_string(),
                response_deadline: "2026-05-25 10:00".to_string(),
                pickup: "2026-05-25 09:00".to_string(),
                updated: "2026-05-25 12:00".to_string(),
                rate: "3000.00".to_string(),
                margin: "12".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "T-300".to_string(),
                customer: "Acme".to_string(),
                response_deadline: "2026-05-26 10:00".to_string(),
                pickup: "2026-05-24 09:00".to_string(),
                updated: "2026-05-24 12:00".to_string(),
                rate: "1000.00".to_string(),
                margin: "4".to_string(),
                ..test_edi_row()
            },
        ];

        let by_customer = edi_apply_sort(&rows, "customer_asc");
        assert_eq!(
            by_customer
                .iter()
                .map(|row| row.tender_id.as_str())
                .collect::<Vec<_>>(),
            vec!["T-100", "T-300", "T-200"]
        );

        let by_deadline = edi_apply_sort(&rows, "deadline_asc");
        assert_eq!(
            by_deadline
                .iter()
                .map(|row| row.tender_id.as_str())
                .collect::<Vec<_>>(),
            vec!["T-100", "T-200", "T-300"]
        );

        let by_rate = edi_apply_sort(&rows, "rate_desc");
        assert_eq!(
            by_rate
                .iter()
                .map(|row| row.tender_id.as_str())
                .collect::<Vec<_>>(),
            vec!["T-100", "T-200", "T-300"]
        );
    }

    #[test]
    fn edi_tender_sort_controls_are_compact_and_permission_aware() {
        let source = include_str!("edi.rs");

        assert!(source.contains("aria-label=\"Sort EDI tenders\""));
        assert!(source.contains("edi_sort_options"));
        assert!(source.contains("edi_save_sort_preference"));
        assert!(source.contains("edi_load_sort_preference"));
        assert!(source.contains("edi_apply_sort"));
        assert!(source.contains("edi_can_view_financials"));
    }

    #[test]
    fn edi_tender_pagination_route_preserves_cursor_limit_and_sort() {
        let filters = EdiCommandFilters {
            sort: "updated_desc".to_string(),
            limit: "50".to_string(),
            cursor: "100".to_string(),
            ..Default::default()
        };

        assert_eq!(
            edi_tender_data_route(&filters),
            "/api/loadboard/loads/tenders?sort=updated_desc&limit=50&cursor=100&archive_scope=active"
        );
        assert_eq!(
            EdiCommandFilters::from_query_string("limit=25&cursor=50&sort=pickup_asc").limit,
            "25"
        );
        assert_eq!(
            EdiCommandFilters::from_query_string("limit=25&cursor=50&sort=pickup_asc").cursor,
            "50"
        );
        assert_eq!(edi_next_page_filters(&filters, Some(150)).cursor, "150");
        assert_eq!(edi_previous_page_filters(&filters).cursor, "50");
    }

    #[test]
    fn edi_tender_pagination_controls_are_stable_and_preserve_current_rows() {
        let source = include_str!("edi.rs");
        let styles = include_str!("../../styles.css");

        assert!(source.contains("next_cursor"));
        assert!(source.contains("edi-pagination-footer"));
        assert!(source.contains("aria-label=\"EDI tender pagination\""));
        assert!(source.contains("\"Previous\""));
        assert!(source.contains("\"Rows per page: {}\""));
        assert!(source.contains("edi_page_label(page_cursor.get(), page_limit.get())"));
        assert!(source.contains("\"Next\""));
        assert!(!source.contains("format!(\"Cursor {}\""));
        assert_eq!(edi_page_number(0, 50), 1);
        assert_eq!(edi_page_number(50, 50), 2);
        assert_eq!(edi_page_label(100, 50), "Page 3");
        assert!(source.contains("Loading page"));
        assert!(source.contains("set_edi_page_limit"));
        assert!(styles.contains(".edi-pagination-footer"));
        assert!(styles.contains(".edi-pagination-size"));
        assert!(styles.contains(".edi-pagination-page"));
        assert!(styles.contains("min-height"));
    }

    #[test]
    fn edi_async_loaders_use_disposal_safe_signal_access() {
        let source = include_str!("edi.rs")
            .split("mod tests")
            .next()
            .unwrap_or_default();

        for required in [
            "permissions.try_set",
            "user_scope.try_set",
            "next_cursor.try_set",
            "selected_tender_id.try_get_untracked",
            "selected_tender_id.try_set",
            "loading.try_set(false)",
            "page_loading.try_set(false)",
        ] {
            assert!(
                source.contains(required),
                "EDI async loaders must use disposal-safe signal access: {required}"
            );
        }
    }

    #[test]
    fn edi_tender_pagination_preserves_selected_tender_when_visible() {
        let rows = vec![
            EdiTenderRow {
                tender_id: "selected".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "other".to_string(),
                ..test_edi_row()
            },
        ];

        assert_eq!(
            edi_preserved_selected_tender("selected", &rows),
            Some("selected".to_string())
        );
        assert_eq!(edi_preserved_selected_tender("missing", &rows), None);
        assert_eq!(edi_preserved_selected_tender("", &rows), None);
    }

    #[test]
    fn edi_tender_selection_model_moves_and_clears_safely() {
        let rows = vec![
            EdiTenderRow {
                tender_id: "T-100".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "T-200".to_string(),
                customer: "Acme".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "T-300".to_string(),
                ..test_edi_row()
            },
        ];

        assert_eq!(
            edi_next_selected_tender("", &rows, EdiSelectionDirection::Next),
            Some("T-100".to_string())
        );
        assert_eq!(
            edi_next_selected_tender("T-100", &rows, EdiSelectionDirection::Next),
            Some("T-200".to_string())
        );
        assert_eq!(
            edi_next_selected_tender("T-300", &rows, EdiSelectionDirection::Next),
            Some("T-300".to_string())
        );
        assert_eq!(
            edi_next_selected_tender("T-300", &rows, EdiSelectionDirection::Previous),
            Some("T-200".to_string())
        );
        assert_eq!(
            edi_next_selected_tender("missing", &rows, EdiSelectionDirection::Previous),
            Some("T-100".to_string())
        );
        assert_eq!(
            edi_next_selected_tender("T-100", &[], EdiSelectionDirection::Next),
            None
        );
        assert_eq!(
            edi_selected_tender("T-200", &rows).unwrap().customer,
            "Acme"
        );
        assert!(edi_selected_tender("missing", &rows).is_none());
    }

    #[test]
    fn edi_tender_selection_visual_contract_is_dense_and_accessible() {
        let source = include_str!("edi.rs");
        let styles = include_str!("../../styles.css");

        assert!(source.contains("role=\"grid\""));
        assert!(source.contains("role=\"rowgroup\""));
        assert!(source.contains("role=\"columnheader\""));
        assert!(source.contains("role=\"gridcell\""));
        assert!(source.contains("aria-selected"));
        assert!(source.contains("tabindex=\"0\""));
        assert!(source.contains("on:click"));
        assert!(source.contains("on:keydown"));
        assert!(source.contains("ArrowDown"));
        assert!(source.contains("ArrowUp"));
        assert!(source.contains("edi-selected-tender-summary"));
        assert!(styles.contains(".edi-tender-row.selected"));
        assert!(styles.contains(".edi-tender-row:focus-visible td"));
        assert!(styles.contains(".edi-selected-tender-summary"));
    }

    #[test]
    fn edi_tender_accessibility_contract_labels_controls_and_preserves_dark_contrast() {
        let source = include_str!("edi.rs");
        let styles = include_str!("../../styles.css");

        assert!(source.contains("class=\"edi-import-secondary-action\""));
        assert!(source.contains("aria-label=\"Import EDI tenders\""));
        assert!(!source
            .contains("<button class=\"primary-action\" type=\"button\">\"Import\"</button>"));
        assert!(styles.contains(".feature-page .edi-import-secondary-action"));
        assert!(source.contains("aria-label=\"Refresh EDI tenders\""));
        assert!(source.contains("aria-label=\"Assign task to selected EDI tender\""));
        assert!(source.contains("aria-label=\"Export EDI tenders\""));
        assert!(source.contains("aria-label=\"Review selected EDI tender bulk action\""));
        assert!(source.contains("aria-label=format!(\"Clear {} filter\", chip.label)"));
        assert!(source.contains("aria-label=\"Clear all EDI tender filters\""));
        assert!(
            source.contains("aria-label=format!(\"Apply EDI tender saved view {}\", view.label)")
        );
        assert!(source.contains("aria-label=\"EDI tender saved view name\""));
        assert!(source.contains("aria-label=\"Save EDI tender view\""));
        assert!(source.contains("aria-label=format!(\"Open EDI tender {}\", row.tender_id)"));
        assert!(source.contains("aria-current=if index == 0"));
        assert!(styles.contains(".edi-page button:focus-visible"));
        assert!(styles.contains(".edi-page [tabindex]:focus-visible"));
        assert!(styles.contains("outline: 2px solid #9bd7f5"));
        assert!(styles.contains("color: #d8e4ec"));
        assert!(styles.contains("color: #c9efff"));
        assert!(styles.contains("color: #8ea4b5"));
    }

    #[test]
    fn edi_tender_keyboard_navigation_maps_keys_without_mutating_routes() {
        assert_eq!(
            edi_keyboard_navigation_action("ArrowDown", false, true),
            Some(EdiKeyboardAction::Move(EdiSelectionDirection::Next))
        );
        assert_eq!(
            edi_keyboard_navigation_action("ArrowUp", false, true),
            Some(EdiKeyboardAction::Move(EdiSelectionDirection::Previous))
        );
        assert_eq!(
            edi_keyboard_navigation_action("Enter", false, true),
            Some(EdiKeyboardAction::OpenInspector)
        );
        assert_eq!(
            edi_keyboard_navigation_action("Escape", false, true),
            Some(EdiKeyboardAction::CloseInspector)
        );
        assert_eq!(edi_keyboard_navigation_action("Enter", false, false), None);
        assert_eq!(
            edi_keyboard_navigation_action("ArrowDown", true, true),
            None
        );
        assert_eq!(edi_keyboard_navigation_action("Tab", false, true), None);
    }

    #[test]
    fn edi_tender_keyboard_navigation_visual_contract_is_inspector_aware() {
        let source = include_str!("edi.rs");
        let styles = include_str!("../../styles.css");

        assert!(source.contains("edi_keyboard_navigation_action"));
        assert!(source.contains("edi_should_ignore_keyboard_event"));
        assert!(source.contains("EdiKeyboardAction::OpenInspector"));
        assert!(source.contains("EdiKeyboardAction::CloseInspector"));
        assert!(source.contains("class:inspector-open"));
        assert!(source.contains("edi-keyboard-inspector"));
        assert!(styles.contains(".edi-keyboard-inspector"));
        assert!(styles.contains(".edi-layout.inspector-open"));
    }

    #[test]
    fn edi_tender_frontend_interaction_tests_cover_operator_workflows() {
        let source = include_str!("edi.rs");
        let styles = include_str!("../../styles.css");
        let route_docs = include_str!("../../../apiroutes.md");
        let test_plan = include_str!("../../../docs/edi-tender-frontend-interaction-tests.md");

        for required in [
            "EDI tender frontend interaction tests",
            "saved views",
            "filters",
            "sorting",
            "selection",
            "inspector",
            "accept",
            "reject",
            "hold",
            "owner assignment",
            "pricing review",
            "capacity review",
            "duplicate resolution",
            "validation correction",
            "response retry",
            "load creation",
            "bulk",
            "export",
            "raw payload permissions",
            "empty state",
            "loading state",
            "error state",
            "partial failure",
            "permission-restricted states",
            "keyboard navigation",
            "responsive layout",
            "STLoads remains the loadboard of record",
        ] {
            assert!(
                route_docs.contains(required) || test_plan.contains(required),
                "missing EDI tender frontend interaction test plan text {required}"
            );
        }

        for helper in [
            "edi_apply_saved_view(",
            "edi_apply_saved_view_with_custom(",
            "edi_command_route(",
            "edi_tender_data_route(",
            "edi_tender_export_url(",
            "edi_apply_command_filters(",
            "edi_apply_sort(",
            "edi_next_selected_tender(",
            "edi_selected_tender(",
            "edi_tender_inspector_sections(",
            "edi_accept_tender_action(",
            "edi_reject_tender_action(",
            "edi_hold_tender_action(",
            "edi_assign_owner_action(",
            "edi_pricing_review_action(",
            "edi_capacity_review_action(",
            "edi_mark_duplicate_action(",
            "edi_validation_resolution_action(",
            "edi_failed_response_retry_action(",
            "edi_create_load_from_tender_action(",
            "edi_tender_bulk_action(",
            "edi_tender_export_action(",
            "edi_payload_rows(",
            "edi_keyboard_navigation_action(",
        ] {
            assert!(
                source.contains(helper),
                "missing EDI tender frontend interaction helper {helper}"
            );
        }

        for view_contract in [
            "Loading tenders",
            "No EDI tenders",
            "Failed to load EDI tenders",
            "Partial",
            "Restricted",
            "role=\"grid\"",
            "aria-selected",
            "aria-label=\"EDI tender inspector\"",
            "aria-label=\"EDI tender command bar\"",
            "aria-label=\"EDI tender saved views\"",
            "aria-label=\"Sort EDI tenders\"",
            "aria-label=\"Export EDI tenders\"",
            "aria-label=\"Assign task to selected EDI tender\"",
            "aria-label=\"Accept selected EDI tender\"",
            "aria-label=\"Reject selected EDI tender\"",
            "aria-label=\"Request pricing for selected EDI tender\"",
            "aria-label=\"Review selected EDI tender bulk action\"",
            "class=\"edi-selected-action-bar\"",
            "Bulk preview ready",
            "ArrowDown",
            "ArrowUp",
            "Escape",
        ] {
            assert!(
                source.contains(view_contract),
                "missing EDI tender frontend view contract {view_contract}"
            );
        }

        for style_contract in [
            ".edi-command-bar",
            ".edi-table-scroll",
            ".edi-tender-table",
            ".edi-tender-row.selected",
            ".edi-bulk-status",
            ".edi-tender-inspector",
            ".edi-keyboard-inspector",
            "@media (max-width: 1120px)",
            "@media (max-width: 900px)",
            "@media (max-width: 760px)",
            "overflow-x: auto",
            "overflow-y: auto",
        ] {
            assert!(
                styles.contains(style_contract),
                "missing EDI tender frontend style contract {style_contract}"
            );
        }
    }

    #[test]
    fn edi_tenders_production_planning_contract_is_documented_and_route_backed() {
        let route_docs = include_str!("../../../apiroutes.md");

        assert!(route_docs.contains("EDI / Tenders production planning contract"));

        for route in [
            "GET /api/loadboard/loads/tenders",
            "POST /api/loadboard/loads/tenders",
            "GET /api/loadboard/loads/tenders/:tender_id",
            "GET /api/loadboard/loads/tenders/:tender_id/events",
            "GET /api/loadboard/loads/tenders/:tender_id/raw-payload",
            "GET /api/loadboard/loads/tenders/:tender_id/parsed-payload",
            "GET /api/loadboard/loads/tenders/export",
            "GET /api/loadboard/loads/tenders/partners/health",
            "GET /api/loadboard/loads/tenders/partners/:partner_id/health",
            "GET /api/loadboard/loads/tenders/dashboard",
            "POST /api/loadboard/loads/tenders/bulk",
            "POST /api/loadboard/loads/tenders/:tender_id/accept",
            "POST /api/loadboard/loads/tenders/:tender_id/reject",
            "POST /api/loadboard/loads/tenders/:tender_id/hold",
            "POST /api/loadboard/loads/tenders/:tender_id/owner",
            "POST /api/loadboard/loads/tenders/:tender_id/pricing-review",
            "POST /api/loadboard/loads/tenders/:tender_id/capacity-review",
            "POST /api/loadboard/loads/tenders/:tender_id/duplicate-resolution",
            "POST /api/loadboard/loads/tenders/:tender_id/validation-resolution",
            "POST /api/loadboard/loads/tenders/:tender_id/retry-response",
            "POST /api/loadboard/loads/tenders/:tender_id/create-load",
            "GET /api/loadboard/loads/tenders/:tender_id/acknowledgments",
            "POST /api/loadboard/loads/tenders/:tender_id/acknowledgments",
            "GET /api/users/me/preferences/edi-tenders",
            "PUT /api/users/me/preferences/edi-tenders",
        ] {
            assert!(
                route_docs.contains(route),
                "missing EDI tender production route {route}"
            );
        }

        for frontend_contract in [
            "new",
            "needs validation",
            "pricing review",
            "capacity review",
            "duplicate/conflict",
            "hold",
            "accepted",
            "rejected",
            "failed response",
            "partner issue",
            "raw payload permitted",
            "summary",
            "customer/trading partner",
            "parsed payload",
            "raw payload if permitted",
            "validation issues",
            "events",
            "acknowledgments",
            "response state",
            "load creation",
            "documents",
            "tasks",
            "audit",
        ] {
            assert!(
                route_docs.contains(frontend_contract),
                "missing EDI tender planning contract {frontend_contract}"
            );
        }

        for requirement in [
            "company scope",
            "trading-partner visibility",
            "raw payload permission separate from tender view",
            "204 intake",
            "990 response",
            "997/999 acknowledgment",
            "824 advice",
            "retry/dead-letter",
            "mapping version history",
            "ownership boundary for 210 and 214 messages",
            "no direct STLoads mutations except explicit loadboard handoff routes",
            "persisted aggregates only",
            "monitoring alerts",
            "CSRF",
            "idempotency",
            "stable errors",
            "route-owned audit evidence",
        ] {
            assert!(
                route_docs.contains(requirement),
                "missing EDI tender production requirement {requirement}"
            );
        }
    }

    #[test]
    fn edi_tender_inspector_sections_cover_required_operational_context() {
        let row = EdiTenderRow {
            tender_id: "T-900".to_string(),
            customer: "Saber Foods".to_string(),
            partner: "STLoads EDI".to_string(),
            origin: "Chicago, IL".to_string(),
            destination: "Dallas, TX".to_string(),
            pickup: "2026-05-25 08:00".to_string(),
            delivery: "2026-05-26 16:00".to_string(),
            mode: "Truckload".to_string(),
            equipment: "Dry Van".to_string(),
            commodity: "Food Grade Packaging".to_string(),
            rate: "$2,450.00".to_string(),
            margin: "12%".to_string(),
            capacity: "Review".to_string(),
            pricing: "Ready".to_string(),
            conflict: "Clear".to_string(),
            validation: "Valid".to_string(),
            edi_api: "Parsed".to_string(),
            related_load: "LD-900".to_string(),
            reference_text: "PO-11 BOL-22".to_string(),
            ..test_edi_row()
        };

        let sections = edi_tender_inspector_sections(&row, &["loads.accounting".to_string()]);
        let titles = sections
            .iter()
            .map(|section| section.title)
            .collect::<Vec<_>>();

        assert_eq!(
            titles,
            vec![
                "Customer / Partner",
                "Route / Stops",
                "Response SLA",
                "Pricing / Revenue",
                "Capacity Check",
                "Duplicate / Conflict",
                "Validation",
                "Response History",
                "Audit Trail",
                "Actions",
                "Tender Summary",
                "Shipment Requirements",
                "Tender Versions",
                "Cancellation",
                "Related Load",
                "Partner Ack",
                "Internal Notes",
                "Payload",
                "Legal Hold",
                "Degradation",
            ]
        );
        assert_eq!(sections[0].title, "Customer / Partner");
        assert!(sections[0]
            .rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Customer", "Saber Foods")));
        assert!(sections[0]
            .rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Partner", "STLoads EDI")));
        assert_eq!(sections[1].title, "Route / Stops");
        assert!(sections[1]
            .rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Origin", "Chicago, IL")));
        assert!(sections[1]
            .rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Dest", "Dallas, TX")));
        assert_eq!(sections[2].title, "Response SLA");
        assert!(sections[2].rows.iter().any(|row| row.label == "Deadline"));
        assert!(sections[2].rows.iter().any(|row| row.label == "Time Left"));
        assert!(sections
            .iter()
            .any(|section| section.rows.iter().any(|row| row.value == "$2,450.00")));
        assert!(sections
            .iter()
            .any(|section| section.rows.iter().any(|row| row.value == "PO-11 BOL-22")));
    }

    #[test]
    fn edi_tender_inspector_hides_financials_without_permission_and_has_no_demo_rows() {
        let row = EdiTenderRow {
            rate: "$2,450.00".to_string(),
            expected_revenue: "$2,900.00".to_string(),
            fuel_surcharge: "$350.00".to_string(),
            accessorial_total: "$100.00".to_string(),
            margin: "12%".to_string(),
            pricing_notes: "Customer minimum applied".to_string(),
            ..test_edi_row()
        };

        let sections = edi_tender_inspector_sections(&row, &[]);
        let pricing = sections
            .iter()
            .find(|section| section.title == "Pricing / Revenue")
            .unwrap();

        assert!(pricing.rows.iter().all(|row| row.value != "$2,450.00"));
        assert!(pricing.rows.iter().all(|row| row.value != "$2,900.00"));
        assert!(pricing.rows.iter().all(|row| row.value != "$350.00"));
        assert!(pricing.rows.iter().all(|row| row.value != "$100.00"));
        assert!(pricing.rows.iter().all(|row| row.value != "12%"));
        assert!(pricing
            .rows
            .iter()
            .all(|row| row.value != "Customer minimum applied"));
        assert!(pricing.rows.iter().any(|row| row.value == "Restricted"));
        assert!(sections
            .iter()
            .flat_map(|section| section.rows.iter())
            .all(|row| !row.value.contains("Sample") && !row.value.contains("Demo")));
    }

    #[test]
    fn edi_pricing_revenue_rows_show_sourced_financials_and_review_action() {
        let row = EdiTenderRow {
            rate: "$2,450.00".to_string(),
            expected_revenue: "$2,900.00".to_string(),
            fuel_surcharge: "$350.00".to_string(),
            accessorial_total: "$100.00".to_string(),
            margin: "12%".to_string(),
            pricing: "Needs Pricing".to_string(),
            pricing_notes: "Fuel index pending confirmation".to_string(),
            pricing_review_route: "/edi?tender=T-900&action=pricing_review".to_string(),
            ..test_edi_row()
        };

        let rows = edi_pricing_revenue_rows(
            &row,
            &["loads.accounting".to_string(), "loads.update".to_string()],
        );

        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("Rate", "$2,450.00", None),
                ("Revenue", "$2,900.00", None),
                ("Fuel", "$350.00", None),
                ("Access", "$100.00", None),
                ("Margin", "12%", None),
                ("Pricing", "Needs Pricing", None),
                ("Notes", "Fuel index pending confirmation", None),
                (
                    "Review",
                    "Open",
                    Some("/edi?tender=T-900&action=pricing_review")
                ),
                ("Pricing Audit", "-", None),
                ("Pricing Rule", "Missing", None),
            ]
        );
    }

    #[test]
    fn edi_pricing_revenue_rows_restrict_financials_without_accounting() {
        let row = EdiTenderRow {
            rate: "$2,450.00".to_string(),
            expected_revenue: "$2,900.00".to_string(),
            fuel_surcharge: "$350.00".to_string(),
            accessorial_total: "$100.00".to_string(),
            margin: "12%".to_string(),
            pricing: "Ready".to_string(),
            pricing_notes: "Customer minimum applied".to_string(),
            pricing_review_route: "/edi?tender=T-900&action=pricing_review".to_string(),
            ..test_edi_row()
        };

        let rows = edi_pricing_revenue_rows(&row, &[]);

        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("Rate", "Restricted", None),
                ("Revenue", "Restricted", None),
                ("Fuel", "Restricted", None),
                ("Access", "Restricted", None),
                ("Margin", "Restricted", None),
                ("Pricing", "Ready", None),
                ("Notes", "Restricted", None),
                (
                    "Review",
                    "Open",
                    Some("/edi?tender=T-900&action=pricing_review")
                ),
                ("Pricing Audit", "-", None),
                ("Pricing Rule", "Missing", None),
            ]
        );
    }

    #[test]
    fn edi_capacity_check_rows_show_sourced_capacity_and_task_link() {
        let row = EdiTenderRow {
            capacity: "Needs Capacity".to_string(),
            lane_capacity: "Tight Dallas to Atlanta".to_string(),
            carrier_availability: "2 eligible carriers".to_string(),
            equipment_availability: "Reefer limited".to_string(),
            internal_constraints: vec![
                "No preferred carrier accepted".to_string(),
                "Appointment conflicts with driver hours".to_string(),
            ],
            capacity_source: "Capacity service 2026-05-25 12:10".to_string(),
            capacity_review_route: "/edi?tender=T-900&action=capacity_review".to_string(),
            capacity_blocker_task_route: "/tasks?source=edi_tender&T-900".to_string(),
            ..test_edi_row()
        };

        let rows = edi_capacity_check_rows(&row, &["loads.read".to_string()]);

        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("State", "Needs Capacity", None),
                ("Lane", "Tight Dallas to Atlanta", None),
                ("Carrier", "2 eligible carriers", None),
                ("Equip", "Reefer limited", None),
                (
                    "Constraints",
                    "No preferred carrier accepted, Appointment conflicts with driver hours",
                    None
                ),
                ("Source", "Capacity service 2026-05-25 12:10", None),
                (
                    "Review",
                    "Open",
                    Some("/edi?tender=T-900&action=capacity_review")
                ),
                ("Task", "Open", Some("/tasks?source=edi_tender&T-900")),
                ("Capacity Audit", "-", None),
                ("Capacity Rule", "Missing", None),
            ]
        );
    }

    #[test]
    fn edi_capacity_check_rows_handle_unavailable_data_and_restrict_task_link() {
        let row = EdiTenderRow {
            capacity: "-".to_string(),
            lane_capacity: "-".to_string(),
            carrier_availability: "-".to_string(),
            equipment_availability: "-".to_string(),
            capacity_source: "-".to_string(),
            capacity_review_route: "-".to_string(),
            capacity_blocker_task_route: "/tasks?source=edi_tender&T-901".to_string(),
            ..test_edi_row()
        };

        let rows = edi_capacity_check_rows(&row, &[]);

        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("State", "Unavailable", None),
                ("Lane", "Unavailable", None),
                ("Carrier", "Unavailable", None),
                ("Equip", "Unavailable", None),
                ("Constraints", "Unavailable", None),
                ("Source", "Unavailable", None),
                ("Review", "Missing", None),
                ("Task", "Restricted", None),
                ("Capacity Audit", "-", None),
                ("Capacity Rule", "Missing", None),
            ]
        );
    }

    #[test]
    fn edi_duplicate_conflict_signals_compare_operational_identity_fields() {
        let row = EdiTenderRow {
            customer: "Saber Foods".to_string(),
            partner: "STLoads EDI".to_string(),
            origin: "Chicago, IL".to_string(),
            destination: "Dallas, TX".to_string(),
            pickup: "2026-05-25 08:00".to_string(),
            delivery: "2026-05-26 16:00".to_string(),
            reference_text: "PO-11 BOL-22".to_string(),
            payload_identifier: "ISA-88 GS-44 ST-204".to_string(),
            ..test_edi_row()
        };
        let candidate = EdiTenderDuplicateCandidate {
            tender_id: "T-899".to_string(),
            customer: "Saber Foods".to_string(),
            partner: "STLoads EDI".to_string(),
            reference_text: "PO-11".to_string(),
            origin: "Chicago, IL".to_string(),
            destination: "Dallas, TX".to_string(),
            pickup: "2026-05-25 08:00".to_string(),
            delivery: "2026-05-26 16:00".to_string(),
            payload_identifier: "ISA-88 GS-44 ST-204".to_string(),
            status: "Received".to_string(),
            route: "/edi?tender=T-899".to_string(),
        };

        assert_eq!(
            edi_duplicate_conflict_signals(&row, &candidate),
            vec![
                "Customer",
                "Partner",
                "Reference",
                "Lane",
                "Pickup",
                "Delivery",
                "Payload",
            ]
        );
    }

    #[test]
    fn edi_duplicate_conflict_rows_show_candidates_and_authorized_resolution() {
        let row = EdiTenderRow {
            customer: "Saber Foods".to_string(),
            partner: "STLoads EDI".to_string(),
            origin: "Chicago, IL".to_string(),
            destination: "Dallas, TX".to_string(),
            pickup: "2026-05-25 08:00".to_string(),
            delivery: "2026-05-26 16:00".to_string(),
            reference_text: "PO-11 BOL-22".to_string(),
            payload_identifier: "ISA-88 GS-44 ST-204".to_string(),
            conflict: "Duplicate Conflict".to_string(),
            duplicate_candidates: vec![EdiTenderDuplicateCandidate {
                tender_id: "T-899".to_string(),
                customer: "Saber Foods".to_string(),
                partner: "STLoads EDI".to_string(),
                reference_text: "PO-11".to_string(),
                origin: "Chicago, IL".to_string(),
                destination: "Dallas, TX".to_string(),
                pickup: "2026-05-25 08:00".to_string(),
                delivery: "2026-05-26 16:00".to_string(),
                payload_identifier: "ISA-88 GS-44 ST-204".to_string(),
                status: "Received".to_string(),
                route: "/edi?tender=T-899".to_string(),
            }],
            duplicate_resolution_route: "/edi?tender=T-900&action=resolve_duplicate".to_string(),
            ..test_edi_row()
        };

        let rows = edi_duplicate_conflict_rows(&row, &["loads.update".to_string()]);

        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("State", "Duplicate Conflict", None),
                (
                    "Signals",
                    "Customer, Partner, Reference, Lane, Pickup, Delivery, Payload",
                    None
                ),
                (
                    "Match",
                    "T-899 / Received / PO-11",
                    Some("/edi?tender=T-899")
                ),
                (
                    "Resolve",
                    "Open",
                    Some("/edi?tender=T-900&action=resolve_duplicate")
                ),
            ]
        );
    }

    #[test]
    fn edi_duplicate_conflict_rows_handle_clear_state_and_restricted_resolution() {
        let row = EdiTenderRow {
            conflict: "Clear".to_string(),
            duplicate_resolution_route: "/edi?tender=T-900&action=resolve_duplicate".to_string(),
            ..test_edi_row()
        };

        let rows = edi_duplicate_conflict_rows(&row, &[]);

        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("State", "Clear", None),
                ("Signals", "Clear", None),
                ("Match", "None", None),
                ("Resolve", "Restricted", None),
            ]
        );
    }

    #[test]
    fn edi_raw_payload_rows_show_redacted_segmented_payload_for_authorized_users() {
        let row = EdiTenderRow {
            edi_api: "Parsed".to_string(),
            reference_text: "ISA-88 BOL-42".to_string(),
            raw_payload: "ISA*00*SECRET*12*PARTNER~B2**LOAD-42~N1*BT*Saber Foods~PER*IC*Ops*TE*5551212~SE*4*0001~".to_string(),
            raw_payload_audit_route: "/api/loadboard/loads/tenders/T-900/raw-payload/audit".to_string(),
            ..test_edi_row()
        };

        let rows = edi_payload_rows(&row, &["loads.raw_payload".to_string()]);

        assert_eq!(
            rows.iter()
                .take(4)
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("Parsed", "Parsed", None),
                ("Reference", "ISA-88 BOL-42", None),
                (
                    "Raw",
                    "ISA*00*[redacted]*12*PARTNER~\nB2**LOAD-42~\nN1*BT*Saber Foods~\nPER*IC*Ops*TE*[redacted]~\nSE*4*0001~",
                    None
                ),
                (
                    "Audit",
                    "Recorded",
                    Some("/api/loadboard/loads/tenders/T-900/raw-payload/audit")
                ),
            ]
        );
    }

    #[test]
    fn edi_raw_payload_rows_restrict_payload_without_permission_and_avoid_placeholders() {
        let row = EdiTenderRow {
            raw_payload: "ISA*00*SECRET~".to_string(),
            raw_payload_audit_route: "/api/loadboard/loads/tenders/T-901/raw-payload/audit"
                .to_string(),
            ..test_edi_row()
        };

        let rows = edi_payload_rows(&row, &[]);

        assert_eq!(
            rows.iter()
                .take(4)
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("Parsed", "Parsed", None),
                ("Reference", "-", None),
                ("Raw", "Restricted", None),
                ("Audit", "Restricted", None),
            ]
        );
        assert!(rows
            .iter()
            .all(|row| !row.value.contains("Sample") && !row.value.contains("Demo")));
    }

    #[test]
    fn edi_raw_payload_rows_handle_missing_payload_for_authorized_users() {
        let row = EdiTenderRow {
            raw_payload: "-".to_string(),
            raw_payload_audit_route: "-".to_string(),
            ..test_edi_row()
        };

        let rows = edi_payload_rows(&row, &["loads.raw_payload".to_string()]);

        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Raw", "Missing")));
        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Audit", "Missing")));
    }

    #[test]
    fn edi_parsed_payload_rows_show_fields_segments_controls_and_parser_for_authorized_users() {
        let row = EdiTenderRow {
            edi_api: "Parsed".to_string(),
            parser_version: "x12-204-v3".to_string(),
            control_numbers: vec![
                "ISA000000088".to_string(),
                "GS44".to_string(),
                "ST204".to_string(),
            ],
            reference_text: "PO-11 BOL-22".to_string(),
            parsed_payload_fields: vec![
                EdiTenderParsedField {
                    field: "customer".to_string(),
                    value: "Saber Foods".to_string(),
                    segment: "N1*BT".to_string(),
                    raw_path: "-".to_string(),
                    validation_errors: Vec::new(),
                },
                EdiTenderParsedField {
                    field: "pickup_at".to_string(),
                    value: "2026-05-99".to_string(),
                    segment: "G62*37".to_string(),
                    raw_path: "-".to_string(),
                    validation_errors: vec!["Invalid date".to_string()],
                },
            ],
            ..test_edi_row()
        };

        let rows = edi_payload_rows(&row, &["loads.read".to_string()]);

        assert_eq!(
            rows.iter()
                .take(10)
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("Parsed", "Parsed", None),
                ("Parser", "x12-204-v3", None),
                ("Parse Result", "-", None),
                ("Parse Route", "Missing", None),
                ("Failure Route", "-", None),
                ("Parse Audit", "-", None),
                ("Controls", "ISA000000088, GS44, ST204", None),
                ("Reference", "PO-11 BOL-22", None),
                ("customer", "Saber Foods [N1*BT]", None),
                ("pickup_at", "2026-05-99 [G62*37] Error: Invalid date", None),
            ]
        );
    }

    #[test]
    fn edi_parsed_payload_rows_restrict_fields_without_read_permission() {
        let row = EdiTenderRow {
            parser_version: "x12-204-v3".to_string(),
            control_numbers: vec!["ST204".to_string()],
            parsed_payload_fields: vec![EdiTenderParsedField {
                field: "customer".to_string(),
                value: "Saber Foods".to_string(),
                segment: "N1*BT".to_string(),
                raw_path: "-".to_string(),
                validation_errors: Vec::new(),
            }],
            ..test_edi_row()
        };

        let rows = edi_payload_rows(&row, &[]);

        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Fields", "Restricted")));
        assert!(rows.iter().all(|row| !row.value.contains("Saber Foods")));
        assert!(rows.iter().all(|row| !row.value.contains("N1*BT")));
    }

    #[test]
    fn edi_parse_workflow_rows_show_result_mapping_routes_and_failure_destination() {
        let row = EdiTenderRow {
            tender_id: "T-913".to_string(),
            parser_version: "x12-204-v4".to_string(),
            parse_result: "Parsed".to_string(),
            parse_route: "/api/loadboard/loads/tenders/T-913/parse".to_string(),
            parse_failure_route: "/api/loadboard/loads/tenders/T-913/dead-letter".to_string(),
            parse_failure_destination: "Validation".to_string(),
            parse_audit_state: "Recorded".to_string(),
            control_numbers: vec!["ISA000000088".to_string(), "ST204".to_string()],
            parsed_payload_fields: vec![EdiTenderParsedField {
                field: "pickup_at".to_string(),
                value: "2026-05-25 14:00".to_string(),
                segment: "G62*37".to_string(),
                raw_path: "G62[0].date".to_string(),
                validation_errors: Vec::new(),
            }],
            ..test_edi_row()
        };

        let rows = edi_payload_rows(&row, &["loads.read".to_string()]);

        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Parse Result", "Parsed")));
        assert!(rows.iter().any(|row| {
            row.label == "Parse Route"
                && row.value == "Open"
                && row.href.as_deref() == Some("/api/loadboard/loads/tenders/T-913/parse")
        }));
        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Failure Route", "Validation")));
        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Parse Audit", "Recorded")));
        assert!(rows.iter().any(|row| {
            row.label == "pickup_at" && row.value == "2026-05-25 14:00 [G62*37] raw G62[0].date"
        }));

        let failed = EdiTenderRow {
            parse_result: "Failed".to_string(),
            parse_failure_destination: "Dead Letter".to_string(),
            ..row.clone()
        };
        let failed_rows = edi_payload_rows(&failed, &["loads.read".to_string()]);
        assert!(failed_rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Parse Result", "Failed")));
        assert!(failed_rows.iter().any(|row| {
            row.label == "Failure Route"
                && row.value == "Dead Letter"
                && row.href.as_deref() == Some("/api/loadboard/loads/tenders/T-913/dead-letter")
        }));

        let restricted_rows = edi_payload_rows(&row, &[]);
        assert!(restricted_rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Fields", "Restricted")));
        assert!(restricted_rows
            .iter()
            .all(|row| !row.value.contains("G62[0].date")));
    }

    #[test]
    fn edi_inbound_receipt_rows_show_metadata_malformed_state_retention_and_audit() {
        let row = EdiTenderRow {
            tender_id: "T-912".to_string(),
            inbound_receipt: EdiTenderInboundReceipt {
                source: "EDI".to_string(),
                partner: "Acme AS2".to_string(),
                control_number: "ISA000000088".to_string(),
                payload_hash: "sha256:abc123".to_string(),
                received_at: "2026-05-25 12:05".to_string(),
                correlation_id: "corr-in-1".to_string(),
                malformed: false,
                malformed_reason: "-".to_string(),
                retention_policy: "90 days".to_string(),
                raw_payload_stored: true,
                audit_route: "/api/loadboard/loads/tenders/T-912/inbound-receipt/audit".to_string(),
            },
            raw_payload: "ISA*00*SECRET*12*PARTNER~ST*204*0001~".to_string(),
            ..test_edi_row()
        };

        let rows = edi_payload_rows(&row, &["loads.raw_payload".to_string()]);

        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Inbound Source", "EDI")));
        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Inbound Partner", "Acme AS2")));
        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Inbound Control", "ISA000000088")));
        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Payload Hash", "sha256:abc123")));
        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Received", "2026-05-25 12:05")));
        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Correlation", "corr-in-1")));
        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Malformed", "No")));
        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Retention", "90 days")));
        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Stored", "Yes")));
        assert!(rows.iter().any(|row| {
            row.label == "Receipt Audit"
                && row.value == "Recorded"
                && row.href.as_deref()
                    == Some("/api/loadboard/loads/tenders/T-912/inbound-receipt/audit")
        }));
        assert!(rows
            .iter()
            .any(|row| { row.label == "Raw" && row.value.contains("[redacted]") }));

        let malformed = EdiTenderRow {
            inbound_receipt: EdiTenderInboundReceipt {
                malformed: true,
                malformed_reason: "Missing ST segment TOKEN=abc".to_string(),
                ..row.inbound_receipt.clone()
            },
            ..row
        };
        let malformed_rows = edi_payload_rows(&malformed, &[]);
        assert!(malformed_rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Malformed", "Yes")));
        assert!(malformed_rows.iter().any(|row| {
            row.label == "Malformed Reason" && row.value == "Missing ST segment [redacted]=abc"
        }));
        assert!(malformed_rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Raw", "Restricted")));
    }

    #[test]
    fn edi_payload_retention_rows_show_windows_holds_cleanup_and_delete_guards() {
        let held = EdiTenderRow {
            tender_id: "T-960".to_string(),
            raw_payload_retention_window: "90 days".to_string(),
            parsed_payload_retention_window: "1 year".to_string(),
            acknowledgment_retention_window: "1 year".to_string(),
            response_payload_retention_window: "1 year".to_string(),
            parser_log_retention_window: "30 days".to_string(),
            payload_retention_hold_state: "Legal Hold".to_string(),
            payload_retention_hold_reason: "Customer dispute".to_string(),
            payload_cleanup_route: "/api/loadboard/loads/tenders/T-960/payload-retention/cleanup"
                .to_string(),
            payload_hard_delete_route:
                "/api/loadboard/loads/tenders/T-960/payload-retention/hard-delete".to_string(),
            payload_hard_delete_state: "Eligible".to_string(),
            payload_retention_audit_state: "Recorded".to_string(),
            ..test_edi_row()
        };

        let rows = edi_payload_retention_rows(
            &held,
            &["loads.read".to_string(), "loads.admin".to_string()],
        );
        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("Raw Retention", "90 days", None),
                ("Parsed Retention", "1 year", None),
                ("Ack Retention", "1 year", None),
                ("Response Retention", "1 year", None),
                ("Parser Log Retention", "30 days", None),
                ("Retention Hold", "Legal Hold", None),
                ("Hold Reason", "Customer dispute", None),
                ("Cleanup Route", "Blocked By Hold", None),
                ("Hard Delete", "Blocked By Hold", None),
                ("Retention Audit", "Recorded", None),
            ]
        );

        let restricted = EdiTenderRow {
            payload_retention_hold_state: "None".to_string(),
            payload_hard_delete_state: "Eligible".to_string(),
            ..held.clone()
        };
        let restricted_rows = edi_payload_retention_rows(&restricted, &["loads.read".to_string()]);
        assert!(restricted_rows
            .iter()
            .any(|row| row.label == "Hard Delete" && row.value == "Restricted"));

        let admin_rows = edi_payload_retention_rows(&restricted, &["loads.admin".to_string()]);
        assert!(admin_rows.iter().any(|row| {
            row.label == "Hard Delete"
                && row.value == "Open"
                && row.href.as_deref()
                    == Some("/api/loadboard/loads/tenders/T-960/payload-retention/hard-delete")
        }));
    }

    #[test]
    fn edi_legal_audit_hold_rows_restrict_state_and_block_destructive_cleanup() {
        let held = EdiTenderRow {
            tender_id: "T-961".to_string(),
            hold_state: "Legal Hold".to_string(),
            hold_route: "/api/loadboard/loads/tenders/T-961/legal-hold".to_string(),
            hold_release_route: "/api/loadboard/loads/tenders/T-961/legal-hold".to_string(),
            payload_retention_hold_state: "Litigation Hold".to_string(),
            payload_retention_hold_reason: "Customer dispute".to_string(),
            payload_cleanup_route: "/api/loadboard/loads/tenders/T-961/payload-retention/cleanup"
                .to_string(),
            payload_hard_delete_route:
                "/api/loadboard/loads/tenders/T-961/payload-retention/hard-delete".to_string(),
            payload_hard_delete_state: "Eligible".to_string(),
            payload_retention_audit_state: "Recorded".to_string(),
            ..test_edi_row()
        };

        let restricted_rows =
            edi_tender_legal_audit_hold_rows(&held, &["loads.tenders.read".to_string()]);
        assert_eq!(
            restricted_rows,
            vec![
                EdiInspectorRow::text("Hold State", "Restricted"),
                EdiInspectorRow::text("Retention Hold", "Restricted"),
                EdiInspectorRow::text("Hold Reason", "Restricted"),
            ]
        );

        let compliance_rows =
            edi_tender_legal_audit_hold_rows(&held, &["loads.tenders.admin".to_string()]);
        assert!(compliance_rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Hold State", "Legal Hold")));
        assert!(compliance_rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Retention Hold", "Litigation Hold")));
        assert!(compliance_rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Hold Reason", "Customer dispute")));
        assert!(compliance_rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Audit", "Recorded")));

        let retention_rows = edi_payload_retention_rows(&held, &["loads.admin".to_string()]);
        assert!(retention_rows
            .iter()
            .any(|row| row.label == "Cleanup Route" && row.value == "Blocked By Hold"));
        assert!(retention_rows
            .iter()
            .any(|row| row.label == "Hard Delete" && row.value == "Blocked By Hold"));
        assert!(edi_tender_legal_audit_hold_blocks_destructive_action(
            &held,
            "destructive_correction"
        ));
    }

    #[test]
    fn edi_payload_replay_rows_show_routes_counts_idempotency_and_audit() {
        let row = EdiTenderRow {
            tender_id: "T-970".to_string(),
            payload_replay_state: "Ready".to_string(),
            payload_replay_scope: "Inbound And Outbound".to_string(),
            payload_replay_route: "/api/loadboard/loads/tenders/T-970/payload-replay".to_string(),
            payload_replay_idempotency_key: "edi-tender:T-970:payload-replay:inbound_and_outbound"
                .to_string(),
            payload_backfill_state: "Queued".to_string(),
            payload_backfill_route: "/api/loadboard/loads/tenders/payload-backfill".to_string(),
            payload_backfill_idempotency_key: "edi-tenders:payload-backfill:parser-v4:migration"
                .to_string(),
            payload_replay_success_count: "12".to_string(),
            payload_replay_skipped_count: "3".to_string(),
            payload_replay_conflict_count: "1".to_string(),
            payload_replay_failure_count: "0".to_string(),
            payload_replay_audit_state: "Recorded".to_string(),
            ..test_edi_row()
        };

        let rows = edi_payload_replay_rows(&row, &["loads.update".to_string()]);

        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("Replay State", "Ready", None),
                ("Replay Scope", "Inbound And Outbound", None),
                (
                    "Replay Route",
                    "Open",
                    Some("/api/loadboard/loads/tenders/T-970/payload-replay")
                ),
                (
                    "Replay Key",
                    "edi-tender:T-970:payload-replay:inbound_and_outbound",
                    None
                ),
                ("Backfill State", "Queued", None),
                (
                    "Backfill Route",
                    "Open",
                    Some("/api/loadboard/loads/tenders/payload-backfill")
                ),
                (
                    "Backfill Key",
                    "edi-tenders:payload-backfill:parser-v4:migration",
                    None
                ),
                (
                    "Replay Result",
                    "Success 12 / Skipped 3 / Conflicts 1 / Failures 0",
                    None
                ),
                ("Replay Audit", "Recorded", None),
            ]
        );

        let restricted_rows = edi_payload_replay_rows(&row, &["loads.read".to_string()]);
        assert!(restricted_rows
            .iter()
            .any(|row| row.label == "Replay Route" && row.value == "Restricted"));
        assert!(restricted_rows
            .iter()
            .any(|row| row.label == "Backfill Route" && row.value == "Restricted"));

        let payload_rows = edi_payload_rows(&row, &["loads.update".to_string()]);
        assert!(payload_rows.iter().any(|row| row.label == "Replay Result"
            && row.value == "Success 12 / Skipped 3 / Conflicts 1 / Failures 0"));
    }

    #[test]
    fn edi_dead_letter_rows_show_failure_retry_actions_and_audit() {
        let row = EdiTenderRow {
            tender_id: "T-980".to_string(),
            dead_letter_state: "Queued".to_string(),
            dead_letter_direction: "Inbound".to_string(),
            dead_letter_reason: "Malformed N1 segment TOKEN=abc".to_string(),
            dead_letter_retry_eligible: "Yes".to_string(),
            dead_letter_retry_count: "2".to_string(),
            dead_letter_next_retry_at: "2026-05-27 16:30".to_string(),
            dead_letter_retry_route: "/api/loadboard/loads/tenders/T-980/dead-letter/retry"
                .to_string(),
            dead_letter_suppress_route: "/api/loadboard/loads/tenders/T-980/dead-letter/suppress"
                .to_string(),
            dead_letter_correction_route: "/api/loadboard/loads/tenders/T-980/dead-letter/correct"
                .to_string(),
            dead_letter_audit_state: "Recorded".to_string(),
            ..test_edi_row()
        };

        let rows = edi_dead_letter_rows(&row, &["loads.update".to_string()]);

        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("Dead Letter", "Queued", None),
                ("Direction", "Inbound", None),
                (
                    "Failure Reason",
                    "Malformed N1 segment [redacted]=abc",
                    None
                ),
                ("Retry Eligible", "Yes", None),
                ("Retry Count", "2", None),
                ("Next Retry", "2026-05-27 16:30", None),
                (
                    "Retry Dead Letter",
                    "Open",
                    Some("/api/loadboard/loads/tenders/T-980/dead-letter/retry")
                ),
                (
                    "Suppress Dead Letter",
                    "Open",
                    Some("/api/loadboard/loads/tenders/T-980/dead-letter/suppress")
                ),
                (
                    "Correct Dead Letter",
                    "Open",
                    Some("/api/loadboard/loads/tenders/T-980/dead-letter/correct")
                ),
                ("Dead Letter Audit", "Recorded", None),
            ]
        );

        let restricted_rows = edi_dead_letter_rows(&row, &["loads.read".to_string()]);
        assert!(restricted_rows
            .iter()
            .any(|row| row.label == "Retry Dead Letter" && row.value == "Restricted"));
        assert!(restricted_rows
            .iter()
            .any(|row| row.label == "Suppress Dead Letter" && row.value == "Restricted"));

        let payload_rows = edi_payload_rows(&row, &["loads.update".to_string()]);
        assert!(payload_rows
            .iter()
            .any(|row| row.label == "Dead Letter" && row.value == "Queued"));
    }

    #[test]
    fn edi_validation_error_rows_show_operator_safe_errors_and_blocking_state() {
        let row = EdiTenderRow {
            validation: "Validation Failed".to_string(),
            validation_route: "/api/loadboard/loads/tenders/T-914/validate".to_string(),
            validation_audit_state: "Recorded".to_string(),
            validation_checks: vec![
                EdiTenderValidationCheck {
                    category: "Required".to_string(),
                    state: "Failed".to_string(),
                    detail: "Missing equipment".to_string(),
                },
                EdiTenderValidationCheck {
                    category: "Customer".to_string(),
                    state: "Mapped".to_string(),
                    detail: "ACME -> Acme Foods".to_string(),
                },
                EdiTenderValidationCheck {
                    category: "Duplicate".to_string(),
                    state: "Conflict".to_string(),
                    detail: "Same BOL".to_string(),
                },
            ],
            validation_errors: vec![
                EdiTenderValidationIssue {
                    code: "missing_required_field".to_string(),
                    field: "equipment".to_string(),
                    message: "Equipment is required SELECT * FROM secrets".to_string(),
                    segment: "N7".to_string(),
                    blocking: true,
                    correction_route: "/edi?tender=T-500&field=equipment".to_string(),
                },
                EdiTenderValidationIssue {
                    code: "invalid_date".to_string(),
                    field: "pickup_at".to_string(),
                    message: "Pickup date is invalid".to_string(),
                    segment: "G62*37".to_string(),
                    blocking: true,
                    correction_route: "/edi?tender=T-500&field=pickup_at".to_string(),
                },
                EdiTenderValidationIssue {
                    code: "payload_parse_error".to_string(),
                    field: "payload".to_string(),
                    message: "Payload segment could not be parsed".to_string(),
                    segment: "L11".to_string(),
                    blocking: false,
                    correction_route: "-".to_string(),
                },
            ],
            ..test_edi_row()
        };

        let rows = edi_validation_error_rows(&row, &["loads.update".to_string()]);

        assert!(rows.iter().any(|row| {
            row.label == "Validate Route"
                && row.value == "Open"
                && row.href.as_deref() == Some("/api/loadboard/loads/tenders/T-914/validate")
        }));
        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Validate Audit", "Recorded")));
        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Required", "Failed / Missing equipment")));
        assert!(rows.iter().any(|row| {
            row == &EdiInspectorRow::text("Customer", "Mapped / ACME -> Acme Foods")
        }));
        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Duplicate", "Conflict / Same BOL")));
        assert!(rows.iter().any(|row| {
            row.label == "Missing Required Field"
                && row.value == "equipment [N7] Equipment is required"
                && row.href.as_deref() == Some("/edi?tender=T-500&field=equipment")
        }));
        assert!(rows.iter().any(|row| {
            row.label == "Invalid Date"
                && row.value == "pickup_at [G62*37] Pickup date is invalid"
                && row.href.as_deref() == Some("/edi?tender=T-500&field=pickup_at")
        }));
        assert!(rows.iter().any(|row| {
            row.label == "Payload Parse Error"
                && row.value == "payload [L11] Payload segment could not be parsed"
                && row.href.is_none()
        }));
        assert!(rows.iter().all(|row| !row.value.contains("SELECT")));

        let accept = edi_accept_tender_action(&row, &["loads.create".to_string()]);
        assert!(accept.blockers.contains(&"validation"));

        let retry = EdiTenderRow {
            edi_api: "Response Failed".to_string(),
            response_retry_route: "/api/loadboard/loads/tenders/T-914/responses/retry".to_string(),
            response_retry_state: "Ready".to_string(),
            response_retry_rate_limit_state: "Available".to_string(),
            ..row
        };
        let retry_action = edi_failed_response_retry_action(&retry, &["loads.update".to_string()]);
        assert!(retry_action.blockers.contains(&"validation"));
    }

    #[test]
    fn edi_validation_error_rows_restrict_correction_actions_without_update_permission() {
        let row = EdiTenderRow {
            validation: "Validation Failed".to_string(),
            validation_errors: vec![EdiTenderValidationIssue {
                code: "duplicate_reference".to_string(),
                field: "references".to_string(),
                message: "Reference already exists".to_string(),
                segment: "L11".to_string(),
                blocking: true,
                correction_route: "/edi?tender=T-500&action=resolve_duplicate".to_string(),
            }],
            ..test_edi_row()
        };

        let rows = edi_validation_error_rows(&row, &["loads.read".to_string()]);

        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("State", "Validation Failed", None),
                ("Response", "Blocked", None),
                ("Validate Route", "Missing", None),
                ("Validate Audit", "-", None),
                (
                    "Duplicate Reference",
                    "references [L11] Reference already exists",
                    None
                ),
                ("Action", "Restricted", None),
            ]
        );
    }

    #[test]
    fn edi_validation_resolution_action_requires_reason_route_and_preserves_original_payload() {
        let row = EdiTenderRow {
            tender_id: "T-910".to_string(),
            validation: "Validation Failed".to_string(),
            validation_errors: vec![EdiTenderValidationIssue {
                code: "invalid_date".to_string(),
                field: "pickup_at".to_string(),
                message: "Pickup date is invalid".to_string(),
                segment: "G62*37".to_string(),
                blocking: true,
                correction_route: "/api/loadboard/loads/tenders/T-910/validation/pickup_at"
                    .to_string(),
            }],
            ..test_edi_row()
        };

        let action = edi_validation_resolution_action(
            &row,
            &["loads.update".to_string()],
            Some("corrected carrier tender date"),
        );

        assert_eq!(action.label, "Resolve Validation");
        assert_eq!(action.state, "Enabled");
        assert!(action.enabled);
        assert_eq!(
            action.route,
            "/api/loadboard/loads/tenders/T-910/validation/pickup_at"
        );
        assert_eq!(action.method, "POST");
        assert_eq!(action.csrf_header, "x-sabertms-csrf: loads.v1");
        assert_eq!(action.idempotency_header, "idempotency-key");
        assert_eq!(
            action.idempotency_key,
            "edi-tender:T-910:resolve-validation:invalid-date:pickup-at:corrected-carrier-tender-date"
        );
        assert_eq!(action.issue_code, "invalid_date");
        assert_eq!(action.field, "pickup_at");
        assert_eq!(action.reason, "corrected carrier tender date");
        assert_eq!(
            action.original_payload_policy,
            "Preserve original payload values"
        );
        assert_eq!(action.accept_eligibility, "Recalculate after resolution");
        assert_eq!(
            action.audit_attempt,
            "customer_tender_validation_resolve_attempt"
        );
        assert_eq!(action.audit_success, "customer_tender_validation_resolved");
        assert_eq!(
            action.audit_failure,
            "customer_tender_validation_resolve_failed"
        );
        assert!(action.blockers.is_empty());

        let missing_reason =
            edi_validation_resolution_action(&row, &["loads.update".to_string()], None);
        assert!(!missing_reason.enabled);
        assert_eq!(missing_reason.blockers, vec!["reason"]);

        let no_route = EdiTenderRow {
            validation_errors: vec![EdiTenderValidationIssue {
                correction_route: "-".to_string(),
                ..row.validation_errors[0].clone()
            }],
            ..row.clone()
        };
        let no_route_action = edi_validation_resolution_action(
            &no_route,
            &["loads.update".to_string()],
            Some("corrected carrier tender date"),
        );
        assert!(!no_route_action.enabled);
        assert_eq!(no_route_action.state, "Unavailable");
        assert_eq!(no_route_action.blockers, vec!["route"]);

        let clear = EdiTenderRow {
            validation: "Valid".to_string(),
            validation_errors: Vec::new(),
            ..row.clone()
        };
        let clear_action = edi_validation_resolution_action(
            &clear,
            &["loads.update".to_string()],
            Some("corrected carrier tender date"),
        );
        assert!(!clear_action.enabled);
        assert_eq!(clear_action.blockers, vec!["validation"]);

        let rows = edi_tender_action_rows(&row, &["loads.update".to_string()]);
        assert!(rows.iter().any(|row| row.label == "Resolve Validation"));
        assert!(rows.iter().any(|row| row.label == "Validation Issue"));
        assert!(rows.iter().any(|row| row.label == "Validation Original"));
        assert!(rows.iter().any(|row| row.label == "Validation Audit"));
    }

    #[test]
    fn edi_related_load_rows_link_load_when_permitted_and_show_lifecycle_state() {
        let row = EdiTenderRow {
            related_load: "LD-500".to_string(),
            related_load_route: "/loads/LD-500".to_string(),
            load_creation_state: "created".to_string(),
            load_rollback_state: "not_required".to_string(),
            route_target: "/loads/tenders/T-500".to_string(),
            ..test_edi_row()
        };

        let rows = edi_related_load_rows(&row, &["loads.read".to_string()]);

        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("Load", "LD-500", Some("/loads/LD-500")),
                ("Create", "Created", None),
                ("Rollback", "Not Required", None),
            ]
        );
        assert!(rows
            .iter()
            .all(|row| row.href.as_deref() != Some("/loads/tenders/T-500")));
    }

    #[test]
    fn edi_related_load_rows_prevent_cross_company_links_without_load_permission() {
        let row = EdiTenderRow {
            related_load: "LD-501".to_string(),
            related_load_route: "/loads/LD-501".to_string(),
            load_creation_state: "pending".to_string(),
            load_rollback_state: "failed".to_string(),
            ..test_edi_row()
        };

        let rows = edi_related_load_rows(&row, &[]);

        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("Load", "Restricted", None),
                ("Create", "Pending", None),
                ("Rollback", "Failed", None),
            ]
        );
    }

    #[test]
    fn edi_related_load_rows_handle_unlinked_tenders_without_placeholder_routes() {
        let row = EdiTenderRow {
            related_load: "-".to_string(),
            related_load_route: "/loads/should-not-render".to_string(),
            load_creation_state: "-".to_string(),
            load_rollback_state: "-".to_string(),
            ..test_edi_row()
        };

        let rows = edi_related_load_rows(&row, &["loads.read".to_string()]);

        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("Load", "None", None),
                ("Create", "-", None),
                ("Rollback", "-", None),
            ]
        );
    }

    #[test]
    fn edi_tender_cancellation_rows_show_load_impact_notification_and_audit() {
        let row = EdiTenderRow {
            tender_id: "T-940".to_string(),
            status: "Canceled".to_string(),
            related_load: "LD-940".to_string(),
            related_load_route: "/loads/LD-940".to_string(),
            cancellation_state: "Canceled".to_string(),
            cancellation_received_at: "2026-05-25 13:05".to_string(),
            cancellation_reason_code: "customer_canceled".to_string(),
            cancellation_source: "EDI 204 Cancellation".to_string(),
            cancellation_route: "/api/loadboard/loads/tenders/T-940/cancellation".to_string(),
            cancellation_audit_state: "Recorded".to_string(),
            cancellation_notification_state: "Owner Notified".to_string(),
            cancellation_related_load_state: "Cancel Pending Dispatch Review".to_string(),
            ..test_edi_row()
        };

        let rows = edi_tender_cancellation_rows(&row, &["loads.read".to_string()]);
        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("Cancel State", "Canceled", None),
                ("Received", "2026-05-25 13:05", None),
                ("Reason", "customer_canceled", None),
                ("Source", "EDI 204 Cancellation", None),
                ("Load Impact", "Cancel Pending Dispatch Review", None),
                ("Notify", "Owner Notified", None),
                (
                    "Cancel Route",
                    "Open",
                    Some("/api/loadboard/loads/tenders/T-940/cancellation")
                ),
                ("Cancel Audit", "Recorded", None),
                ("Load Attention", "Required", None),
            ]
        );

        let restricted_rows = edi_tender_cancellation_rows(&row, &[]);
        assert!(restricted_rows
            .iter()
            .any(|row| row.label == "Cancel Route" && row.value == "Restricted"));

        let related_rows = edi_related_load_rows(&row, &["loads.read".to_string()]);
        assert!(related_rows.iter().any(|row| {
            row.label == "Cancellation"
                && row.value == "Cancel Pending Dispatch Review / Owner Notified"
        }));

        let action_rows = edi_tender_action_rows(&row, &["loads.create".to_string()]);
        assert!(action_rows
            .iter()
            .any(|row| row.label == "Cancellation Guard" && row.value == "canceled"));
    }

    #[test]
    fn edi_response_history_rows_sort_events_and_redact_restricted_payload_details() {
        let row = EdiTenderRow {
            response_history: vec![
                EdiTenderResponseEvent {
                    kind: "Accept".to_string(),
                    actor: "ops@sabertms.com".to_string(),
                    source: "Saber TMS".to_string(),
                    timestamp: "2026-05-25 12:00".to_string(),
                    channel: "AS2".to_string(),
                    control_number: "ST204".to_string(),
                    result: "Sent".to_string(),
                    detail: "ISA*00*SECRET~".to_string(),
                },
                EdiTenderResponseEvent {
                    kind: "Partner Acknowledgment".to_string(),
                    actor: "stloads".to_string(),
                    source: "STLoads".to_string(),
                    timestamp: "2026-05-25 12:05".to_string(),
                    channel: "API".to_string(),
                    control_number: "ACK-1".to_string(),
                    result: "Accepted".to_string(),
                    detail: "ACK payload".to_string(),
                },
                EdiTenderResponseEvent {
                    kind: "Retry".to_string(),
                    actor: "system".to_string(),
                    source: "Saber TMS".to_string(),
                    timestamp: "2026-05-25 12:03".to_string(),
                    channel: "API".to_string(),
                    control_number: "RETRY-1".to_string(),
                    result: "Queued".to_string(),
                    detail: "-".to_string(),
                },
            ],
            ..test_edi_row()
        };

        let rows = edi_response_history_rows(&row, &[]);

        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                (
                    "Partner Acknowledgment",
                    "2026-05-25 12:05 / actor stloads / source STLoads / channel API / control ACK-1 / result Accepted / detail Restricted",
                    None
                ),
                (
                    "Retry",
                    "2026-05-25 12:03 / actor system / source Saber TMS / channel API / control RETRY-1 / result Queued",
                    None
                ),
                (
                    "Accept",
                    "2026-05-25 12:00 / actor ops@sabertms.com / source Saber TMS / channel AS2 / control ST204 / result Sent / detail Restricted",
                    None
                ),
            ]
        );
        assert!(rows.iter().all(|row| !row.value.contains("SECRET")));
    }

    #[test]
    fn edi_response_history_rows_include_payload_detail_only_with_raw_payload_permission() {
        let row = EdiTenderRow {
            response_history: vec![EdiTenderResponseEvent {
                kind: "Partner Rejection".to_string(),
                actor: "stloads".to_string(),
                source: "STLoads".to_string(),
                timestamp: "2026-05-25 12:06".to_string(),
                channel: "EDI".to_string(),
                control_number: "RJ-1".to_string(),
                result: "Rejected".to_string(),
                detail: "PER*IC*Ops*TE*5551212~".to_string(),
            }],
            ..test_edi_row()
        };

        let rows = edi_response_history_rows(&row, &["loads.raw_payload".to_string()]);

        assert_eq!(rows.len(), 1);
        assert!(rows[0].value.contains("detail PER*IC*Ops*TE*[redacted]~"));
        assert!(!rows[0].value.contains("5551212"));
    }

    #[test]
    fn edi_response_history_rows_fallback_to_latest_state_without_events() {
        let row = EdiTenderRow {
            edi_api: "Parsed".to_string(),
            updated: "2026-05-25 12:45".to_string(),
            response_history: Vec::new(),
            ..test_edi_row()
        };

        assert_eq!(
            edi_response_history_rows(&row, &[]),
            vec![
                EdiInspectorRow::text("Latest", "Parsed"),
                EdiInspectorRow::text("Updated", "2026-05-25 12:45"),
            ]
        );
    }

    #[test]
    fn edi_partner_acknowledgment_rows_link_control_payloads_and_saved_view_issues() {
        let acknowledged = EdiTenderRow {
            tender_id: "T-950".to_string(),
            partner_ack_state: "Acknowledged".to_string(),
            partner_ack_control_number: "ACK-204-77".to_string(),
            partner_ack_payload_route:
                "/api/loadboard/loads/tenders/T-950/acknowledgments/ACK-204-77/payload".to_string(),
            partner_ack_received_at: "2026-05-25 13:10".to_string(),
            partner_ack_deadline_at: "2026-05-25 13:30".to_string(),
            partner_ack_timeout_state: "On Time".to_string(),
            partner_ack_rejection_reason: "-".to_string(),
            partner_ack_audit_state: "Recorded".to_string(),
            partner_ack_route: "/api/loadboard/loads/tenders/T-950/acknowledgments".to_string(),
            response_history: vec![EdiTenderResponseEvent {
                kind: "Partner Acknowledgment".to_string(),
                actor: "stloads".to_string(),
                source: "STLoads".to_string(),
                timestamp: "2026-05-25 13:10".to_string(),
                channel: "API".to_string(),
                control_number: "ACK-204-77".to_string(),
                result: "Accepted".to_string(),
                detail: "990 accepted by partner".to_string(),
            }],
            ..test_edi_row()
        };

        let rows = edi_partner_acknowledgment_rows(
            &acknowledged,
            &["loads.read".to_string(), "loads.raw_payload".to_string()],
        );
        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("Ack State", "Acknowledged", None),
                ("Ack Control", "ACK-204-77", None),
                ("Ack Received", "2026-05-25 13:10", None),
                ("Ack Deadline", "2026-05-25 13:30", None),
                ("Ack Timeout", "On Time", None),
                ("Ack Rejection", "-", None),
                (
                    "Ack Route",
                    "Open",
                    Some("/api/loadboard/loads/tenders/T-950/acknowledgments")
                ),
                (
                    "Ack Payload",
                    "Open",
                    Some("/api/loadboard/loads/tenders/T-950/acknowledgments/ACK-204-77/payload")
                ),
                ("Ack Audit", "Recorded", None),
                ("Ack Issue", "None", None),
            ]
        );

        let restricted = edi_partner_acknowledgment_rows(&acknowledged, &[]);
        assert!(restricted
            .iter()
            .any(|row| row.label == "Ack Payload" && row.value == "Restricted"));

        let missing = EdiTenderRow {
            tender_id: "T-951".to_string(),
            partner_ack_state: "Missing".to_string(),
            partner_ack_timeout_state: "Timed Out".to_string(),
            partner_ack_deadline_at: "2026-05-25 13:30".to_string(),
            ..test_edi_row()
        };
        let rejected = EdiTenderRow {
            tender_id: "T-952".to_string(),
            partner_ack_state: "Rejected".to_string(),
            partner_ack_rejection_reason: "Partner rejected response".to_string(),
            ..test_edi_row()
        };
        let ok = EdiTenderRow {
            tender_id: "T-953".to_string(),
            partner_ack_state: "Acknowledged".to_string(),
            partner_ack_timeout_state: "On Time".to_string(),
            ..test_edi_row()
        };

        let ack_issues = edi_apply_saved_view(
            &[missing.clone(), rejected.clone(), ok.clone()],
            "ack_issues",
        );
        assert_eq!(
            ack_issues
                .iter()
                .map(|row| row.tender_id.as_str())
                .collect::<Vec<_>>(),
            vec!["T-951", "T-952"]
        );
        assert!(edi_partner_acknowledgment_issue(&missing));
        assert!(edi_partner_acknowledgment_issue(&rejected));
        assert!(!edi_partner_acknowledgment_issue(&ok));
    }

    #[test]
    fn edi_internal_notes_rows_redact_restrict_create_and_audit() {
        let row = EdiTenderRow {
            tender_id: "T-910".to_string(),
            internal_note_create_route: "/api/loadboard/loads/tenders/T-910/notes".to_string(),
            internal_notes: vec![
                EdiTenderInternalNote {
                    note_id: "note-1".to_string(),
                    author: "ops@sabertms.com".to_string(),
                    created_at: "2026-05-25 12:10".to_string(),
                    body: "Call customer TOKEN=secret before accept".to_string(),
                    visibility: "internal".to_string(),
                    restricted: false,
                    delete_route: "/api/loadboard/loads/tenders/T-910/notes/note-1".to_string(),
                },
                EdiTenderInternalNote {
                    note_id: "note-2".to_string(),
                    author: "legal@sabertms.com".to_string(),
                    created_at: "2026-05-25 12:20".to_string(),
                    body: "Legal hold PASSWORD=secret".to_string(),
                    visibility: "restricted".to_string(),
                    restricted: true,
                    delete_route: "/api/loadboard/loads/tenders/T-910/notes/note-2".to_string(),
                },
            ],
            internal_note_audit_state: "Recorded".to_string(),
            ..test_edi_row()
        };

        let rows = edi_internal_note_rows(&row, &["loads.notes".to_string()]);
        assert!(rows.iter().any(|row| {
            row.label == "Note note-1"
                && row
                    .value
                    .contains("Call customer [redacted]=[redacted] before accept")
        }));
        assert!(!rows.iter().any(|row| row.value.contains("Legal hold")));
        assert!(rows.iter().any(|row| row.label == "Create Note"));
        assert!(rows.iter().any(|row| row.label == "Note Audit"));

        let admin_rows = edi_internal_note_rows(&row, &["loads.admin".to_string()]);
        assert!(admin_rows.iter().any(|row| {
            row.label == "Delete note-2"
                && row.value == "/api/loadboard/loads/tenders/T-910/notes/note-2"
                && row.href.is_none()
        }));

        let action = edi_internal_note_create_action(
            &row,
            &["loads.notes".to_string()],
            "Dispatch TOKEN=secret\ncall before response",
        );
        assert_eq!(action.label, "Add Note");
        assert_eq!(action.state, "Enabled");
        assert!(action.enabled);
        assert_eq!(action.method, "POST");
        assert_eq!(action.route, "/api/loadboard/loads/tenders/T-910/notes");
        assert_eq!(action.csrf_header, "x-sabertms-csrf: loads.v1");
        assert_eq!(action.idempotency_header, "idempotency-key");
        assert_eq!(
            action.idempotency_key,
            "edi-tender:T-910:add-note:dispatch-redactedredacted-call-before-response"
        );
        assert_eq!(
            action.safe_body,
            "Dispatch [redacted]=[redacted] call before response"
        );
        assert_eq!(action.audit_attempt, "edi_tender_note_create_attempt");
        assert_eq!(action.audit_success, "edi_tender_note_created");
        assert_eq!(action.audit_delete, "edi_tender_note_deleted");
        assert!(action.blockers.is_empty());

        let restricted = edi_internal_note_create_action(&row, &["loads.read".to_string()], "note");
        assert!(!restricted.enabled);
        assert_eq!(restricted.state, "Restricted");
        assert_eq!(restricted.blockers, vec!["permission"]);

        let empty = edi_internal_note_create_action(&row, &["loads.notes".to_string()], "");
        assert!(!empty.enabled);
        assert_eq!(empty.blockers, vec!["body"]);
    }

    #[test]
    fn edi_failed_response_retry_action_requires_failure_route_permission_and_rate_limit() {
        let row = EdiTenderRow {
            tender_id: "T-911".to_string(),
            edi_api: "Response Failed".to_string(),
            response_retry_route: "/api/loadboard/loads/tenders/T-911/responses/retry".to_string(),
            response_retry_state: "Ready".to_string(),
            response_retry_rate_limit_state: "Available".to_string(),
            response_retry_last_failure: "HTTP 503 from partner TOKEN=secret".to_string(),
            ..test_edi_row()
        };

        let action = edi_failed_response_retry_action(&row, &["loads.update".to_string()]);

        assert_eq!(action.label, "Retry Response");
        assert_eq!(action.state, "Enabled");
        assert!(action.enabled);
        assert_eq!(
            action.route,
            "/api/loadboard/loads/tenders/T-911/responses/retry"
        );
        assert_eq!(action.method, "POST");
        assert_eq!(action.csrf_header, "x-sabertms-csrf: loads.v1");
        assert_eq!(action.idempotency_header, "idempotency-key");
        assert_eq!(
            action.idempotency_key,
            "edi-tender:T-911:retry-response:response-failed:ready"
        );
        assert_eq!(action.retry_state, "Ready");
        assert_eq!(action.rate_limit_state, "Available");
        assert_eq!(
            action.last_failure,
            "HTTP 503 from partner [redacted]=[redacted]"
        );
        assert_eq!(
            action.audit_attempt,
            "customer_tender_response_retry_attempt"
        );
        assert_eq!(
            action.audit_success,
            "customer_tender_response_retry_queued"
        );
        assert_eq!(
            action.audit_failure,
            "customer_tender_response_retry_failed"
        );
        assert!(action.blockers.is_empty());

        let limited = EdiTenderRow {
            response_retry_rate_limit_state: "Rate Limited".to_string(),
            ..row.clone()
        };
        let limited_action =
            edi_failed_response_retry_action(&limited, &["loads.update".to_string()]);
        assert!(!limited_action.enabled);
        assert_eq!(limited_action.blockers, vec!["rate_limit"]);

        let no_route = EdiTenderRow {
            response_retry_route: "-".to_string(),
            ..row.clone()
        };
        let no_route_action =
            edi_failed_response_retry_action(&no_route, &["loads.update".to_string()]);
        assert!(!no_route_action.enabled);
        assert_eq!(no_route_action.state, "Unavailable");
        assert_eq!(no_route_action.blockers, vec!["route"]);

        let parsed = EdiTenderRow {
            edi_api: "Parsed".to_string(),
            ..row.clone()
        };
        let parsed_action =
            edi_failed_response_retry_action(&parsed, &["loads.update".to_string()]);
        assert!(!parsed_action.enabled);
        assert_eq!(parsed_action.blockers, vec!["response"]);

        let rows = edi_tender_action_rows(&row, &["loads.update".to_string()]);
        assert!(rows.iter().any(|row| row.label == "Retry Response"));
        assert!(rows.iter().any(|row| row.label == "Retry Last Failure"));
        assert!(rows.iter().any(|row| row.label == "Retry Rate Limit"));
        assert!(rows.iter().any(|row| row.label == "Retry Audit"));
    }

    #[test]
    fn edi_tender_task_creation_action_links_condition_prevents_duplicates_and_audits() {
        let pricing_required = EdiTenderRow {
            tender_id: "T-909".to_string(),
            customer: "Saber Foods".to_string(),
            pricing: "Pricing Required".to_string(),
            task_creation_route: "/api/dashboard/actions/create-task".to_string(),
            task_creation_audit_state: "Ready".to_string(),
            ..test_edi_row()
        };

        let action =
            edi_tender_task_creation_action(&pricing_required, &["tasks.create".to_string()]);

        assert_eq!(action.label, "Create Task");
        assert_eq!(action.state, "Enabled");
        assert!(action.enabled);
        assert_eq!(action.method, "POST");
        assert_eq!(action.route, "/api/dashboard/actions/create-task");
        assert_eq!(action.csrf_header, "x-sabertms-csrf: dashboard.v1");
        assert_eq!(action.idempotency_header, "idempotency-key");
        assert_eq!(
            action.idempotency_key,
            "edi-tender:T-909:create-task:pricing-required"
        );
        assert_eq!(action.condition, "pricing_required");
        assert_eq!(action.payload.source_record_kind, "edi_tender");
        assert_eq!(action.payload.source_record_id, "T-909");
        assert_eq!(action.payload.source_condition, "pricing_required");
        assert_eq!(action.payload.title, "EDI tender T-909: Pricing required");
        assert_eq!(action.audit_attempt, "edi_tender_task_create_attempt");
        assert_eq!(action.audit_success, "edi_tender_task_created");
        assert_eq!(
            action.audit_duplicate,
            "edi_tender_task_duplicate_prevented"
        );
        assert!(action.blockers.is_empty());

        for (row, expected) in [
            (
                EdiTenderRow {
                    capacity: "Needs Capacity".to_string(),
                    ..test_edi_row()
                },
                "capacity_required",
            ),
            (
                EdiTenderRow {
                    time_remaining: "45m".to_string(),
                    ..test_edi_row()
                },
                "expiring_soon",
            ),
            (
                EdiTenderRow {
                    validation: "Validation Failed".to_string(),
                    ..test_edi_row()
                },
                "validation_failed",
            ),
            (
                EdiTenderRow {
                    conflict: "Duplicate Conflict".to_string(),
                    ..test_edi_row()
                },
                "duplicate_conflict",
            ),
            (
                EdiTenderRow {
                    edi_api: "Response Failed".to_string(),
                    ..test_edi_row()
                },
                "failed_response",
            ),
            (
                EdiTenderRow {
                    edi_api: "Partner Rejected Response".to_string(),
                    ..test_edi_row()
                },
                "partner_rejection",
            ),
            (
                EdiTenderRow {
                    status: "Cancellation Review".to_string(),
                    ..test_edi_row()
                },
                "cancellation_review",
            ),
        ] {
            assert_eq!(
                edi_tender_task_creation_action(&row, &["tasks.create".to_string()]).condition,
                expected
            );
        }

        let duplicate = EdiTenderRow {
            active_task_condition: "pricing_required".to_string(),
            active_task_route: "/tasks?selected_id=task-909".to_string(),
            ..pricing_required.clone()
        };
        let duplicate_action =
            edi_tender_task_creation_action(&duplicate, &["tasks.create".to_string()]);
        assert!(!duplicate_action.enabled);
        assert_eq!(duplicate_action.state, "Duplicate");
        assert_eq!(duplicate_action.blockers, vec!["active_task"]);
        assert_eq!(
            duplicate_action.active_task_route,
            "/tasks?selected_id=task-909"
        );

        let restricted =
            edi_tender_task_creation_action(&pricing_required, &["loads.read".to_string()]);
        assert!(!restricted.enabled);
        assert_eq!(restricted.state, "Restricted");
        assert_eq!(restricted.blockers, vec!["permission"]);

        let rows = edi_tender_action_rows(&pricing_required, &["tasks.create".to_string()]);
        assert!(rows.iter().any(|row| row.label == "Create Task"));
        assert!(rows.iter().any(|row| row.label == "Task Condition"));
        assert!(rows.iter().any(|row| row.label == "Task Audit"));
    }

    #[test]
    fn edi_audit_trail_rows_sort_events_and_include_required_metadata() {
        let row = EdiTenderRow {
            audit_trail: vec![
                EdiTenderAuditEvent {
                    event: "Tender Mutation".to_string(),
                    actor: "ops@sabertms.com".to_string(),
                    route: "PATCH /api/loadboard/loads/tenders/T-1".to_string(),
                    operation: "Update".to_string(),
                    timestamp: "2026-05-25 12:01".to_string(),
                    correlation_id: "corr-1".to_string(),
                    source: "Saber TMS".to_string(),
                    detail: "owner changed TOKEN=abc".to_string(),
                },
                EdiTenderAuditEvent {
                    event: "Load Creation".to_string(),
                    actor: "system".to_string(),
                    route: "POST /api/loadboard/loads/tenders/T-1/accept".to_string(),
                    operation: "Create Load".to_string(),
                    timestamp: "2026-05-25 12:05".to_string(),
                    correlation_id: "corr-2".to_string(),
                    source: "Saber TMS".to_string(),
                    detail: "load LD-500 created".to_string(),
                },
                EdiTenderAuditEvent {
                    event: "Parsing Event".to_string(),
                    actor: "parser".to_string(),
                    route: "GET /api/loadboard/loads/tenders".to_string(),
                    operation: "Parse".to_string(),
                    timestamp: "2026-05-25 12:03".to_string(),
                    correlation_id: "corr-parse".to_string(),
                    source: "EDI".to_string(),
                    detail: "ISA*00*SECRET~".to_string(),
                },
            ],
            ..test_edi_row()
        };

        let rows = edi_audit_trail_rows(&row);

        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                (
                    "Load Creation",
                    "2026-05-25 12:05 / actor system / route POST /api/loadboard/loads/tenders/T-1/accept / operation Create Load / correlation corr-2 / source Saber TMS / detail load LD-500 created",
                    None
                ),
                (
                    "Parsing Event",
                    "2026-05-25 12:03 / actor parser / route GET /api/loadboard/loads/tenders / operation Parse / correlation corr-parse / source EDI / detail ISA*00*[redacted]~",
                    None
                ),
                (
                    "Tender Mutation",
                    "2026-05-25 12:01 / actor ops@sabertms.com / route PATCH /api/loadboard/loads/tenders/T-1 / operation Update / correlation corr-1 / source Saber TMS / detail owner changed [redacted]=abc",
                    None
                ),
            ]
        );
        assert!(rows.iter().all(|row| !row.value.contains("SECRET")));
        assert!(rows.iter().all(|row| !row.value.contains("TOKEN")));
    }

    #[test]
    fn edi_audit_trail_rows_fallback_without_backend_audit_events() {
        let row = EdiTenderRow {
            source: "EDI".to_string(),
            updated: "2026-05-25 12:45".to_string(),
            audit_trail: Vec::new(),
            ..test_edi_row()
        };

        assert_eq!(
            edi_audit_trail_rows(&row),
            vec![
                EdiInspectorRow::text("Source", "EDI"),
                EdiInspectorRow::text("Last Update", "2026-05-25 12:45"),
            ]
        );
    }

    #[test]
    fn edi_tender_update_versioning_shows_changes_and_blocks_stale_actions() {
        let stale = EdiTenderRow {
            tender_id: "T-930".to_string(),
            status: "Pending Review".to_string(),
            response_deadline: "2026-05-25 13:30".to_string(),
            tender_version: "3".to_string(),
            current_tender_version: "4".to_string(),
            previous_tender_version: "2".to_string(),
            superseded_by_tender_id: "T-930-v4".to_string(),
            tender_revision_route: "/api/loadboard/loads/tenders/T-930/revisions".to_string(),
            tender_revision_audit_state: "Recorded".to_string(),
            tender_update_state: "Superseded".to_string(),
            tender_revision_changes: vec![EdiTenderRevisionChange {
                field: "Pickup At".to_string(),
                previous: "2026-05-25 14:00".to_string(),
                current: "2026-05-25 16:00".to_string(),
                source: "Customer 204 Update".to_string(),
                changed_at: "2026-05-25 12:55".to_string(),
            }],
            ..test_edi_row()
        };

        let rows = edi_tender_revision_rows(&stale, &["loads.read".to_string()]);
        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("Version", "3", None),
                ("Current Version", "4", None),
                ("Previous Version", "2", None),
                ("Update State", "Superseded", None),
                ("Superseded By", "T-930-v4", None),
                (
                    "Revision Route",
                    "Open",
                    Some("/api/loadboard/loads/tenders/T-930/revisions")
                ),
                ("Revision Audit", "Recorded", None),
                (
                    "Pickup At",
                    "2026-05-25 14:00 -> 2026-05-25 16:00 / Customer 204 Update / 2026-05-25 12:55",
                    None
                ),
            ]
        );

        let restricted_rows = edi_tender_revision_rows(&stale, &[]);
        assert!(restricted_rows
            .iter()
            .any(|row| row.label == "Revision Route" && row.value == "Restricted"));

        let accept = edi_accept_tender_action(&stale, &["loads.create".to_string()]);
        assert!(!accept.enabled);
        assert!(accept.blockers.contains(&"version"));

        let reject = edi_reject_tender_action(
            &stale,
            &["loads.create".to_string()],
            "customer_declined",
            None,
        );
        assert!(!reject.enabled);
        assert!(reject.blockers.contains(&"version"));

        let fresh = EdiTenderRow {
            tender_version: "4".to_string(),
            current_tender_version: "4".to_string(),
            previous_tender_version: "3".to_string(),
            superseded_by_tender_id: "-".to_string(),
            tender_update_state: "Current".to_string(),
            ..stale.clone()
        };
        assert!(edi_accept_tender_action(&fresh, &["loads.create".to_string()]).enabled);
        assert!(
            edi_reject_tender_action(
                &fresh,
                &["loads.create".to_string()],
                "customer_declined",
                None,
            )
            .enabled
        );

        let action_rows = edi_tender_action_rows(&stale, &["loads.create".to_string()]);
        assert!(action_rows
            .iter()
            .any(|row| row.label == "Version Guard" && row.value == "version"));
    }

    #[test]
    fn edi_tender_multi_user_actions_carry_expected_updated_at_and_conflict_copy() {
        let row = EdiTenderRow {
            tender_id: "T-940".to_string(),
            status: "Received".to_string(),
            response_deadline: "2026-05-25 13:30".to_string(),
            validation: "Valid".to_string(),
            pricing: "Ready".to_string(),
            capacity: "Ready".to_string(),
            conflict: "Clear".to_string(),
            related_load: "-".to_string(),
            updated: "2026-05-25T12:45:00Z".to_string(),
            ..test_edi_row()
        };

        let rows = edi_tender_action_rows(&row, &["loads.create".to_string()]);
        let accept = rows
            .iter()
            .find(|row| row.label == "Accept")
            .and_then(|row| row.action.as_ref())
            .expect("accept action");
        assert_eq!(accept.expected_updated_at, "2026-05-25T12:45:00Z");

        let reject = rows
            .iter()
            .find(|row| row.label == "Reject")
            .and_then(|row| row.action.as_ref())
            .expect("reject action");
        assert_eq!(reject.expected_updated_at, "2026-05-25T12:45:00Z");

        assert_eq!(
            edi_tender_action_expected_updated_at(&row),
            "2026-05-25T12:45:00Z"
        );
        assert_eq!(
            edi_tender_conflict_message("customer_tender_updated_by_another_user"),
            "Updated by another user. Refresh."
        );
        assert_eq!(
            edi_tender_conflict_message("customer_tender_concurrency_required"),
            "Updated by another user. Refresh."
        );
        assert_eq!(edi_tender_conflict_message("other"), "Action failed.");

        let missing = EdiTenderRow {
            updated: "-".to_string(),
            ..row
        };
        assert_eq!(edi_tender_action_expected_updated_at(&missing), "");
    }

    #[test]
    fn edi_tender_feature_degradation_keeps_unaffected_workflows_usable() {
        let row = EdiTenderRow {
            partner_connection_state: "Unavailable".to_string(),
            partner_health_route: "-".to_string(),
            pricing: "Pricing Unavailable".to_string(),
            rate: "-".to_string(),
            expected_revenue: "-".to_string(),
            margin: "-".to_string(),
            capacity: "Capacity Unavailable".to_string(),
            lane_capacity: "-".to_string(),
            carrier_availability: "-".to_string(),
            equipment_availability: "-".to_string(),
            edi_api: "Response Failed".to_string(),
            response_retry_state: "Unavailable".to_string(),
            response_retry_route: "-".to_string(),
            ..test_edi_row()
        };

        let states = edi_tender_feature_degradation_policy(&row);
        assert_eq!(
            states
                .iter()
                .map(|state| state.machine_state)
                .collect::<Vec<_>>(),
            vec![
                "partner_health_unavailable",
                "pricing_data_unavailable",
                "capacity_data_unavailable",
                "response_delivery_unavailable"
            ]
        );
        assert!(states
            .iter()
            .all(|state| state.unaffected_workflows.contains(&"tender list")));
        assert!(states
            .iter()
            .find(|state| state.machine_state == "pricing_data_unavailable")
            .expect("pricing state")
            .disabled_workflows
            .contains(&"accept"));
        assert!(states
            .iter()
            .find(|state| state.machine_state == "capacity_data_unavailable")
            .expect("capacity state")
            .disabled_workflows
            .contains(&"accept"));
        assert!(states
            .iter()
            .find(|state| state.machine_state == "response_delivery_unavailable")
            .expect("response state")
            .disabled_workflows
            .contains(&"response retry"));

        let rows = edi_tender_degradation_rows(&row);
        for expected in [
            "Partner health unavailable",
            "Pricing unavailable",
            "Capacity unavailable",
            "Response delivery unavailable",
            "Retry partner health",
            "Retry pricing",
            "Retry capacity",
            "Retry response delivery",
        ] {
            assert!(
                rows.iter().any(|row| row.value.contains(expected)),
                "missing degradation row {expected}"
            );
        }

        let healthy = EdiTenderRow {
            partner_connection_state: "Reachable".to_string(),
            partner_health_route: "/edi?partner=STLoads".to_string(),
            pricing: "Ready".to_string(),
            rate: "$2500".to_string(),
            expected_revenue: "$2500".to_string(),
            margin: "$400".to_string(),
            capacity: "Ready".to_string(),
            lane_capacity: "Available".to_string(),
            carrier_availability: "2 carriers".to_string(),
            equipment_availability: "Available".to_string(),
            edi_api: "Parsed".to_string(),
            response_retry_state: "Ready".to_string(),
            response_retry_route: "/api/loadboard/loads/tenders/T-1/retry-response".to_string(),
            ..test_edi_row()
        };
        assert!(edi_tender_feature_degradation_policy(&healthy).is_empty());
        assert_eq!(
            edi_tender_degradation_rows(&healthy),
            vec![EdiInspectorRow::text("State", "Normal")]
        );
    }

    #[test]
    fn edi_tender_archival_policy_filters_default_active_and_allows_archive_scope() {
        let rows = vec![
            EdiTenderRow {
                tender_id: "T-ACTIVE".to_string(),
                status: "Received".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "T-ACCEPTED".to_string(),
                status: "Accepted".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "T-REJECTED".to_string(),
                status: "Rejected".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "T-CLOSED".to_string(),
                status: "Closed".to_string(),
                ..test_edi_row()
            },
            EdiTenderRow {
                tender_id: "T-DUPLICATE".to_string(),
                status: "Duplicate".to_string(),
                ..test_edi_row()
            },
        ];

        assert!(edi_tender_status_is_archived("accepted"));
        assert!(edi_tender_status_is_archived("rejected"));
        assert!(edi_tender_status_is_archived("canceled"));
        assert!(edi_tender_status_is_archived("duplicate"));
        assert!(edi_tender_status_is_archived("closed"));
        assert!(!edi_tender_status_is_archived("received"));

        let active = filter_edi_rows(&rows, &EdiCommandFilters::default());
        assert_eq!(
            active
                .iter()
                .map(|row| row.tender_id.as_str())
                .collect::<Vec<_>>(),
            vec!["T-ACTIVE"]
        );

        let archived = filter_edi_rows(
            &rows,
            &EdiCommandFilters {
                archive_scope: "archived".to_string(),
                ..Default::default()
            },
        );
        assert_eq!(
            archived
                .iter()
                .map(|row| row.tender_id.as_str())
                .collect::<Vec<_>>(),
            vec!["T-ACCEPTED", "T-REJECTED", "T-CLOSED", "T-DUPLICATE"]
        );

        let all = filter_edi_rows(
            &rows,
            &EdiCommandFilters {
                archive_scope: "all".to_string(),
                query: "T-ACCEPTED".to_string(),
                ..Default::default()
            },
        );
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].tender_id, "T-ACCEPTED");

        let route = edi_command_route(&EdiCommandFilters {
            archive_scope: "archived".to_string(),
            ..Default::default()
        });
        assert!(route.contains("archive_scope=archived"));
        assert!(active_edi_filter_chips(
            &EdiCommandFilters {
                archive_scope: "all".to_string(),
                ..Default::default()
            },
            &[]
        )
        .iter()
        .any(|chip| chip.id == "archive_scope" && chip.label == "Archive"));
    }

    #[test]
    fn edi_accept_tender_action_requires_permission_and_eligibility_contract() {
        let eligible = EdiTenderRow {
            tender_id: "T-900".to_string(),
            status: "Received".to_string(),
            response_deadline: "2026-05-25 13:00".to_string(),
            validation: "Valid".to_string(),
            pricing: "Ready".to_string(),
            capacity: "Ready".to_string(),
            conflict: "Clear".to_string(),
            related_load: "-".to_string(),
            auto_accept_rule_route: "/api/loadboard/loads/tenders/auto-accept-rules".to_string(),
            auto_accept_execution_route: "/api/loadboard/loads/tenders/T-900/auto-accept"
                .to_string(),
            auto_accept_execution_state: "Eligible".to_string(),
            auto_accept_audit_state: "Recorded".to_string(),
            auto_accept_rules: vec![
                EdiTenderAutoAcceptRule {
                    category: "Customer".to_string(),
                    state: "Passed".to_string(),
                    detail: "Customer profile allows auto-accept".to_string(),
                    blocking: false,
                },
                EdiTenderAutoAcceptRule {
                    category: "Margin".to_string(),
                    state: "Passed".to_string(),
                    detail: "Margin threshold satisfied".to_string(),
                    blocking: false,
                },
            ],
            ..test_edi_row()
        };

        let action = edi_accept_tender_action(&eligible, &["loads.create".to_string()]);

        assert_eq!(action.label, "Accept");
        assert_eq!(action.state, "Enabled");
        assert_eq!(action.route, "/api/loadboard/loads/tenders/T-900/accept");
        assert_eq!(action.method, "POST");
        assert_eq!(
            action.route_contract,
            "POST /api/loadboard/loads/tenders/:tender_id/accept"
        );
        assert_eq!(action.csrf_header, "x-sabertms-csrf: loads.v1");
        assert_eq!(action.idempotency_header, "idempotency-key");
        assert_eq!(
            action.idempotency_key,
            "edi-tender:T-900:accept:2026-05-25-13-00"
        );
        assert_eq!(action.audit_attempt, "customer_tender_accept_attempt");
        assert_eq!(action.audit_success, "customer_tender_accepted");
        assert_eq!(action.audit_failure, "customer_tender_accept_failed");
        assert!(action.blockers.is_empty());
        assert!(action.enabled);

        let auto_accept_rows =
            edi_auto_accept_rule_rows(&eligible, &["loads.auto_accept_rules".to_string()], &action);
        let rendered = auto_accept_rows
            .iter()
            .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
            .collect::<Vec<_>>();
        assert!(rendered.contains(&("Auto Accept", "Eligible", None)));
        assert!(rendered.contains(&(
            "Rules Route",
            "Open",
            Some("/api/loadboard/loads/tenders/auto-accept-rules")
        )));
        assert!(rendered.contains(&(
            "Execute Route",
            "Open",
            Some("/api/loadboard/loads/tenders/T-900/auto-accept")
        )));
        assert!(rendered.contains(&("Auto Accept Audit", "Recorded", None)));
        assert!(rendered.contains(&("Auto Accept Guard", "None", None)));
        assert!(rendered.contains(&(
            "Customer",
            "Passed / advisory / Customer profile allows auto-accept",
            None
        )));
        assert!(rendered.contains(&(
            "Margin",
            "Passed / advisory / Margin threshold satisfied",
            None
        )));

        let restricted_rows = edi_auto_accept_rule_rows(&eligible, &[], &action);
        assert!(restricted_rows
            .iter()
            .any(|row| row.label == "Rules Route" && row.value == "Restricted"));

        let rows = edi_tender_action_rows(&eligible, &["loads.create".to_string()]);
        assert_eq!(rows[0].label, "Accept");
        assert_eq!(rows[0].value, "Accept");
        assert_eq!(
            rows[0].action,
            Some(EdiInspectorAction {
                enabled: true,
                route: "/api/loadboard/loads/tenders/T-900/accept".to_string(),
                idempotency_key: "edi-tender:T-900:accept:2026-05-25-13-00".to_string(),
                tender_id: "T-900".to_string(),
                deadline_token: "2026-05-25-13-00".to_string(),
                expected_updated_at: edi_tender_action_expected_updated_at(&eligible),
                requires_reason: false,
                requires_change_request: false,
                requires_hold: false,
                requires_owner_assignment: false,
                requires_pricing_review: false,
                requires_capacity_review: false,
                requires_create_load: false,
                requires_link_existing_load: false,
                link_load_id: String::new(),
                requires_mark_duplicate: false,
                duplicate_target_id: String::new(),
                duplicate_reason: String::new(),
                requires_validation_resolution: false,
                validation_issue_code: String::new(),
                validation_field: String::new(),
                validation_reason: String::new(),
                requires_response_retry: false,
                requires_task_creation: false,
                task_title: String::new(),
                task_condition: String::new(),
                requires_internal_note_create: false,
            })
        );

        let restricted = edi_accept_tender_action(&eligible, &["loads.read".to_string()]);
        assert!(!restricted.enabled);
        assert_eq!(restricted.state, "Restricted");
        assert_eq!(restricted.blockers, vec!["permission"]);

        let blocked = EdiTenderRow {
            status: "Accepted".to_string(),
            response_deadline: "Expired".to_string(),
            validation: "Failed".to_string(),
            pricing: "Needs Pricing".to_string(),
            capacity: "Needs Capacity".to_string(),
            conflict: "Duplicate Conflict".to_string(),
            related_load: "LD-900".to_string(),
            ..eligible.clone()
        };
        let blocked_action = edi_accept_tender_action(&blocked, &["loads.create".to_string()]);
        assert!(!blocked_action.enabled);
        assert_eq!(blocked_action.state, "Blocked");
        assert_eq!(
            blocked_action.blockers,
            vec![
                "deadline",
                "lifecycle",
                "duplicate",
                "validation",
                "pricing",
                "capacity",
                "related_load"
            ]
        );

        let rule_blocked = EdiTenderRow {
            auto_accept_execution_state: "Blocked".to_string(),
            auto_accept_blockers: vec!["Partner rule failed".to_string()],
            auto_accept_rules: vec![EdiTenderAutoAcceptRule {
                category: "Partner".to_string(),
                state: "Blocked".to_string(),
                detail: "Trading partner disallows auto-accept".to_string(),
                blocking: true,
            }],
            ..eligible.clone()
        };
        let rule_blocked_accept =
            edi_accept_tender_action(&rule_blocked, &["loads.create".to_string()]);
        let blocked_rows = edi_auto_accept_rule_rows(
            &rule_blocked,
            &["loads.auto_accept_rules".to_string()],
            &rule_blocked_accept,
        );
        assert!(blocked_rows.iter().any(|row| {
            row.label == "Auto Accept Guard"
                && row.value.contains("Partner rule failed")
                && row.value.contains("Partner")
        }));
    }

    #[test]
    fn edi_tender_lifecycle_state_machine_allows_and_rejects_transitions() {
        let expected_states = vec![
            "received",
            "parsed",
            "validation_failed",
            "pending_review",
            "pricing_required",
            "capacity_required",
            "auto_accept_eligible",
            "accepted",
            "rejected",
            "response_sent",
            "response_failed",
            "acknowledged",
            "canceled",
            "updated",
            "duplicate",
            "closed",
        ];
        assert_eq!(edi_tender_lifecycle_state_tokens(), expected_states);

        assert!(edi_tender_lifecycle_transition_allowed(
            "received", "parsed"
        ));
        assert!(edi_tender_lifecycle_transition_allowed(
            "parsed",
            "pending_review"
        ));
        assert!(edi_tender_lifecycle_transition_allowed(
            "pending_review",
            "accepted"
        ));
        assert!(edi_tender_lifecycle_transition_allowed(
            "pending_review",
            "rejected"
        ));
        assert!(edi_tender_lifecycle_transition_allowed(
            "accepted",
            "response_sent"
        ));
        assert!(edi_tender_lifecycle_transition_allowed(
            "response_sent",
            "acknowledged"
        ));
        assert!(edi_tender_lifecycle_transition_allowed(
            "response_failed",
            "response_sent"
        ));
        assert!(edi_tender_lifecycle_transition_allowed("updated", "closed"));

        assert!(!edi_tender_lifecycle_transition_allowed(
            "accepted", "rejected"
        ));
        assert!(!edi_tender_lifecycle_transition_allowed(
            "closed", "accepted"
        ));
        assert!(!edi_tender_lifecycle_transition_allowed(
            "not_from_backend",
            "accepted"
        ));
        assert_eq!(
            edi_tender_legal_next_action_labels("pending_review"),
            vec![
                "Validate",
                "Price Review",
                "Capacity Review",
                "Accept",
                "Reject",
                "Mark Duplicate",
                "Close"
            ]
        );
    }

    #[test]
    fn edi_tender_lifecycle_gates_accept_reject_and_action_rows() {
        let eligible = EdiTenderRow {
            status: "Pending Review".to_string(),
            response_deadline: "2026-05-25 13:15".to_string(),
            ..test_edi_row()
        };
        let permissions = vec!["loads.create".to_string()];

        let accept = edi_accept_tender_action(&eligible, &permissions);
        assert!(accept.enabled);
        assert!(accept.blockers.is_empty());

        let reject = edi_reject_tender_action(&eligible, &permissions, "customer_declined", None);
        assert!(reject.enabled);
        assert!(reject.blockers.is_empty());

        let accepted = EdiTenderRow {
            status: "Accepted".to_string(),
            response_deadline: "2026-05-25 13:15".to_string(),
            ..test_edi_row()
        };
        let blocked_accept = edi_accept_tender_action(&accepted, &permissions);
        assert_eq!(blocked_accept.blockers, vec!["lifecycle"]);
        let blocked_reject =
            edi_reject_tender_action(&accepted, &permissions, "customer_declined", None);
        assert_eq!(blocked_reject.blockers, vec!["lifecycle"]);

        let unknown = EdiTenderRow {
            status: "Backend Surprise".to_string(),
            response_deadline: "2026-05-25 13:15".to_string(),
            ..test_edi_row()
        };
        let unknown_accept = edi_accept_tender_action(&unknown, &permissions);
        assert_eq!(unknown_accept.blockers, vec!["lifecycle"]);
        assert_eq!(
            edi_tender_legal_next_action_labels(&unknown.status),
            Vec::<&'static str>::new()
        );

        let rows = edi_tender_action_rows(&accepted, &permissions);
        assert!(!rows
            .iter()
            .any(|row| row.label == "Accept" && row.action.is_some()));
        assert!(!rows
            .iter()
            .any(|row| row.label == "Reject" && row.action.is_some()));
        assert!(rows
            .iter()
            .any(|row| row.label == "Lifecycle Next" && row.value == "Respond, Close"));
    }

    #[test]
    fn edi_reject_tender_action_requires_reason_permission_and_eligibility_contract() {
        let eligible = EdiTenderRow {
            tender_id: "T-901".to_string(),
            status: "Pending Review".to_string(),
            response_deadline: "2026-05-25 13:15".to_string(),
            related_load: "-".to_string(),
            ..test_edi_row()
        };

        let action = edi_reject_tender_action(
            &eligible,
            &["loads.create".to_string()],
            "customer_declined",
            Some("Partner asked to decline TOKEN=abc\nsecond line"),
        );

        assert_eq!(action.label, "Reject");
        assert_eq!(action.state, "Enabled");
        assert!(action.enabled);
        assert_eq!(action.route, "/api/loadboard/loads/tenders/T-901/reject");
        assert_eq!(action.method, "POST");
        assert_eq!(
            action.route_contract,
            "POST /api/loadboard/loads/tenders/:tender_id/reject"
        );
        assert_eq!(action.csrf_header, "x-sabertms-csrf: loads.v1");
        assert_eq!(action.idempotency_header, "idempotency-key");
        assert_eq!(
            action.idempotency_key,
            "edi-tender:T-901:reject:customer-declined:2026-05-25-13-15"
        );
        assert_eq!(action.reason_code, "customer_declined");
        assert_eq!(
            action.safe_notes,
            "Partner asked to decline [redacted]=abc second line"
        );
        assert_eq!(action.audit_attempt, "customer_tender_reject_attempt");
        assert_eq!(action.audit_success, "customer_tender_rejected");
        assert_eq!(action.audit_failure, "customer_tender_reject_failed");
        assert!(action.blockers.is_empty());

        assert_eq!(
            edi_normalize_reject_reason_code("Unsupported Requirements"),
            Some("unsupported_requirements".to_string())
        );
        assert_eq!(edi_normalize_reject_reason_code("drop table tenders"), None);

        let auto_reject = EdiTenderRow {
            auto_reject_rule_route: "/api/loadboard/loads/tenders/auto-reject-rules".to_string(),
            auto_reject_execution_route: "/api/loadboard/loads/tenders/T-901/auto-reject"
                .to_string(),
            auto_reject_execution_state: "Eligible".to_string(),
            auto_reject_audit_state: "Recorded".to_string(),
            auto_reject_reason_code: "unsupported_requirements".to_string(),
            auto_reject_rules: vec![
                EdiTenderAutoRejectRule {
                    category: "Requirements".to_string(),
                    state: "Blocked".to_string(),
                    detail: "Unsupported hazmat requirement".to_string(),
                    blocking: true,
                },
                EdiTenderAutoRejectRule {
                    category: "Lane".to_string(),
                    state: "Passed".to_string(),
                    detail: "Lane rule evaluated".to_string(),
                    blocking: false,
                },
            ],
            ..eligible.clone()
        };
        let auto_reject_action = edi_reject_tender_action(
            &auto_reject,
            &["loads.create".to_string()],
            &auto_reject.auto_reject_reason_code,
            None,
        );
        assert!(auto_reject_action.enabled);
        let auto_reject_rows = edi_auto_reject_rule_rows(
            &auto_reject,
            &["loads.auto_reject_rules".to_string()],
            &auto_reject_action,
        );
        let rendered = auto_reject_rows
            .iter()
            .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
            .collect::<Vec<_>>();
        assert!(rendered.contains(&("Auto Reject", "Eligible", None)));
        assert!(rendered.contains(&(
            "Reject Rules Route",
            "Open",
            Some("/api/loadboard/loads/tenders/auto-reject-rules")
        )));
        assert!(rendered.contains(&(
            "Reject Execute Route",
            "Open",
            Some("/api/loadboard/loads/tenders/T-901/auto-reject")
        )));
        assert!(rendered.contains(&("Auto Reject Reason", "unsupported_requirements", None)));
        assert!(rendered.contains(&("Auto Reject Audit", "Recorded", None)));
        assert!(rendered.contains(&("Auto Reject Guard", "Requirements", None)));
        assert!(rendered.contains(&(
            "Requirements",
            "Blocked / blocking / Unsupported hazmat requirement",
            None
        )));
        assert!(rendered.contains(&("Lane", "Passed / advisory / Lane rule evaluated", None)));

        let unsafe_reason = EdiTenderRow {
            auto_reject_reason_code: "manual free text".to_string(),
            ..auto_reject.clone()
        };
        let unsafe_action = edi_reject_tender_action(
            &unsafe_reason,
            &["loads.create".to_string()],
            &unsafe_reason.auto_reject_reason_code,
            None,
        );
        let unsafe_rows = edi_auto_reject_rule_rows(
            &unsafe_reason,
            &["loads.auto_reject_rules".to_string()],
            &unsafe_action,
        );
        assert!(unsafe_rows
            .iter()
            .any(|row| row.label == "Auto Reject Guard" && row.value.contains("reason")));

        let missing_reason =
            edi_reject_tender_action(&eligible, &["loads.create".to_string()], "", None);
        assert!(!missing_reason.enabled);
        assert_eq!(missing_reason.state, "Blocked");
        assert_eq!(missing_reason.blockers, vec!["reason"]);

        let restricted = edi_reject_tender_action(
            &eligible,
            &["loads.read".to_string()],
            "customer_declined",
            None,
        );
        assert!(!restricted.enabled);
        assert_eq!(restricted.state, "Restricted");
        assert_eq!(restricted.blockers, vec!["permission"]);

        let blocked = EdiTenderRow {
            status: "Accepted".to_string(),
            response_deadline: "Expired".to_string(),
            related_load: "LD-901".to_string(),
            ..eligible.clone()
        };
        let blocked_action = edi_reject_tender_action(
            &blocked,
            &["loads.create".to_string()],
            "customer_declined",
            None,
        );
        assert!(!blocked_action.enabled);
        assert_eq!(blocked_action.state, "Blocked");
        assert_eq!(
            blocked_action.blockers,
            vec!["deadline", "lifecycle", "related_load"]
        );

        let rows = edi_tender_action_rows(&blocked, &["loads.create".to_string()]);
        assert!(!rows
            .iter()
            .any(|row| row.label == "Reject" && row.action.is_some()));
        assert!(rows.iter().any(|row| row.label == "Reject Reason"));
        assert!(rows.iter().any(|row| row.label == "Reject Audit"));
    }

    #[test]
    fn edi_lane_and_customer_rules_render_routes_conflicts_and_audit_contract() {
        let row = EdiTenderRow {
            tender_id: "T-910".to_string(),
            customer: "Acme Foods".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Atlanta, GA".to_string(),
            mode: "Truckload".to_string(),
            equipment: "Dry Van".to_string(),
            handling_rule_route: "/api/loadboard/loads/tenders/handling-rules".to_string(),
            handling_rule_conflict_route: "/api/loadboard/loads/tenders/handling-rules/conflicts"
                .to_string(),
            handling_rule_conflict_state: "Conflict".to_string(),
            handling_rule_audit_state: "Recorded".to_string(),
            handling_rules: vec![
                EdiTenderHandlingRule {
                    scope: "Customer".to_string(),
                    category: "Pricing".to_string(),
                    state: "Passed".to_string(),
                    detail: "Customer requires pricing desk review under 12 percent margin"
                        .to_string(),
                    action: "pricing_review".to_string(),
                    blocking: false,
                },
                EdiTenderHandlingRule {
                    scope: "Lane".to_string(),
                    category: "Capacity".to_string(),
                    state: "Blocked".to_string(),
                    detail: "Dallas to Atlanta requires carrier confirmation".to_string(),
                    action: "capacity_review".to_string(),
                    blocking: true,
                },
                EdiTenderHandlingRule {
                    scope: "Customer".to_string(),
                    category: "Response Channel".to_string(),
                    state: "Passed".to_string(),
                    detail: "Respond through partner API".to_string(),
                    action: "partner_api_response".to_string(),
                    blocking: false,
                },
            ],
            ..test_edi_row()
        };

        let rows = edi_lane_customer_rule_rows(&row, &["loads.tender_rules".to_string()]);
        let rendered = rows
            .iter()
            .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
            .collect::<Vec<_>>();

        assert!(rendered.contains(&("Handling Rules", "Conflict", None)));
        assert!(rendered.contains(&(
            "Rules Route",
            "Open",
            Some("/api/loadboard/loads/tenders/handling-rules")
        )));
        assert!(rendered.contains(&(
            "Conflict Route",
            "Open",
            Some("/api/loadboard/loads/tenders/handling-rules/conflicts")
        )));
        assert!(rendered.contains(&("Rule Audit", "Recorded", None)));
        assert!(rendered.contains(&("Rule Guard", "Capacity", None)));
        assert!(rendered.contains(&(
            "Customer Pricing",
            "Passed / advisory / pricing_review / Customer requires pricing desk review under 12 percent margin",
            None
        )));
        assert!(rendered.contains(&(
            "Lane Capacity",
            "Blocked / blocking / capacity_review / Dallas to Atlanta requires carrier confirmation",
            None
        )));
        assert!(rendered.contains(&(
            "Customer Response Channel",
            "Passed / advisory / partner_api_response / Respond through partner API",
            None
        )));

        let restricted = edi_lane_customer_rule_rows(&row, &[]);
        assert!(restricted
            .iter()
            .any(|row| row.label == "Rules Route" && row.value == "Restricted"));

        let action_rows = edi_tender_action_rows(&row, &["loads.tender_rules".to_string()]);
        assert!(action_rows
            .iter()
            .any(|row| row.label == "Handling Rules" && row.value == "Conflict"));
        assert!(action_rows
            .iter()
            .any(|row| row.label == "Rule Guard" && row.value == "Capacity"));
    }

    #[test]
    fn edi_response_sla_tracks_deadline_boundaries_and_alerts() {
        let now = DateTime::parse_from_rfc3339("2026-05-25T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc);

        assert_eq!(
            time_remaining_label_at("2026-05-25T11:59:00Z", now),
            "Expired"
        );
        assert_eq!(time_remaining_label_at("2026-05-25T12:00:00Z", now), "0m");
        assert_eq!(time_remaining_label_at("2026-05-25T12:59:00Z", now), "59m");
        assert_eq!(time_remaining_label_at("2026-05-25T13:00:00Z", now), "1h");
        assert_eq!(time_remaining_label_at("2026-05-26T12:00:00Z", now), "1d");

        assert_eq!(
            edi_response_sla_state_at("2026-05-25T11:59:00Z", now),
            "Expired"
        );
        assert_eq!(
            edi_response_sla_state_at("2026-05-25T12:30:00Z", now),
            "Expiring Soon"
        );
        assert_eq!(
            edi_response_sla_state_at("2026-05-25T14:01:00Z", now),
            "Open"
        );
        assert_eq!(edi_response_sla_state_at("not-a-date", now), "Missing");
        assert!(edi_response_sla_alert_required(
            "Expiring Soon",
            "High",
            true
        ));
        assert!(edi_response_sla_alert_required("Expired", "Normal", false));
        assert!(!edi_response_sla_alert_required("Open", "High", true));

        let row = EdiTenderRow {
            response_deadline: "2026-05-25 12:30".to_string(),
            time_remaining: "30m".to_string(),
            response_sla_state: "Expiring Soon".to_string(),
            response_sla_alert_route: "/api/loadboard/loads/tenders/T-920/response-sla/alerts"
                .to_string(),
            response_sla_priority: "High".to_string(),
            response_sla_customer_critical: true,
            response_sla_audit_state: "Recorded".to_string(),
            response_sla_alerts: vec![EdiTenderResponseSlaAlert {
                kind: "Deadline".to_string(),
                state: "Active".to_string(),
                priority: "High".to_string(),
                detail: "Customer-critical tender expires inside thirty minutes".to_string(),
                route: "/api/loadboard/loads/tenders/T-920/response-sla/alerts/alert-1".to_string(),
            }],
            ..test_edi_row()
        };

        let rows = edi_response_sla_rows(&row, &["loads.read".to_string()]);
        let rendered = rows
            .iter()
            .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
            .collect::<Vec<_>>();
        assert!(rendered.contains(&("SLA State", "Expiring Soon", None)));
        assert!(rendered.contains(&("Time Left", "30m", None)));
        assert!(rendered.contains(&("Priority", "High", None)));
        assert!(rendered.contains(&("Customer Critical", "Yes", None)));
        assert!(rendered.contains(&(
            "Alert Route",
            "Open",
            Some("/api/loadboard/loads/tenders/T-920/response-sla/alerts")
        )));
        assert!(rendered.contains(&("SLA Audit", "Recorded", None)));
        assert!(rendered.contains(&(
            "Deadline",
            "Active / High / Customer-critical tender expires inside thirty minutes",
            Some("/api/loadboard/loads/tenders/T-920/response-sla/alerts/alert-1")
        )));

        let restricted = edi_response_sla_rows(&row, &[]);
        assert!(restricted
            .iter()
            .any(|row| row.label == "Alert Route" && row.value == "Restricted"));
        assert_eq!(
            edi_tender_severity_class(&row),
            "edi-severity-expiring-soon"
        );

        let expired = EdiTenderRow {
            response_sla_state: "Expired".to_string(),
            time_remaining: "0m".to_string(),
            ..row
        };
        assert_eq!(edi_tender_severity_class(&expired), "edi-severity-expired");
    }

    #[test]
    fn edi_business_hours_deadline_logic_respects_calendars_timezones_and_after_hours() {
        let calendar = EdiTenderBusinessDeadlineCalendar {
            timezone: "America/Chicago".to_string(),
            business_start_hour: 8,
            business_end_hour: 17,
            weekend_days: vec![6, 7],
            holidays: vec!["2026-05-25".to_string()],
            after_hours_rule: "next_business_open".to_string(),
        };

        assert_eq!(
            edi_business_deadline_at("2026-05-22T16:30:00-05:00", 120, &calendar),
            Some("2026-05-26 09:30 America/Chicago".to_string())
        );
        assert_eq!(
            edi_business_deadline_at("2026-05-23T10:00:00-05:00", 60, &calendar),
            Some("2026-05-26 09:00 America/Chicago".to_string())
        );
        assert_eq!(
            edi_business_deadline_at("2026-05-26T07:15:00-05:00", 45, &calendar),
            Some("2026-05-26 08:45 America/Chicago".to_string())
        );
        assert_eq!(edi_business_deadline_at("not-a-date", 45, &calendar), None);

        let row = EdiTenderRow {
            response_deadline: "2026-05-26 09:30".to_string(),
            response_deadline_source: "Customer Calendar".to_string(),
            response_deadline_timezone: "America/Chicago".to_string(),
            response_deadline_business_window: "Mon-Fri 08:00-17:00".to_string(),
            response_deadline_after_hours_rule: "Next Business Open".to_string(),
            response_deadline_calendar_state: "Holiday Skipped".to_string(),
            response_deadline_holiday_name: "Memorial Day observed".to_string(),
            ..test_edi_row()
        };

        let rows = edi_response_sla_rows(&row, &["loads.read".to_string()]);
        let rendered = rows
            .iter()
            .map(|row| (row.label.as_str(), row.value.as_str()))
            .collect::<Vec<_>>();
        assert!(rendered.contains(&("Deadline Source", "Customer Calendar")));
        assert!(rendered.contains(&("Deadline TZ", "America/Chicago")));
        assert!(rendered.contains(&("Business Window", "Mon-Fri 08:00-17:00")));
        assert!(rendered.contains(&("After Hours", "Next Business Open")));
        assert!(rendered.contains(&("Calendar State", "Holiday Skipped")));
        assert!(rendered.contains(&("Holiday", "Memorial Day observed")));
    }

    #[test]
    fn edi_request_change_action_requires_partner_support_route_and_permitted_fields() {
        let eligible = EdiTenderRow {
            tender_id: "T-902".to_string(),
            status: "Pending Review".to_string(),
            response_deadline: "2026-05-25 13:30".to_string(),
            request_change_supported: true,
            request_change_route: "/api/loadboard/loads/tenders/T-902/request-change".to_string(),
            request_change_fields: vec!["rate".to_string(), "pickup_at".to_string()],
            request_change_ack_state: "Pending partner acknowledgment".to_string(),
            ..test_edi_row()
        };

        let action = edi_request_change_tender_action(
            &eligible,
            &["loads.create".to_string()],
            &["rate".to_string()],
            Some("Counter TOKEN=abc"),
        );

        assert_eq!(action.label, "Request Change");
        assert_eq!(action.state, "Enabled");
        assert!(action.enabled);
        assert_eq!(
            action.route,
            "/api/loadboard/loads/tenders/T-902/request-change"
        );
        assert_eq!(action.method, "POST");
        assert_eq!(action.csrf_header, "x-sabertms-csrf: loads.v1");
        assert_eq!(action.idempotency_header, "idempotency-key");
        assert_eq!(
            action.idempotency_key,
            "edi-tender:T-902:request-change:rate:2026-05-25-13-30"
        );
        assert_eq!(action.requested_fields, vec!["rate"]);
        assert_eq!(action.safe_notes, "Counter [redacted]=abc");
        assert_eq!(action.ack_state, "Pending partner acknowledgment");
        assert_eq!(
            action.audit_attempt,
            "customer_tender_request_change_attempt"
        );
        assert_eq!(
            action.audit_success,
            "customer_tender_request_change_requested"
        );
        assert_eq!(
            action.audit_failure,
            "customer_tender_request_change_failed"
        );
        assert!(action.blockers.is_empty());

        let unsupported = EdiTenderRow {
            request_change_supported: false,
            ..eligible.clone()
        };
        let unsupported_action = edi_request_change_tender_action(
            &unsupported,
            &["loads.create".to_string()],
            &["rate".to_string()],
            None,
        );
        assert!(!unsupported_action.enabled);
        assert_eq!(unsupported_action.state, "Unavailable");
        assert_eq!(unsupported_action.blockers, vec!["partner_support"]);

        let invalid_field = edi_request_change_tender_action(
            &eligible,
            &["loads.create".to_string()],
            &["commodity".to_string()],
            None,
        );
        assert!(!invalid_field.enabled);
        assert_eq!(invalid_field.state, "Blocked");
        assert_eq!(invalid_field.blockers, vec!["fields"]);

        let rows = edi_tender_action_rows(&eligible, &["loads.create".to_string()]);
        assert!(rows.iter().any(|row| row.label == "Request Change"));
        assert!(rows.iter().any(|row| row.label == "Change Fields"));
        assert!(rows.iter().any(|row| row.label == "Change Ack"));
    }

    #[test]
    fn edi_hold_tender_action_requires_reason_owner_route_and_preserves_deadline_risk() {
        let eligible = EdiTenderRow {
            tender_id: "T-903".to_string(),
            status: "Pending Review".to_string(),
            response_deadline: "2026-05-25 13:45".to_string(),
            time_remaining: "15m".to_string(),
            owner: "ops@sabertms.com".to_string(),
            hold_route: "/api/loadboard/loads/tenders/T-903/hold".to_string(),
            hold_release_route: "/api/loadboard/loads/tenders/T-903/hold/release".to_string(),
            hold_state: "Not Held".to_string(),
            ..test_edi_row()
        };

        let action = edi_hold_tender_action(
            &eligible,
            &["loads.update".to_string()],
            "capacity_review",
            "ops@sabertms.com",
        );

        assert_eq!(action.label, "Hold");
        assert_eq!(action.state, "Enabled");
        assert!(action.enabled);
        assert_eq!(action.route, "/api/loadboard/loads/tenders/T-903/hold");
        assert_eq!(action.method, "POST");
        assert_eq!(action.csrf_header, "x-sabertms-csrf: loads.v1");
        assert_eq!(action.idempotency_header, "idempotency-key");
        assert_eq!(
            action.idempotency_key,
            "edi-tender:T-903:hold:capacity-review:ops-sabertms-com:2026-05-25-13-45"
        );
        assert_eq!(action.reason, "capacity_review");
        assert_eq!(action.owner, "ops@sabertms.com");
        assert_eq!(action.deadline_risk, "Visible: 15m");
        assert_eq!(
            action.release_route,
            "/api/loadboard/loads/tenders/T-903/hold/release"
        );
        assert_eq!(action.audit_attempt, "customer_tender_hold_attempt");
        assert_eq!(action.audit_success, "customer_tender_held");
        assert_eq!(action.audit_release, "customer_tender_hold_released");
        assert!(action.blockers.is_empty());

        let missing_reason = edi_hold_tender_action(
            &eligible,
            &["loads.update".to_string()],
            "",
            "ops@sabertms.com",
        );
        assert!(!missing_reason.enabled);
        assert_eq!(missing_reason.state, "Blocked");
        assert_eq!(missing_reason.blockers, vec!["reason"]);

        let missing_owner = edi_hold_tender_action(
            &eligible,
            &["loads.update".to_string()],
            "capacity_review",
            "",
        );
        assert!(!missing_owner.enabled);
        assert_eq!(missing_owner.blockers, vec!["owner"]);

        let no_route = EdiTenderRow {
            hold_route: "-".to_string(),
            ..eligible.clone()
        };
        let no_route_action = edi_hold_tender_action(
            &no_route,
            &["loads.update".to_string()],
            "capacity_review",
            "ops@sabertms.com",
        );
        assert!(!no_route_action.enabled);
        assert_eq!(no_route_action.state, "Unavailable");
        assert_eq!(no_route_action.blockers, vec!["route"]);

        let rows = edi_tender_action_rows(&eligible, &["loads.update".to_string()]);
        assert!(rows.iter().any(|row| row.label == "Hold"));
        assert!(rows.iter().any(|row| row.label == "Hold Owner"));
        assert!(rows.iter().any(|row| row.label == "Hold Deadline"));
        assert!(rows.iter().any(|row| row.label == "Hold Release"));
    }

    #[test]
    fn edi_owner_assignment_action_requires_owner_route_tracks_metadata_and_audit() {
        let eligible = EdiTenderRow {
            tender_id: "T-904".to_string(),
            status: "Pending Review".to_string(),
            owner: "ops@sabertms.com".to_string(),
            assign_owner_route: "/api/loadboard/loads/tenders/T-904/owner".to_string(),
            owner_assignment_actor: "supervisor@sabertms.com".to_string(),
            owner_assignment_at: "2026-05-25 12:50".to_string(),
            owner_assignment_reason: "deadline_risk".to_string(),
            owner_notification_state: "Queued".to_string(),
            ..test_edi_row()
        };

        let action = edi_assign_owner_action(
            &eligible,
            &["loads.update".to_string()],
            "pricing@sabertms.com",
            Some("deadline_risk"),
        );

        assert_eq!(action.label, "Assign Owner");
        assert_eq!(action.state, "Enabled");
        assert!(action.enabled);
        assert_eq!(action.route, "/api/loadboard/loads/tenders/T-904/owner");
        assert_eq!(action.method, "POST");
        assert_eq!(action.csrf_header, "x-sabertms-csrf: loads.v1");
        assert_eq!(action.idempotency_header, "idempotency-key");
        assert_eq!(
            action.idempotency_key,
            "edi-tender:T-904:assign-owner:pricing-sabertms-com:deadline-risk"
        );
        assert_eq!(action.current_owner, "ops@sabertms.com");
        assert_eq!(action.next_owner, "pricing@sabertms.com");
        assert_eq!(action.reason, "deadline_risk");
        assert_eq!(action.actor, "supervisor@sabertms.com");
        assert_eq!(action.assigned_at, "2026-05-25 12:50");
        assert_eq!(action.notification_state, "Queued");
        assert_eq!(action.audit_attempt, "customer_tender_owner_assign_attempt");
        assert_eq!(action.audit_success, "customer_tender_owner_assigned");
        assert_eq!(action.audit_failure, "customer_tender_owner_assign_failed");
        assert!(action.blockers.is_empty());

        let missing_owner =
            edi_assign_owner_action(&eligible, &["loads.update".to_string()], "", None);
        assert!(!missing_owner.enabled);
        assert_eq!(missing_owner.state, "Blocked");
        assert_eq!(missing_owner.blockers, vec!["owner"]);

        let no_route = EdiTenderRow {
            assign_owner_route: "-".to_string(),
            ..eligible.clone()
        };
        let no_route_action = edi_assign_owner_action(
            &no_route,
            &["loads.update".to_string()],
            "pricing@sabertms.com",
            None,
        );
        assert!(!no_route_action.enabled);
        assert_eq!(no_route_action.state, "Unavailable");
        assert_eq!(no_route_action.blockers, vec!["route"]);

        let rows = edi_tender_action_rows(&eligible, &["loads.update".to_string()]);
        assert!(rows.iter().any(|row| row.label == "Assign Owner"));
        assert!(rows.iter().any(|row| row.label == "Assignment Actor"));
        assert!(rows.iter().any(|row| row.label == "Assignment Reason"));
        assert!(rows.iter().any(|row| row.label == "Owner Notify"));
    }

    #[test]
    fn edi_pricing_review_action_uses_backend_route_queue_and_preserves_accept_blocker() {
        let eligible = EdiTenderRow {
            tender_id: "T-905".to_string(),
            status: "Pending Review".to_string(),
            pricing: "Pricing Required".to_string(),
            pricing_review_route: "/api/loadboard/loads/tenders/T-905/pricing-review".to_string(),
            pricing_review_queue: "pricing-desk".to_string(),
            pricing_review_outcome: "Pending".to_string(),
            pricing_notification_state: "Configured".to_string(),
            pricing_audit_state: "Recorded".to_string(),
            pricing_rules: vec![
                EdiTenderPricingRule {
                    category: "Customer".to_string(),
                    state: "Passed".to_string(),
                    detail: "Customer pricing profile matched".to_string(),
                    blocking: false,
                },
                EdiTenderPricingRule {
                    category: "Lane".to_string(),
                    state: "Review".to_string(),
                    detail: "No active Dallas to Atlanta contract rate".to_string(),
                    blocking: true,
                },
                EdiTenderPricingRule {
                    category: "Margin".to_string(),
                    state: "Blocked".to_string(),
                    detail: "Margin below customer threshold".to_string(),
                    blocking: true,
                },
            ],
            ..test_edi_row()
        };

        let action = edi_pricing_review_action(
            &eligible,
            &["loads.update".to_string()],
            Some("rate_validation"),
        );

        assert_eq!(action.label, "Pricing Review");
        assert_eq!(action.state, "Enabled");
        assert!(action.enabled);
        assert_eq!(
            action.route,
            "/api/loadboard/loads/tenders/T-905/pricing-review"
        );
        assert_eq!(action.method, "POST");
        assert_eq!(action.csrf_header, "x-sabertms-csrf: loads.v1");
        assert_eq!(action.idempotency_header, "idempotency-key");
        assert_eq!(
            action.idempotency_key,
            "edi-tender:T-905:pricing-review:pricing-required:pricing-desk:rate-validation"
        );
        assert_eq!(action.queue, "pricing-desk");
        assert_eq!(action.reason, "rate_validation");
        assert_eq!(action.outcome, "Pending");
        assert_eq!(action.notification_state, "Configured");
        assert_eq!(action.accept_eligibility, "Blocked: pricing");
        assert_eq!(
            action.audit_attempt,
            "customer_tender_pricing_review_attempt"
        );
        assert_eq!(
            action.audit_success,
            "customer_tender_pricing_review_requested"
        );
        assert_eq!(
            action.audit_resolution,
            "customer_tender_pricing_review_resolved"
        );
        assert!(action.blockers.is_empty());

        let accept = edi_accept_tender_action(&eligible, &["loads.create".to_string()]);
        assert!(!accept.enabled);
        assert!(accept.blockers.contains(&"pricing"));

        let no_route = EdiTenderRow {
            pricing_review_route: "-".to_string(),
            ..eligible.clone()
        };
        let no_route_action =
            edi_pricing_review_action(&no_route, &["loads.update".to_string()], None);
        assert!(!no_route_action.enabled);
        assert_eq!(no_route_action.state, "Unavailable");
        assert_eq!(no_route_action.blockers, vec!["route"]);

        let already_ready = EdiTenderRow {
            pricing: "Ready".to_string(),
            ..eligible.clone()
        };
        let already_ready_action =
            edi_pricing_review_action(&already_ready, &["loads.update".to_string()], None);
        assert!(!already_ready_action.enabled);
        assert_eq!(already_ready_action.state, "Blocked");
        assert_eq!(already_ready_action.blockers, vec!["pricing"]);

        let rows = edi_tender_action_rows(&eligible, &["loads.update".to_string()]);
        assert!(rows.iter().any(|row| row.label == "Pricing Review"));
        assert!(rows.iter().any(|row| row.label == "Pricing Queue"));
        assert!(rows.iter().any(|row| row.label == "Pricing Notify"));
        assert!(rows.iter().any(|row| row.label == "Pricing Accept"));

        let pricing_rows = edi_pricing_revenue_rows(
            &eligible,
            &["loads.accounting".to_string(), "loads.update".to_string()],
        );
        let rendered = pricing_rows
            .iter()
            .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
            .collect::<Vec<_>>();
        assert!(rendered.contains(&("Pricing", "Pricing Required", None)));
        assert!(rendered.contains(&(
            "Review",
            "Open",
            Some("/api/loadboard/loads/tenders/T-905/pricing-review")
        )));
        assert!(rendered.contains(&("Pricing Audit", "Recorded", None)));
        assert!(rendered.contains(&(
            "Customer",
            "Passed / advisory / Customer pricing profile matched",
            None
        )));
        assert!(rendered.contains(&(
            "Lane",
            "Review / blocking / No active Dallas to Atlanta contract rate",
            None
        )));
        assert!(rendered.contains(&(
            "Margin",
            "Blocked / blocking / Margin below customer threshold",
            None
        )));

        let needs_pricing = edi_apply_saved_view(&[eligible.clone()], "needs_pricing");
        assert_eq!(needs_pricing.len(), 1);

        let task_action = edi_tender_task_creation_action(&eligible, &["tasks.create".to_string()]);
        assert_eq!(task_action.condition, "pricing_required");
        assert!(task_action.enabled);
    }

    #[test]
    fn edi_capacity_review_action_uses_backend_route_queue_and_preserves_accept_blocker() {
        let eligible = EdiTenderRow {
            tender_id: "T-906".to_string(),
            status: "Pending Review".to_string(),
            capacity: "Capacity Required".to_string(),
            capacity_review_route: "/api/loadboard/loads/tenders/T-906/capacity-review".to_string(),
            capacity_review_queue: "capacity-desk".to_string(),
            capacity_review_outcome: "Pending".to_string(),
            capacity_notification_state: "Configured".to_string(),
            capacity_blocker_task_route: "/tasks?source=edi_tender&tender=T-906".to_string(),
            capacity_audit_state: "Recorded".to_string(),
            capacity_rules: vec![
                EdiTenderCapacityRule {
                    category: "Lane".to_string(),
                    state: "Review".to_string(),
                    detail: "Dallas to Atlanta capacity is tight".to_string(),
                    blocking: true,
                },
                EdiTenderCapacityRule {
                    category: "Equipment".to_string(),
                    state: "Passed".to_string(),
                    detail: "Dry van equipment available".to_string(),
                    blocking: false,
                },
                EdiTenderCapacityRule {
                    category: "Market".to_string(),
                    state: "Blocked".to_string(),
                    detail: "Spot market coverage below internal threshold".to_string(),
                    blocking: true,
                },
            ],
            ..test_edi_row()
        };

        let action = edi_capacity_review_action(
            &eligible,
            &["loads.update".to_string()],
            Some("coverage_validation"),
        );

        assert_eq!(action.label, "Capacity Review");
        assert_eq!(action.state, "Enabled");
        assert!(action.enabled);
        assert_eq!(
            action.route,
            "/api/loadboard/loads/tenders/T-906/capacity-review"
        );
        assert_eq!(action.method, "POST");
        assert_eq!(action.csrf_header, "x-sabertms-csrf: loads.v1");
        assert_eq!(action.idempotency_header, "idempotency-key");
        assert_eq!(
            action.idempotency_key,
            "edi-tender:T-906:capacity-review:capacity-required:capacity-desk:coverage-validation"
        );
        assert_eq!(action.queue, "capacity-desk");
        assert_eq!(action.reason, "coverage_validation");
        assert_eq!(action.outcome, "Pending");
        assert_eq!(action.notification_state, "Configured");
        assert_eq!(action.accept_eligibility, "Blocked: capacity");
        assert_eq!(
            action.audit_attempt,
            "customer_tender_capacity_review_attempt"
        );
        assert_eq!(
            action.audit_success,
            "customer_tender_capacity_review_requested"
        );
        assert_eq!(
            action.audit_resolution,
            "customer_tender_capacity_review_resolved"
        );
        assert!(action.blockers.is_empty());

        let accept = edi_accept_tender_action(&eligible, &["loads.create".to_string()]);
        assert!(!accept.enabled);
        assert!(accept.blockers.contains(&"capacity"));

        let no_route = EdiTenderRow {
            capacity_review_route: "-".to_string(),
            ..eligible.clone()
        };
        let no_route_action =
            edi_capacity_review_action(&no_route, &["loads.update".to_string()], None);
        assert!(!no_route_action.enabled);
        assert_eq!(no_route_action.state, "Unavailable");
        assert_eq!(no_route_action.blockers, vec!["route"]);

        let already_ready = EdiTenderRow {
            capacity: "Ready".to_string(),
            ..eligible.clone()
        };
        let already_ready_action =
            edi_capacity_review_action(&already_ready, &["loads.update".to_string()], None);
        assert!(!already_ready_action.enabled);
        assert_eq!(already_ready_action.state, "Blocked");
        assert_eq!(already_ready_action.blockers, vec!["capacity"]);

        let rows = edi_tender_action_rows(&eligible, &["loads.update".to_string()]);
        assert!(rows.iter().any(|row| row.label == "Capacity Review"));
        assert!(rows.iter().any(|row| row.label == "Capacity Queue"));
        assert!(rows.iter().any(|row| row.label == "Capacity Notify"));
        assert!(rows.iter().any(|row| row.label == "Capacity Accept"));

        let capacity_rows = edi_capacity_check_rows(
            &eligible,
            &["loads.read".to_string(), "loads.update".to_string()],
        );
        let rendered = capacity_rows
            .iter()
            .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
            .collect::<Vec<_>>();
        assert!(rendered.contains(&("State", "Capacity Required", None)));
        assert!(rendered.contains(&(
            "Review",
            "Open",
            Some("/api/loadboard/loads/tenders/T-906/capacity-review")
        )));
        assert!(rendered.contains(&(
            "Task",
            "Open",
            Some("/tasks?source=edi_tender&tender=T-906")
        )));
        assert!(rendered.contains(&("Capacity Audit", "Recorded", None)));
        assert!(rendered.contains(&(
            "Lane",
            "Review / blocking / Dallas to Atlanta capacity is tight",
            None
        )));
        assert!(rendered.contains(&(
            "Equipment",
            "Passed / advisory / Dry van equipment available",
            None
        )));
        assert!(rendered.contains(&(
            "Market",
            "Blocked / blocking / Spot market coverage below internal threshold",
            None
        )));

        let needs_capacity = edi_apply_saved_view(&[eligible.clone()], "needs_capacity");
        assert_eq!(needs_capacity.len(), 1);

        let task_action = edi_tender_task_creation_action(&eligible, &["tasks.create".to_string()]);
        assert_eq!(task_action.condition, "capacity_required");
        assert!(task_action.enabled);
    }

    #[test]
    fn edi_create_load_from_tender_action_requires_acceptance_mapping_route_and_idempotency() {
        let eligible = EdiTenderRow {
            tender_id: "T-907".to_string(),
            customer: "Saber Foods".to_string(),
            partner: "STLoads EDI".to_string(),
            status: "Accepted".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Atlanta, GA".to_string(),
            pickup: "2026-05-25 14:00".to_string(),
            delivery: "2026-05-26 09:30".to_string(),
            equipment: "Dry Van".to_string(),
            commodity: "Frozen meals".to_string(),
            reference_text: "PO-11 BOL-22".to_string(),
            rate: "2450.00".to_string(),
            special_instructions: "Maintain seal".to_string(),
            related_load: "-".to_string(),
            load_creation_route: "/api/loadboard/loads/tenders/T-907/create-load".to_string(),
            load_creation_state: "Ready".to_string(),
            load_creation_mapping_state: "Complete".to_string(),
            load_creation_audit_state: "Pending".to_string(),
            ..test_edi_row()
        };

        let action = edi_create_load_from_tender_action(
            &eligible,
            &["loads.create".to_string(), "loads.accounting".to_string()],
        );

        assert_eq!(action.label, "Create Load");
        assert_eq!(action.state, "Enabled");
        assert!(action.enabled);
        assert_eq!(
            action.route,
            "/api/loadboard/loads/tenders/T-907/create-load"
        );
        assert_eq!(action.method, "POST");
        assert_eq!(action.csrf_header, "x-sabertms-csrf: loads.v1");
        assert_eq!(action.idempotency_header, "idempotency-key");
        assert_eq!(
            action.idempotency_key,
            "edi-tender:T-907:create-load:accepted:dallas-tx:atlanta-ga:po-11-bol-22"
        );
        assert_eq!(action.mapping_state, "Complete");
        assert_eq!(action.audit_state, "Pending");
        assert!(action.mapping_summary.contains("Saber Foods"));
        assert!(action.mapping_summary.contains("Dallas, TX -> Atlanta, GA"));
        assert!(action.mapping_summary.contains("Dry Van"));
        assert!(action.mapping_summary.contains("PO-11 BOL-22"));
        assert_eq!(action.audit_attempt, "customer_tender_load_create_attempt");
        assert_eq!(action.audit_success, "customer_tender_load_created");
        assert_eq!(action.audit_failure, "customer_tender_load_create_failed");
        assert!(action.blockers.is_empty());

        let duplicate = EdiTenderRow {
            related_load: "LD-907".to_string(),
            ..eligible.clone()
        };
        let duplicate_action = edi_create_load_from_tender_action(
            &duplicate,
            &["loads.create".to_string(), "loads.accounting".to_string()],
        );
        assert!(!duplicate_action.enabled);
        assert_eq!(duplicate_action.state, "Blocked");
        assert_eq!(duplicate_action.blockers, vec!["related_load"]);

        let no_route = EdiTenderRow {
            load_creation_route: "-".to_string(),
            ..eligible.clone()
        };
        let no_route_action =
            edi_create_load_from_tender_action(&no_route, &["loads.create".to_string()]);
        assert!(!no_route_action.enabled);
        assert_eq!(no_route_action.state, "Unavailable");
        assert_eq!(no_route_action.blockers, vec!["route"]);

        let not_accepted = EdiTenderRow {
            status: "Pending Review".to_string(),
            ..eligible.clone()
        };
        let not_accepted_action =
            edi_create_load_from_tender_action(&not_accepted, &["loads.create".to_string()]);
        assert!(!not_accepted_action.enabled);
        assert_eq!(not_accepted_action.blockers, vec!["status"]);

        let rows = edi_tender_action_rows(&eligible, &["loads.create".to_string()]);
        assert!(rows.iter().any(|row| row.label == "Create Load"));
        assert!(rows.iter().any(|row| row.label == "Load Mapping"));
        assert!(rows.iter().any(|row| row.label == "Load Idempotency"));
        assert!(rows.iter().any(|row| row.label == "Load Audit"));
    }

    #[test]
    fn edi_load_creation_rollback_rows_show_guards_route_outcome_and_audit() {
        let row = EdiTenderRow {
            tender_id: "T-981".to_string(),
            status: "Accepted".to_string(),
            related_load: "-".to_string(),
            load_creation_state: "Partial Failure".to_string(),
            load_rollback_state: "Required".to_string(),
            load_rollback_route: "/api/loadboard/loads/tenders/T-981/load-rollback".to_string(),
            load_rollback_reason: "Partial load insert timeout TOKEN=abc".to_string(),
            load_rollback_outcome: "Pending Operator Review".to_string(),
            load_rollback_audit_state: "Recorded".to_string(),
            load_rollback_orphan_guard: "Blocked".to_string(),
            load_rollback_duplicate_guard: "Blocked".to_string(),
            load_rollback_acceptance_guard: "Blocked".to_string(),
            ..test_edi_row()
        };

        let rows = edi_load_creation_rollback_rows(&row, &["loads.update".to_string()]);

        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("Rollback State", "Required", None),
                (
                    "Rollback Reason",
                    "Partial load insert timeout [redacted]=abc",
                    None
                ),
                ("Rollback Outcome", "Pending Operator Review", None),
                ("Orphan Guard", "Blocked", None),
                ("Duplicate Guard", "Blocked", None),
                ("Accepted Load Guard", "Blocked", None),
                (
                    "Rollback Route",
                    "Open",
                    Some("/api/loadboard/loads/tenders/T-981/load-rollback")
                ),
                ("Rollback Audit", "Recorded", None),
            ]
        );

        let restricted_rows = edi_load_creation_rollback_rows(&row, &["loads.read".to_string()]);
        assert!(restricted_rows
            .iter()
            .any(|row| row.label == "Rollback Route" && row.value == "Restricted"));

        let related_rows = edi_related_load_rows(&row, &["loads.update".to_string()]);
        assert!(related_rows
            .iter()
            .any(|row| row.label == "Rollback State" && row.value == "Required"));
    }

    #[test]
    fn edi_link_existing_load_action_requires_route_candidate_status_and_idempotency() {
        let eligible = EdiTenderRow {
            tender_id: "T-908".to_string(),
            customer: "Saber Foods".to_string(),
            status: "Accepted".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Atlanta, GA".to_string(),
            reference_text: "PO-11 BOL-22".to_string(),
            related_load: "-".to_string(),
            link_existing_load_route: "/api/loadboard/loads/tenders/T-908/link-load".to_string(),
            link_existing_load_candidate: "LD-7788".to_string(),
            link_existing_load_state: "Compatible".to_string(),
            link_existing_load_audit_state: "Pending".to_string(),
            ..test_edi_row()
        };

        let action = edi_link_existing_load_action(&eligible, &["loads.update".to_string()]);

        assert_eq!(action.label, "Link Load");
        assert_eq!(action.state, "Enabled");
        assert!(action.enabled);
        assert_eq!(action.route, "/api/loadboard/loads/tenders/T-908/link-load");
        assert_eq!(action.method, "POST");
        assert_eq!(action.csrf_header, "x-sabertms-csrf: loads.v1");
        assert_eq!(action.idempotency_header, "idempotency-key");
        assert_eq!(
            action.idempotency_key,
            "edi-tender:T-908:link-load:ld-7788:accepted:dallas-tx:atlanta-ga:po-11-bol-22"
        );
        assert_eq!(action.candidate_load, "LD-7788");
        assert_eq!(action.compatibility_state, "Compatible");
        assert_eq!(action.audit_state, "Pending");
        assert_eq!(action.audit_attempt, "customer_tender_load_link_attempt");
        assert_eq!(action.audit_success, "customer_tender_load_linked");
        assert_eq!(action.audit_unlink, "customer_tender_load_unlinked");
        assert!(action.blockers.is_empty());

        let duplicate = EdiTenderRow {
            related_load: "LD-9000".to_string(),
            ..eligible.clone()
        };
        let duplicate_action =
            edi_link_existing_load_action(&duplicate, &["loads.update".to_string()]);
        assert!(!duplicate_action.enabled);
        assert_eq!(duplicate_action.state, "Blocked");
        assert_eq!(duplicate_action.blockers, vec!["related_load"]);

        let missing_candidate = EdiTenderRow {
            link_existing_load_candidate: "-".to_string(),
            ..eligible.clone()
        };
        let missing_candidate_action =
            edi_link_existing_load_action(&missing_candidate, &["loads.update".to_string()]);
        assert!(!missing_candidate_action.enabled);
        assert_eq!(missing_candidate_action.blockers, vec!["candidate"]);

        let no_route = EdiTenderRow {
            link_existing_load_route: "-".to_string(),
            ..eligible.clone()
        };
        let no_route_action =
            edi_link_existing_load_action(&no_route, &["loads.update".to_string()]);
        assert!(!no_route_action.enabled);
        assert_eq!(no_route_action.state, "Unavailable");
        assert_eq!(no_route_action.blockers, vec!["route"]);

        let rows = edi_tender_action_rows(&eligible, &["loads.update".to_string()]);
        assert!(rows.iter().any(|row| row.label == "Link Load"));
        assert!(rows.iter().any(|row| row.label == "Link Candidate"));
        assert!(rows.iter().any(|row| row.label == "Link Compatibility"));
        assert!(rows.iter().any(|row| row.label == "Link Audit"));
    }

    #[test]
    fn edi_mark_duplicate_action_requires_route_permission_target_or_reason_and_audit() {
        let candidate = EdiTenderDuplicateCandidate {
            tender_id: "T-100".to_string(),
            customer: "Saber Foods".to_string(),
            partner: "STLoads EDI".to_string(),
            reference_text: "PO-11 BOL-22".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Atlanta, GA".to_string(),
            pickup: "2026-05-25 14:00".to_string(),
            delivery: "2026-05-26 09:30".to_string(),
            payload_identifier: "ISA-77".to_string(),
            status: "Accepted".to_string(),
            route: "/edi?tender=T-100".to_string(),
        };
        let eligible = EdiTenderRow {
            tender_id: "T-909".to_string(),
            customer: "Saber Foods".to_string(),
            partner: "STLoads EDI".to_string(),
            conflict: "Duplicate Conflict".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Atlanta, GA".to_string(),
            pickup: "2026-05-25 14:00".to_string(),
            delivery: "2026-05-26 09:30".to_string(),
            payload_identifier: "ISA-77".to_string(),
            reference_text: "PO-11 BOL-22".to_string(),
            duplicate_candidates: vec![candidate],
            duplicate_resolution_route: "/api/loadboard/loads/tenders/T-909/duplicates".to_string(),
            ..test_edi_row()
        };

        let action = edi_mark_duplicate_action(&eligible, &["loads.update".to_string()], None);

        assert_eq!(action.label, "Mark Duplicate");
        assert_eq!(action.state, "Enabled");
        assert!(action.enabled);
        assert_eq!(
            action.route,
            "/api/loadboard/loads/tenders/T-909/duplicates"
        );
        assert_eq!(action.method, "POST");
        assert_eq!(action.csrf_header, "x-sabertms-csrf: loads.v1");
        assert_eq!(action.idempotency_header, "idempotency-key");
        assert_eq!(
            action.idempotency_key,
            "edi-tender:T-909:mark-duplicate:t-100:duplicate-conflict"
        );
        assert_eq!(action.target_tender, "T-100");
        assert_eq!(action.reason, "target_match");
        assert_eq!(action.conflict_state, "Duplicate Conflict");
        assert!(action.history_policy.contains("Preserve"));
        assert_eq!(
            action.audit_attempt,
            "customer_tender_duplicate_mark_attempt"
        );
        assert_eq!(action.audit_success, "customer_tender_marked_duplicate");
        assert_eq!(
            action.audit_failure,
            "customer_tender_duplicate_mark_failed"
        );
        assert!(action.blockers.is_empty());

        let reason_only = EdiTenderRow {
            duplicate_candidates: Vec::new(),
            ..eligible.clone()
        };
        let reason_action = edi_mark_duplicate_action(
            &reason_only,
            &["loads.update".to_string()],
            Some("same bol"),
        );
        assert!(reason_action.enabled);
        assert_eq!(reason_action.target_tender, "-");
        assert_eq!(reason_action.reason, "same bol");

        let missing_decision =
            edi_mark_duplicate_action(&reason_only, &["loads.update".to_string()], None);
        assert!(!missing_decision.enabled);
        assert_eq!(missing_decision.blockers, vec!["target_or_reason"]);

        let no_route = EdiTenderRow {
            duplicate_resolution_route: "-".to_string(),
            ..eligible.clone()
        };
        let no_route_action =
            edi_mark_duplicate_action(&no_route, &["loads.update".to_string()], None);
        assert!(!no_route_action.enabled);
        assert_eq!(no_route_action.state, "Unavailable");
        assert_eq!(no_route_action.blockers, vec!["route"]);

        let clear = EdiTenderRow {
            conflict: "Clear".to_string(),
            ..eligible.clone()
        };
        let clear_action = edi_mark_duplicate_action(&clear, &["loads.update".to_string()], None);
        assert!(!clear_action.enabled);
        assert_eq!(clear_action.blockers, vec!["conflict"]);

        let rows = edi_tender_action_rows(&eligible, &["loads.update".to_string()]);
        assert!(rows.iter().any(|row| row.label == "Mark Duplicate"));
        assert!(rows.iter().any(|row| row.label == "Duplicate Target"));
        assert!(rows.iter().any(|row| row.label == "Duplicate History"));
        assert!(rows.iter().any(|row| row.label == "Duplicate Audit"));
    }

    #[test]
    fn edi_tender_inspector_visual_contract_is_scrollable_responsive_and_right_sided() {
        let source = include_str!("edi.rs");
        let styles = include_str!("../../styles.css");

        assert!(source.contains("edi-tender-inspector"));
        assert!(source.contains("edi_tender_inspector_sections"));
        assert!(source.contains("edi-inspector-link"));
        assert!(source.contains("edi-inspector-action"));
        assert!(source.contains("No tender selected"));
        assert!(source.contains("customer, lane, deadline, pricing, capacity, EDI response status, and available actions"));
        assert!(source.contains("aria-label=\"EDI tender inspector\""));
        assert!(styles.contains(".edi-tender-inspector"));
        assert!(styles.contains(".edi-tender-inspector-empty strong"));
        assert!(styles.contains(".edi-tender-inspector-empty p"));
        assert!(styles.contains(".edi-inspector-link"));
        assert!(styles.contains(".edi-inspector-action"));
        assert!(styles.contains("overflow-y: auto"));
        assert!(styles.contains("@media (max-width: 900px)"));
        assert!(styles.contains("@media (max-width: 760px)"));
        assert!(styles.contains("position: fixed"));
        assert!(styles.contains("height: 100vh"));
        assert!(styles.contains(".edi-tender-inspector-section"));
    }

    #[test]
    fn edi_tender_responsive_layout_keeps_dense_table_scroll_and_mobile_commands() {
        let source = include_str!("edi.rs");
        let styles = include_str!("../../styles.css");

        assert!(source.contains("class=\"edi-command-bar\""));
        assert!(source.contains("class=\"table-wrap edi-table-scroll\""));
        assert!(styles.contains(".edi-table-scroll"));
        assert!(styles.contains("overflow-x: auto"));
        assert!(styles.contains("scrollbar-gutter: stable"));
        assert!(styles.contains(".edi-tender-table"));
        assert!(styles.contains("min-width: 3305px"));
        assert!(styles.contains(".edi-tender-table th,"));
        assert!(styles.contains("height: 32px"));
        assert!(styles.contains("@media (max-width: 1120px)"));
        assert!(styles.contains("grid-template-columns: repeat(4, minmax(120px, 1fr))"));
        assert!(styles.contains("grid-template-columns: repeat(2, minmax(0, 1fr))"));
        assert!(styles.contains("grid-template-columns: repeat(3, minmax(0, 1fr))"));
    }

    #[test]
    fn edi_tender_summary_inspector_rows_include_required_timestamps_and_state() {
        let row = EdiTenderRow {
            tender_id: "T-500".to_string(),
            status: "Pending Review".to_string(),
            customer: "Saber Foods".to_string(),
            partner: "STLoads EDI".to_string(),
            response_deadline: "2026-05-25 13:00".to_string(),
            time_remaining: "2h".to_string(),
            owner: "ops@sabertms.com".to_string(),
            source: "EDI".to_string(),
            created: "2026-05-25 12:15".to_string(),
            updated: "2026-05-25 12:45".to_string(),
            related_load: "LD-500".to_string(),
            ..test_edi_row()
        };

        let rows = edi_tender_summary_rows(&row, &["loads.read".to_string()]);

        assert_eq!(
            rows,
            vec![
                ("Tender", "T-500".to_string()),
                ("Status", "Pending Review".to_string()),
                ("Customer", "Saber Foods".to_string()),
                ("Partner", "STLoads EDI".to_string()),
                ("Deadline", "2026-05-25 13:00".to_string()),
                ("Left", "2h".to_string()),
                ("Owner", "ops@sabertms.com".to_string()),
                ("Source", "EDI".to_string()),
                ("Created", "2026-05-25 12:15".to_string()),
                ("Updated", "2026-05-25 12:45".to_string()),
                ("Load", "LD-500".to_string()),
            ]
        );
        assert!(rows.iter().all(|(label, _)| label.len() <= 8));
    }

    #[test]
    fn edi_tender_summary_inspector_marks_missing_and_restricted_fields() {
        let row = EdiTenderRow {
            customer: "-".to_string(),
            partner: "-".to_string(),
            response_deadline: "-".to_string(),
            related_load: "LD-500".to_string(),
            ..test_edi_row()
        };

        let rows = edi_tender_summary_rows(&row, &[]);

        assert!(rows
            .iter()
            .any(|row| row == &("Customer", "Missing".to_string())));
        assert!(rows
            .iter()
            .any(|row| row == &("Partner", "Missing".to_string())));
        assert!(rows
            .iter()
            .any(|row| row == &("Deadline", "Missing".to_string())));
        assert!(rows
            .iter()
            .any(|row| row == &("Load", "Restricted".to_string())));
    }

    #[test]
    fn edi_customer_partner_inspector_rows_show_partner_context_when_permitted() {
        let row = EdiTenderRow {
            customer: "Saber Foods".to_string(),
            partner: "STLoads EDI".to_string(),
            partner_account: "STL-204".to_string(),
            partner_contact: "edi-ops@stloads.example".to_string(),
            communication_channel: "AS2".to_string(),
            integration_state: "Connected".to_string(),
            partner_config_route: "/edi/partners/stloads-edi".to_string(),
            ..test_edi_row()
        };

        let rows =
            edi_customer_partner_rows(&row, &["loads.read".to_string(), "loads.admin".to_string()]);

        assert_eq!(
            rows,
            vec![
                EdiInspectorRow::text("Customer", "Saber Foods"),
                EdiInspectorRow::text("Partner", "STLoads EDI"),
                EdiInspectorRow::text("Acct", "STL-204"),
                EdiInspectorRow::text("Contact", "edi-ops@stloads.example"),
                EdiInspectorRow::text("Channel", "AS2"),
                EdiInspectorRow::text("State", "Connected"),
                EdiInspectorRow::link("Config", "Open", "/edi/partners/stloads-edi"),
            ]
        );
    }

    #[test]
    fn edi_trading_partner_health_rows_show_status_failures_alerts_and_affected_tenders() {
        let row = EdiTenderRow {
            customer: "Saber Foods".to_string(),
            partner: "STLoads EDI".to_string(),
            partner_connection_state: "Degraded".to_string(),
            partner_last_inbound_at: "2026-05-27 14:10".to_string(),
            partner_last_outbound_at: "2026-05-27 14:05".to_string(),
            partner_failed_message_count: "7".to_string(),
            partner_ack_delay: "18 min".to_string(),
            partner_retry_backlog_count: "4".to_string(),
            partner_health_route:
                "/api/loadboard/loads/tenders/partners/health?customer=Saber%20Foods&partner=STLoads%20EDI"
                    .to_string(),
            partner_affected_tenders_route:
                "/edi?customer=Saber%20Foods&partner=STLoads%20EDI&exception=partner_health"
                    .to_string(),
            partner_health_alert_state: "Threshold Exceeded".to_string(),
            partner_health_alert_threshold: "5 failed messages or 15 min ack delay".to_string(),
            ..test_edi_row()
        };

        let rows = edi_trading_partner_health_rows(&row, &["loads.read".to_string()]);

        assert_eq!(
            rows.iter()
                .map(|row| (row.label.as_str(), row.value.as_str(), row.href.as_deref()))
                .collect::<Vec<_>>(),
            vec![
                ("Connection", "Degraded", None),
                ("Last Inbound", "2026-05-27 14:10", None),
                ("Last Outbound", "2026-05-27 14:05", None),
                ("Failed Msgs", "7", None),
                ("Ack Delay", "18 min", None),
                ("Retry Backlog", "4", None),
                (
                    "Partner Health",
                    "Open",
                    Some("/api/loadboard/loads/tenders/partners/health?customer=Saber%20Foods&partner=STLoads%20EDI")
                ),
                (
                    "Affected Tenders",
                    "Open",
                    Some("/edi?customer=Saber%20Foods&partner=STLoads%20EDI&exception=partner_health")
                ),
                ("Health Alert", "Threshold Exceeded", None),
                (
                    "Alert Threshold",
                    "5 failed messages or 15 min ack delay",
                    None
                ),
            ]
        );

        let restricted = edi_trading_partner_health_rows(&row, &[]);
        assert!(restricted
            .iter()
            .any(|row| row.label == "Partner Health" && row.value == "Restricted"));
        assert!(restricted
            .iter()
            .any(|row| row.label == "Affected Tenders" && row.value == "Restricted"));

        let partner_rows = edi_customer_partner_rows(&row, &["loads.read".to_string()]);
        assert!(partner_rows
            .iter()
            .any(|row| row.label == "Health Alert" && row.value == "Threshold Exceeded"));
    }

    #[test]
    fn edi_customer_partner_inspector_restricts_details_and_handles_missing_partner_records() {
        let row = EdiTenderRow {
            customer: "Saber Foods".to_string(),
            partner: "-".to_string(),
            partner_account: "-".to_string(),
            partner_contact: "-".to_string(),
            communication_channel: "-".to_string(),
            integration_state: "-".to_string(),
            partner_config_route: "-".to_string(),
            ..test_edi_row()
        };

        let restricted = edi_customer_partner_rows(&row, &[]);
        assert!(restricted
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Partner", "Restricted")));
        assert!(restricted
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Contact", "Restricted")));
        assert!(restricted
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Config", "Restricted")));

        let permitted = edi_customer_partner_rows(&row, &["loads.read".to_string()]);
        assert!(permitted
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Partner", "Missing")));
        assert!(permitted
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Acct", "Missing")));
        assert!(permitted
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Config", "Restricted")));
    }

    #[test]
    fn edi_route_stop_rows_render_multistop_details_in_sequence() {
        let row = EdiTenderRow {
            origin: "Chicago, IL".to_string(),
            destination: "Dallas, TX".to_string(),
            pickup: "2026-05-25 08:00".to_string(),
            delivery: "2026-05-26 16:00".to_string(),
            route_timezone: "America/Chicago".to_string(),
            stops: vec![
                EdiTenderStop::new(
                    1,
                    "Pickup",
                    "Chicago, IL",
                    "2026-05-25 08:00",
                    "2026-05-25 09:00",
                    "Saber Chicago DC",
                    "Appointment required",
                ),
                EdiTenderStop::new(
                    2,
                    "Stop",
                    "Memphis, TN",
                    "2026-05-25 20:00",
                    "2026-05-25 21:00",
                    "Memphis Crossdock",
                    "Drop trailer",
                ),
                EdiTenderStop::new(
                    3,
                    "Delivery",
                    "Dallas, TX",
                    "2026-05-26 15:00",
                    "2026-05-26 16:00",
                    "Dallas Grocery DC",
                    "Live unload",
                ),
            ],
            ..test_edi_row()
        };

        assert_eq!(
            edi_route_stop_rows(&row),
            vec![
                EdiInspectorRow::text("Origin", "Chicago, IL"),
                EdiInspectorRow::text("Dest", "Dallas, TX"),
                EdiInspectorRow::text("Pickup", "2026-05-25 08:00"),
                EdiInspectorRow::text("Delivery", "2026-05-26 16:00"),
                EdiInspectorRow::text("TZ", "America/Chicago"),
                EdiInspectorRow::text(
                    "Stop 1",
                    "Pickup | Chicago, IL | 2026-05-25 08:00-2026-05-25 09:00 | Saber Chicago DC | Appointment required"
                ),
                EdiInspectorRow::text(
                    "Stop 2",
                    "Stop | Memphis, TN | 2026-05-25 20:00-2026-05-25 21:00 | Memphis Crossdock | Drop trailer"
                ),
                EdiInspectorRow::text(
                    "Stop 3",
                    "Delivery | Dallas, TX | 2026-05-26 15:00-2026-05-26 16:00 | Dallas Grocery DC | Live unload"
                ),
                EdiInspectorRow::text("Order", "Valid"),
            ]
        );
    }

    #[test]
    fn edi_route_stop_rows_fallback_and_order_validation_are_safe() {
        let missing = EdiTenderRow {
            origin: "-".to_string(),
            destination: "-".to_string(),
            pickup: "-".to_string(),
            delivery: "-".to_string(),
            ..test_edi_row()
        };

        let missing_rows = edi_route_stop_rows(&missing);
        assert!(missing_rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Origin", "Missing")));
        assert!(missing_rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Stops", "Missing")));
        assert!(missing_rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Order", "Review")));

        let out_of_order = EdiTenderRow {
            stops: vec![
                EdiTenderStop::new(
                    2,
                    "Delivery",
                    "Dallas, TX",
                    "2026-05-26 16:00",
                    "-",
                    "-",
                    "-",
                ),
                EdiTenderStop::new(
                    1,
                    "Pickup",
                    "Chicago, IL",
                    "2026-05-25 08:00",
                    "-",
                    "-",
                    "-",
                ),
            ],
            ..test_edi_row()
        };

        assert!(edi_route_stop_rows(&out_of_order)
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Order", "Review")));
    }

    #[test]
    fn edi_shipment_requirement_rows_parse_backend_requirements_and_blockers() {
        let row = EdiTenderRow {
            mode: "Truckload".to_string(),
            equipment: "Reefer".to_string(),
            weight: "42,000 lb".to_string(),
            commodity: "Frozen meals".to_string(),
            dimensions: "48x40 pallets".to_string(),
            temperature: "-10F to 0F".to_string(),
            hazmat: "No".to_string(),
            accessorials: vec!["Liftgate".to_string(), "Inside delivery".to_string()],
            reference_text: "PO-11 BOL-22".to_string(),
            special_instructions: "Maintain seal and temp recorder".to_string(),
            auto_accept_blockers: vec![
                "Temperature requirement".to_string(),
                "Liftgate accessorial".to_string(),
            ],
            ..test_edi_row()
        };

        assert_eq!(
            edi_shipment_requirement_rows(&row, &["loads.read".to_string()]),
            vec![
                EdiInspectorRow::text("Mode", "Truckload"),
                EdiInspectorRow::text("Equip", "Reefer"),
                EdiInspectorRow::text("Weight", "42,000 lb"),
                EdiInspectorRow::text("Commodity", "Frozen meals"),
                EdiInspectorRow::text("Dims", "48x40 pallets"),
                EdiInspectorRow::text("Temp", "-10F to 0F"),
                EdiInspectorRow::text("Hazmat", "No"),
                EdiInspectorRow::text("Access", "Liftgate, Inside delivery"),
                EdiInspectorRow::text("Refs", "PO-11 BOL-22"),
                EdiInspectorRow::text("Instr", "Maintain seal and temp recorder"),
                EdiInspectorRow::text("Block", "Temperature requirement, Liftgate accessorial"),
            ]
        );
    }

    #[test]
    fn edi_shipment_requirement_rows_gate_restricted_instructions_and_mark_missing() {
        let row = EdiTenderRow {
            mode: "-".to_string(),
            equipment: "-".to_string(),
            weight: "-".to_string(),
            commodity: "-".to_string(),
            special_instructions: "Call consignee before arrival".to_string(),
            ..test_edi_row()
        };

        let rows = edi_shipment_requirement_rows(&row, &[]);

        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Mode", "Missing")));
        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Equip", "Missing")));
        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Instr", "Restricted")));
        assert!(rows
            .iter()
            .any(|row| row == &EdiInspectorRow::text("Block", "-")));
    }

    #[test]
    fn edi_tender_severity_class_mapping_covers_operator_states() {
        let cases = vec![
            (
                EdiTenderRow {
                    time_remaining: "Expired".to_string(),
                    ..test_edi_row()
                },
                "edi-severity-expired",
            ),
            (
                EdiTenderRow {
                    time_remaining: "45m".to_string(),
                    ..test_edi_row()
                },
                "edi-severity-expiring-soon",
            ),
            (
                EdiTenderRow {
                    validation: "Validation Failed".to_string(),
                    ..test_edi_row()
                },
                "edi-severity-validation-failed",
            ),
            (
                EdiTenderRow {
                    conflict: "Duplicate Conflict".to_string(),
                    ..test_edi_row()
                },
                "edi-severity-duplicate-conflict",
            ),
            (
                EdiTenderRow {
                    pricing: "Pricing Required".to_string(),
                    ..test_edi_row()
                },
                "edi-severity-pricing-required",
            ),
            (
                EdiTenderRow {
                    capacity: "Capacity Required".to_string(),
                    ..test_edi_row()
                },
                "edi-severity-capacity-required",
            ),
            (
                EdiTenderRow {
                    edi_api: "Response Failed".to_string(),
                    ..test_edi_row()
                },
                "edi-severity-response-failed",
            ),
            (
                EdiTenderRow {
                    edi_api: "Partner Rejected Response".to_string(),
                    ..test_edi_row()
                },
                "edi-severity-partner-rejected",
            ),
            (
                EdiTenderRow {
                    status: "Canceled".to_string(),
                    ..test_edi_row()
                },
                "edi-severity-canceled",
            ),
        ];

        for (row, expected) in cases {
            assert_eq!(edi_tender_severity_class(&row), expected);
        }
        assert_eq!(
            edi_tender_severity_class(&test_edi_row()),
            "edi-severity-normal"
        );
    }

    #[test]
    fn edi_tender_severity_styles_are_restrained_and_readable() {
        let source = include_str!("edi.rs");
        let styles = include_str!("../../styles.css");

        assert!(source.contains("edi_tender_severity_class"));
        assert!(source.contains("edi-tender-row"));
        for class_name in [
            "edi-severity-expired",
            "edi-severity-expiring-soon",
            "edi-severity-validation-failed",
            "edi-severity-duplicate-conflict",
            "edi-severity-pricing-required",
            "edi-severity-capacity-required",
            "edi-severity-response-failed",
            "edi-severity-partner-rejected",
            "edi-severity-canceled",
        ] {
            assert!(styles.contains(class_name), "missing style {class_name}");
        }
        assert!(styles.contains("box-shadow: inset 3px 0 0"));
        assert!(styles.contains(".edi-tender-row td"));
    }

    fn test_edi_row() -> EdiTenderRow {
        EdiTenderRow {
            tender_id: "tender".to_string(),
            customer: "Customer".to_string(),
            inbound_receipt: EdiTenderInboundReceipt::from_record(None, "EDI"),
            partner: "Partner".to_string(),
            partner_account: "-".to_string(),
            partner_contact: "-".to_string(),
            communication_channel: "-".to_string(),
            integration_state: "-".to_string(),
            partner_config_route: "-".to_string(),
            partner_connection_state: "-".to_string(),
            partner_last_inbound_at: "-".to_string(),
            partner_last_outbound_at: "-".to_string(),
            partner_failed_message_count: "-".to_string(),
            partner_ack_delay: "-".to_string(),
            partner_retry_backlog_count: "-".to_string(),
            partner_health_route: "-".to_string(),
            partner_affected_tenders_route: "-".to_string(),
            partner_health_alert_state: "-".to_string(),
            partner_health_alert_threshold: "-".to_string(),
            request_change_supported: false,
            request_change_route: "-".to_string(),
            request_change_fields: Vec::new(),
            request_change_ack_state: "-".to_string(),
            hold_route: "-".to_string(),
            hold_release_route: "-".to_string(),
            hold_state: "-".to_string(),
            assign_owner_route: "-".to_string(),
            owner_assignment_actor: "-".to_string(),
            owner_assignment_at: "-".to_string(),
            owner_assignment_reason: "-".to_string(),
            owner_notification_state: "-".to_string(),
            status: "Received".to_string(),
            response_deadline: "-".to_string(),
            time_remaining: "-".to_string(),
            response_deadline_source: "-".to_string(),
            response_deadline_timezone: "-".to_string(),
            response_deadline_business_window: "-".to_string(),
            response_deadline_after_hours_rule: "-".to_string(),
            response_deadline_calendar_state: "-".to_string(),
            response_deadline_holiday_name: "-".to_string(),
            response_sla_state: "-".to_string(),
            response_sla_alert_route: "-".to_string(),
            response_sla_priority: "-".to_string(),
            response_sla_customer_critical: false,
            response_sla_audit_state: "-".to_string(),
            response_sla_alerts: Vec::new(),
            tender_version: "-".to_string(),
            current_tender_version: "-".to_string(),
            previous_tender_version: "-".to_string(),
            superseded_by_tender_id: "-".to_string(),
            tender_revision_route: "-".to_string(),
            tender_revision_audit_state: "-".to_string(),
            tender_update_state: "-".to_string(),
            tender_revision_changes: Vec::new(),
            cancellation_state: "-".to_string(),
            cancellation_received_at: "-".to_string(),
            cancellation_reason_code: "-".to_string(),
            cancellation_source: "-".to_string(),
            cancellation_route: "-".to_string(),
            cancellation_audit_state: "-".to_string(),
            cancellation_notification_state: "-".to_string(),
            cancellation_related_load_state: "-".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Austin, TX".to_string(),
            pickup: "-".to_string(),
            delivery: "-".to_string(),
            route_timezone: "-".to_string(),
            stops: Vec::new(),
            mode: "Truckload".to_string(),
            equipment: "Dry Van".to_string(),
            weight: "-".to_string(),
            commodity: "-".to_string(),
            dimensions: "-".to_string(),
            temperature: "-".to_string(),
            hazmat: "-".to_string(),
            accessorials: Vec::new(),
            special_instructions: "-".to_string(),
            auto_accept_blockers: Vec::new(),
            auto_accept_rule_route: "-".to_string(),
            auto_accept_execution_route: "-".to_string(),
            auto_accept_execution_state: "-".to_string(),
            auto_accept_audit_state: "-".to_string(),
            auto_accept_rules: Vec::new(),
            auto_reject_rule_route: "-".to_string(),
            auto_reject_execution_route: "-".to_string(),
            auto_reject_execution_state: "-".to_string(),
            auto_reject_audit_state: "-".to_string(),
            auto_reject_reason_code: "-".to_string(),
            auto_reject_rules: Vec::new(),
            handling_rule_route: "-".to_string(),
            handling_rule_conflict_route: "-".to_string(),
            handling_rule_conflict_state: "-".to_string(),
            handling_rule_audit_state: "-".to_string(),
            handling_rules: Vec::new(),
            rate: "-".to_string(),
            expected_revenue: "-".to_string(),
            fuel_surcharge: "-".to_string(),
            accessorial_total: "-".to_string(),
            margin: "-".to_string(),
            pricing_notes: "-".to_string(),
            pricing_review_route: "-".to_string(),
            pricing_review_queue: "-".to_string(),
            pricing_review_outcome: "-".to_string(),
            pricing_notification_state: "-".to_string(),
            pricing_audit_state: "-".to_string(),
            pricing_rules: Vec::new(),
            capacity: "Ready".to_string(),
            lane_capacity: "-".to_string(),
            carrier_availability: "-".to_string(),
            equipment_availability: "-".to_string(),
            internal_constraints: Vec::new(),
            capacity_source: "-".to_string(),
            capacity_review_route: "-".to_string(),
            capacity_review_queue: "-".to_string(),
            capacity_review_outcome: "-".to_string(),
            capacity_notification_state: "-".to_string(),
            capacity_blocker_task_route: "-".to_string(),
            capacity_audit_state: "-".to_string(),
            capacity_rules: Vec::new(),
            pricing: "Ready".to_string(),
            conflict: "Clear".to_string(),
            payload_identifier: "-".to_string(),
            duplicate_candidates: Vec::new(),
            duplicate_resolution_route: "-".to_string(),
            validation: "Valid".to_string(),
            validation_route: "-".to_string(),
            validation_audit_state: "-".to_string(),
            validation_checks: Vec::new(),
            validation_errors: Vec::new(),
            edi_api: "Parsed".to_string(),
            response_retry_route: "-".to_string(),
            response_retry_state: "-".to_string(),
            response_retry_rate_limit_state: "-".to_string(),
            response_retry_last_failure: "-".to_string(),
            partner_ack_state: "-".to_string(),
            partner_ack_control_number: "-".to_string(),
            partner_ack_payload_route: "-".to_string(),
            partner_ack_received_at: "-".to_string(),
            partner_ack_deadline_at: "-".to_string(),
            partner_ack_timeout_state: "-".to_string(),
            partner_ack_rejection_reason: "-".to_string(),
            partner_ack_audit_state: "-".to_string(),
            partner_ack_route: "-".to_string(),
            task_creation_route: EDI_TENDER_TASK_CREATE_ROUTE.to_string(),
            active_task_route: "-".to_string(),
            active_task_condition: "-".to_string(),
            task_creation_audit_state: "-".to_string(),
            internal_notes: Vec::new(),
            internal_note_create_route: edi_internal_note_default_route("tender"),
            internal_note_audit_state: "-".to_string(),
            parser_version: "-".to_string(),
            parse_result: "-".to_string(),
            parse_route: "-".to_string(),
            parse_failure_route: "-".to_string(),
            parse_failure_destination: "-".to_string(),
            parse_audit_state: "-".to_string(),
            control_numbers: Vec::new(),
            parsed_payload_fields: Vec::new(),
            raw_payload: "-".to_string(),
            raw_payload_audit_route: "-".to_string(),
            raw_payload_retention_window: "-".to_string(),
            parsed_payload_retention_window: "-".to_string(),
            acknowledgment_retention_window: "-".to_string(),
            response_payload_retention_window: "-".to_string(),
            parser_log_retention_window: "-".to_string(),
            payload_retention_hold_state: "-".to_string(),
            payload_retention_hold_reason: "-".to_string(),
            payload_cleanup_route: "-".to_string(),
            payload_hard_delete_route: "-".to_string(),
            payload_hard_delete_state: "-".to_string(),
            payload_retention_audit_state: "-".to_string(),
            payload_replay_state: "-".to_string(),
            payload_replay_scope: "-".to_string(),
            payload_replay_route: "-".to_string(),
            payload_replay_idempotency_key: "-".to_string(),
            payload_backfill_state: "-".to_string(),
            payload_backfill_route: "-".to_string(),
            payload_backfill_idempotency_key: "-".to_string(),
            payload_replay_success_count: "-".to_string(),
            payload_replay_skipped_count: "-".to_string(),
            payload_replay_conflict_count: "-".to_string(),
            payload_replay_failure_count: "-".to_string(),
            payload_replay_audit_state: "-".to_string(),
            dead_letter_state: "-".to_string(),
            dead_letter_direction: "-".to_string(),
            dead_letter_reason: "-".to_string(),
            dead_letter_retry_eligible: "-".to_string(),
            dead_letter_retry_count: "-".to_string(),
            dead_letter_next_retry_at: "-".to_string(),
            dead_letter_retry_route: "-".to_string(),
            dead_letter_suppress_route: "-".to_string(),
            dead_letter_correction_route: "-".to_string(),
            dead_letter_audit_state: "-".to_string(),
            owner: "-".to_string(),
            source: "EDI".to_string(),
            created: "-".to_string(),
            updated: "-".to_string(),
            reference_text: "-".to_string(),
            related_load: "-".to_string(),
            related_load_route: "-".to_string(),
            link_existing_load_route: "-".to_string(),
            link_existing_load_candidate: "-".to_string(),
            link_existing_load_state: "-".to_string(),
            link_existing_load_audit_state: "-".to_string(),
            load_creation_route: "-".to_string(),
            load_creation_state: "-".to_string(),
            load_creation_mapping_state: "-".to_string(),
            load_creation_audit_state: "-".to_string(),
            load_rollback_state: "-".to_string(),
            load_rollback_route: "-".to_string(),
            load_rollback_reason: "-".to_string(),
            load_rollback_outcome: "-".to_string(),
            load_rollback_audit_state: "-".to_string(),
            load_rollback_orphan_guard: "-".to_string(),
            load_rollback_duplicate_guard: "-".to_string(),
            load_rollback_acceptance_guard: "-".to_string(),
            response_history: Vec::new(),
            audit_trail: Vec::new(),
            route_target: "/loads/tenders/tender".to_string(),
        }
    }
}
