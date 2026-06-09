use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    api::permissions::{
        has_permission, SABERTECH_ADMIN_ACCESS, SABERTECH_AUDIT_READ, SABERTECH_IMPERSONATION,
        SABERTECH_LEADS_EXPORT, SABERTECH_LEADS_READ, SABERTECH_LEADS_UPDATE,
        SABERTECH_SUPPRESSION, SABERTECH_SYSTEM_HEALTH,
    },
    middleware::rate_limit::RateLimitTier,
    search::audit::{correlation_id_for_request, write_search_audit, SearchAuditEvent},
    state::AppState,
};

const SABER_ADMIN_CSRF_HEADER: &str = "x-sabertms-csrf";
const SABER_ADMIN_CSRF_TOKEN: &str = "saber-admin.v1";
const SABER_ADMIN_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const LEAD_WORKFLOW_AUDIT_ROUTE: &str = "PATCH /api/saber-admin/leads/:id/workflow";
const LEAD_NOTE_AUDIT_ROUTE: &str = "POST /api/saber-admin/leads/:id/notes";
const LEAD_FOLLOW_UP_SCHEDULE_AUDIT_ROUTE: &str = "POST /api/saber-admin/leads/:id/follow-ups";
const LEAD_FOLLOW_UP_COMPLETE_AUDIT_ROUTE: &str =
    "PATCH /api/saber-admin/leads/:id/follow-ups/:task_id/complete";
const LEAD_CONTACT_EVENT_AUDIT_ROUTE: &str = "POST /api/saber-admin/leads/:id/contact-events";
const LEAD_EXPORT_AUDIT_ROUTE: &str = "GET /api/saber-admin/leads/export";

pub fn saber_admin_routes() -> Router<AppState> {
    Router::new()
        .route("/leads", get(list_leads))
        .route("/leads/export", get(export_leads))
        .route("/lead-metrics", get(get_lead_metrics))
        .route("/audit", get(list_admin_audit))
        .route("/leads/:id", get(get_lead))
        .route("/leads/:id/usage", get(get_lead_usage))
        .route("/leads/:id/workflow", patch(update_lead_workflow))
        .route("/leads/:id/notes", post(create_lead_note))
        .route("/leads/:id/follow-ups", post(schedule_lead_follow_up))
        .route(
            "/leads/:id/follow-ups/:task_id/complete",
            patch(complete_lead_follow_up),
        )
        .route("/leads/:id/contact-events", post(create_lead_contact_event))
        .route("/system-health", get(get_system_health))
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct LeadListFilters {
    pub status: Option<String>,
    pub trial_status: Option<String>,
    pub source: Option<String>,
    pub company: Option<String>,
    pub owner: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub q: Option<String>,
    pub sort: Option<String>,
    pub cursor: Option<i64>,
    pub limit: Option<i64>,
    pub format: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LeadListResponse {
    pub records: Vec<LeadListRecord>,
    pub filters: LeadListFilters,
    pub next_cursor: Option<String>,
}

#[derive(Clone, Debug, Serialize, FromRow, PartialEq, Eq)]
pub struct LeadListRecord {
    pub id: Uuid,
    pub display_name: String,
    pub submitted_email: String,
    pub submitted_phone: Option<String>,
    pub company_name: String,
    pub role_title: Option<String>,
    pub signup_time: DateTime<Utc>,
    pub trial_status: String,
    pub last_login: Option<DateTime<Utc>>,
    pub account_status: String,
    pub lead_owner: Option<String>,
    pub lead_status: String,
    pub lead_contact_state: String,
    pub contacted_at: Option<DateTime<Utc>>,
    pub follow_up_at: Option<DateTime<Utc>>,
    pub converted_at: Option<DateTime<Utc>>,
    pub do_not_contact: bool,
    pub hot_lead_state: String,
    pub lead_source: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LeadListPage {
    records: Vec<LeadListRecord>,
    next_cursor: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LeadDetailResponse {
    pub record: LeadListRecord,
    pub activity: Vec<LeadActivityItem>,
    pub metadata: LeadDetailMetadata,
    pub usage_summary: LeadUsageSummary,
    pub notes: Vec<LeadNote>,
    pub contact_events: Vec<LeadContactEvent>,
    pub follow_up_tasks: Vec<LeadFollowUpTask>,
    pub conversion_state: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LeadActivityItem {
    pub label: String,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LeadDetailMetadata {
    pub source_route: String,
    pub lead_source: String,
    pub privacy_policy_version: Option<String>,
    pub marketing_contact_consent: bool,
    pub phone_contact_consent: bool,
    pub do_not_contact: bool,
    pub suppression_reason: Option<String>,
    pub suppressed_at: Option<DateTime<Utc>>,
    pub retention_classification: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LeadUsageSummary {
    pub account_created: bool,
    pub last_login: Option<DateTime<Utc>>,
    pub repeated_signup_count: i64,
    pub repeated_login_count: i64,
    pub modules_visited: Vec<String>,
    pub load_created_count: i64,
    pub document_generated_count: i64,
    pub search_use_count: i64,
    pub invite_count: i64,
    pub hot_lead_signals: Vec<String>,
    pub hot_lead_reasons: Vec<String>,
}

#[derive(Clone, Debug, Serialize, FromRow, PartialEq, Eq)]
pub struct LeadNote {
    pub body: String,
    pub created_at: DateTime<Utc>,
    pub author: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct LeadNoteRequest {
    pub body: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LeadNoteResponse {
    pub lead_id: Uuid,
    pub note: LeadNote,
}

#[derive(Clone, Debug, Serialize, FromRow, PartialEq, Eq)]
pub struct LeadContactEvent {
    pub id: Uuid,
    pub contact_method: String,
    pub outcome: String,
    pub note_body: String,
    pub contacted_by: String,
    pub contacted_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct LeadContactEventRequest {
    pub contact_method: Option<String>,
    pub contacted_at: Option<String>,
    pub outcome: Option<String>,
    pub contacted_by: Option<String>,
    pub note_body: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LeadContactEventResponse {
    pub lead_id: Uuid,
    pub event: LeadContactEvent,
}

#[derive(Clone, Debug, Serialize, FromRow, PartialEq, Eq)]
pub struct LeadFollowUpTask {
    pub id: Uuid,
    pub title: String,
    pub status: String,
    pub queue: String,
    pub due_at: Option<DateTime<Utc>>,
    pub priority: String,
    pub owner: String,
    pub reminder_state: String,
    pub due_state: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct LeadFollowUpScheduleRequest {
    pub owner: Option<String>,
    pub due_at: Option<String>,
    pub priority: Option<String>,
    pub reminder_state: Option<String>,
    pub allow_duplicate: Option<bool>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct LeadFollowUpCompleteRequest {
    pub outcome: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LeadFollowUpResponse {
    pub lead_id: Uuid,
    pub follow_up: LeadFollowUpTask,
}

#[derive(Clone, Debug, FromRow, PartialEq, Eq)]
struct LeadWorkflowActivityRow {
    event_type: String,
    reason: String,
    created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct LeadWorkflowRequest {
    pub lead_owner: Option<String>,
    pub lead_status: Option<String>,
    pub follow_up_at: Option<String>,
    pub internal_note: Option<String>,
    pub mark_contacted: Option<bool>,
    pub mark_converted: Option<bool>,
    pub mark_do_not_contact: Option<bool>,
    pub clear_do_not_contact: Option<bool>,
    pub suppression_reason: Option<String>,
    pub create_follow_up_task: Option<bool>,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LeadWorkflowResponse {
    pub lead_id: Uuid,
    pub lead_owner: Option<String>,
    pub lead_status: String,
    pub follow_up_at: Option<DateTime<Utc>>,
    pub lead_contact_state: String,
    pub converted_at: Option<DateTime<Utc>>,
    pub note_saved: bool,
    pub follow_up_task_id: Option<Uuid>,
    pub follow_up_task_route: Option<String>,
}

#[derive(Clone, Debug, FromRow, PartialEq, Eq)]
struct LeadExportRecord {
    display_name: String,
    submitted_email: String,
    submitted_phone: Option<String>,
    company_name: String,
    role_title: Option<String>,
    signup_time: DateTime<Utc>,
    trial_status: String,
    lead_status: String,
    lead_contact_state: String,
    lead_owner: Option<String>,
    follow_up_at: Option<DateTime<Utc>>,
    hot_lead_state: String,
    lead_source: String,
    load_created_count: i64,
    document_generated_count: i64,
    search_use_count: i64,
    invite_count: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LeadExportFileMetadata {
    filename: String,
    content_type: &'static str,
    format: &'static str,
}

#[derive(Clone, Debug, FromRow, Serialize, PartialEq, Eq)]
struct LeadWorkflowSnapshot {
    lead_owner: Option<String>,
    lead_status: String,
    follow_up_at: Option<DateTime<Utc>>,
    lead_contact_state: String,
    converted_at: Option<DateTime<Utc>>,
    do_not_contact: bool,
    suppression_reason: Option<String>,
    suppressed_at: Option<DateTime<Utc>>,
    retention_classification: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct SaberAdminSystemHealthResponse {
    status: String,
    database_configured: bool,
    route_scope: String,
    secrets: String,
    message: String,
    metrics: SaberAdminSystemHealthMetrics,
    recent_deployment_state: String,
    widgets: Vec<SaberAdminHealthWidget>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
struct SaberAdminSystemHealthMetrics {
    registration_volume: i64,
    trial_activation_count: i64,
    failed_signup_count: i64,
    auth_failure_count: i64,
    conversion_count: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct LeadMetricFilters {
    date_from: Option<String>,
    date_to: Option<String>,
    source: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct SaberAdminLeadMetricsResponse {
    filters: LeadMetricFilters,
    metrics: Vec<SaberAdminLeadMetricCard>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct SaberAdminLeadMetricCard {
    label: String,
    value: i64,
    state: String,
    route: String,
}

#[derive(Clone, Debug, FromRow, PartialEq, Eq)]
struct SaberAdminLeadMetricsRow {
    total_leads: i64,
    new_leads: i64,
    contacted_leads: i64,
    follow_ups_due: i64,
    hot_leads: i64,
    conversions: i64,
    do_not_contact_count: i64,
    failed_signup_count: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct SaberAdminAuditFilters {
    lead_id: Option<String>,
    actor: Option<String>,
    route: Option<String>,
    operation: Option<String>,
    date_from: Option<String>,
    date_to: Option<String>,
    limit: Option<i64>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
struct SaberAdminAuditResponse {
    records: Vec<SaberAdminAuditRecord>,
    filters: SaberAdminAuditFilters,
    next_cursor: Option<String>,
}

#[derive(Clone, Debug, Serialize, FromRow, PartialEq)]
struct SaberAdminAuditRecord {
    id: Uuid,
    actor: String,
    route: String,
    operation: String,
    lead_id: Option<String>,
    correlation_id: Option<String>,
    occurred_at: DateTime<Utc>,
    reason: Option<String>,
    before_state: serde_json::Value,
    after_state: serde_json::Value,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct SaberAdminHealthWidget {
    label: String,
    value: i64,
    state: String,
    route: String,
}

#[derive(Clone, Debug, FromRow, PartialEq, Eq)]
struct SaberAdminSystemHealthRow {
    registration_volume: i64,
    trial_activation_count: i64,
    failed_signup_count: i64,
    auth_failure_count: i64,
    conversion_count: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SaberAdminPermission {
    AuditRead,
    LeadRead,
    LeadUpdate,
    LeadExport,
    LeadSuppress,
    Impersonation,
    SystemHealth,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SaberAdminRoutePolicy {
    route: &'static str,
    permission: &'static str,
    csrf_required: bool,
    idempotency_required: bool,
    rate_limit: Option<RateLimitTier>,
    audited: bool,
}

fn saber_admin_route_policies() -> Vec<SaberAdminRoutePolicy> {
    let impersonation_permission = saber_admin_permission_key(SaberAdminPermission::Impersonation);

    vec![
        SaberAdminRoutePolicy {
            route: "Browser /saber-admin",
            permission: SABERTECH_ADMIN_ACCESS,
            csrf_required: false,
            idempotency_required: false,
            rate_limit: None,
            audited: false,
        },
        SaberAdminRoutePolicy {
            route: "GET /api/saber-admin/leads",
            permission: SABERTECH_LEADS_READ,
            csrf_required: false,
            idempotency_required: false,
            rate_limit: None,
            audited: false,
        },
        SaberAdminRoutePolicy {
            route: "GET /api/saber-admin/leads/:id",
            permission: SABERTECH_LEADS_READ,
            csrf_required: false,
            idempotency_required: false,
            rate_limit: None,
            audited: false,
        },
        SaberAdminRoutePolicy {
            route: "GET /api/saber-admin/leads/:id/usage",
            permission: SABERTECH_LEADS_READ,
            csrf_required: false,
            idempotency_required: false,
            rate_limit: None,
            audited: false,
        },
        SaberAdminRoutePolicy {
            route: "GET /api/saber-admin/lead-metrics",
            permission: SABERTECH_LEADS_READ,
            csrf_required: false,
            idempotency_required: false,
            rate_limit: None,
            audited: false,
        },
        SaberAdminRoutePolicy {
            route: "GET /api/saber-admin/audit",
            permission: SABERTECH_AUDIT_READ,
            csrf_required: false,
            idempotency_required: false,
            rate_limit: None,
            audited: false,
        },
        SaberAdminRoutePolicy {
            route: LEAD_EXPORT_AUDIT_ROUTE,
            permission: SABERTECH_LEADS_EXPORT,
            csrf_required: false,
            idempotency_required: false,
            rate_limit: Some(RateLimitTier::Export),
            audited: true,
        },
        SaberAdminRoutePolicy {
            route: LEAD_WORKFLOW_AUDIT_ROUTE,
            permission: SABERTECH_LEADS_UPDATE,
            csrf_required: true,
            idempotency_required: true,
            rate_limit: Some(RateLimitTier::SavedViewMutation),
            audited: true,
        },
        SaberAdminRoutePolicy {
            route: LEAD_NOTE_AUDIT_ROUTE,
            permission: SABERTECH_LEADS_UPDATE,
            csrf_required: true,
            idempotency_required: true,
            rate_limit: Some(RateLimitTier::SavedViewMutation),
            audited: true,
        },
        SaberAdminRoutePolicy {
            route: LEAD_FOLLOW_UP_SCHEDULE_AUDIT_ROUTE,
            permission: SABERTECH_LEADS_UPDATE,
            csrf_required: true,
            idempotency_required: true,
            rate_limit: Some(RateLimitTier::SavedViewMutation),
            audited: true,
        },
        SaberAdminRoutePolicy {
            route: LEAD_FOLLOW_UP_COMPLETE_AUDIT_ROUTE,
            permission: SABERTECH_LEADS_UPDATE,
            csrf_required: true,
            idempotency_required: true,
            rate_limit: Some(RateLimitTier::SavedViewMutation),
            audited: true,
        },
        SaberAdminRoutePolicy {
            route: LEAD_CONTACT_EVENT_AUDIT_ROUTE,
            permission: SABERTECH_LEADS_UPDATE,
            csrf_required: true,
            idempotency_required: true,
            rate_limit: Some(RateLimitTier::SavedViewMutation),
            audited: true,
        },
        SaberAdminRoutePolicy {
            route: "PATCH /api/saber-admin/leads/:id/suppression",
            permission: SABERTECH_SUPPRESSION,
            csrf_required: true,
            idempotency_required: true,
            rate_limit: Some(RateLimitTier::SavedViewMutation),
            audited: true,
        },
        SaberAdminRoutePolicy {
            route: "POST /api/saber-admin/impersonation/start",
            permission: impersonation_permission,
            csrf_required: true,
            idempotency_required: true,
            rate_limit: Some(RateLimitTier::SavedViewMutation),
            audited: true,
        },
        SaberAdminRoutePolicy {
            route: "GET /api/saber-admin/system-health",
            permission: SABERTECH_SYSTEM_HEALTH,
            csrf_required: false,
            idempotency_required: false,
            rate_limit: None,
            audited: false,
        },
    ]
}

fn saber_admin_permission_key(permission: SaberAdminPermission) -> &'static str {
    match permission {
        SaberAdminPermission::AuditRead => SABERTECH_AUDIT_READ,
        SaberAdminPermission::LeadRead => SABERTECH_LEADS_READ,
        SaberAdminPermission::LeadUpdate => SABERTECH_LEADS_UPDATE,
        SaberAdminPermission::LeadExport => SABERTECH_LEADS_EXPORT,
        SaberAdminPermission::LeadSuppress => SABERTECH_SUPPRESSION,
        SaberAdminPermission::Impersonation => SABERTECH_IMPERSONATION,
        SaberAdminPermission::SystemHealth => SABERTECH_SYSTEM_HEALTH,
    }
}

fn saber_admin_can(user: &AuthUser, permission: SaberAdminPermission) -> bool {
    has_permission(user, SABERTECH_ADMIN_ACCESS)
        && has_permission(user, saber_admin_permission_key(permission))
}

fn require_saber_admin_permission(
    user: &AuthUser,
    permission: SaberAdminPermission,
) -> Result<(), Response> {
    saber_admin_can(user, permission)
        .then_some(())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "forbidden"))
}

fn check_saber_admin_rate_limit(state: &AppState, user: &AuthUser, tier: RateLimitTier) -> bool {
    state
        .search_rate_limiter
        .check_user_tier(tier, &user.id.to_string())
        && state
            .search_rate_limiter
            .check_company_tier(tier, user.company_name.as_deref())
}

fn saber_admin_idempotency_key(headers: &HeaderMap) -> Result<String, &'static str> {
    headers
        .get(SABER_ADMIN_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| value.len() >= 8 && value.len() <= 128)
        .map(ToString::to_string)
        .ok_or("saber_admin_idempotency_required")
}

fn validate_saber_admin_mutation_security(
    request: &LeadWorkflowRequest,
    can_suppress: bool,
) -> Result<(), &'static str> {
    let suppresses = request.mark_do_not_contact.unwrap_or(false)
        || normalize_lead_status(request.lead_status.as_deref()).as_deref()
            == Some("do_not_contact");
    let clears_suppression = request.clear_do_not_contact.unwrap_or(false);

    if (suppresses || clears_suppression) && !can_suppress {
        return Err("saber_admin_suppression_permission_required");
    }

    Ok(())
}

fn saber_admin_system_health_response(
    row: Option<SaberAdminSystemHealthRow>,
    database_configured: bool,
    deployment_state: Option<&str>,
) -> SaberAdminSystemHealthResponse {
    let Some(row) = row else {
        return SaberAdminSystemHealthResponse {
            status: "degraded".to_string(),
            database_configured,
            route_scope: "saber_admin".to_string(),
            secrets: "redacted".to_string(),
            message: "Metrics unavailable".to_string(),
            metrics: SaberAdminSystemHealthMetrics::default(),
            recent_deployment_state: sanitize_saber_admin_deployment_state(deployment_state),
            widgets: saber_admin_degraded_health_widgets(),
        };
    };

    let metrics = SaberAdminSystemHealthMetrics {
        registration_volume: row.registration_volume,
        trial_activation_count: row.trial_activation_count,
        failed_signup_count: row.failed_signup_count,
        auth_failure_count: row.auth_failure_count,
        conversion_count: row.conversion_count,
    };

    SaberAdminSystemHealthResponse {
        status: "ready".to_string(),
        database_configured,
        route_scope: "saber_admin".to_string(),
        secrets: "redacted".to_string(),
        message: "Ready".to_string(),
        metrics,
        recent_deployment_state: sanitize_saber_admin_deployment_state(deployment_state),
        widgets: vec![
            saber_admin_health_widget(
                "Registrations",
                row.registration_volume,
                "/api/saber-admin/leads?status=all",
            ),
            saber_admin_health_widget(
                "Active trials",
                row.trial_activation_count,
                "/api/saber-admin/leads?status=active_trials",
            ),
            saber_admin_health_widget(
                "Failed signups",
                row.failed_signup_count,
                "/api/saber-admin/leads?status=failed_signups",
            ),
            saber_admin_health_widget(
                "Auth failures",
                row.auth_failure_count,
                "/api/saber-admin/system-health",
            ),
            saber_admin_health_widget(
                "Won",
                row.conversion_count,
                "/api/saber-admin/leads?status=won",
            ),
            SaberAdminHealthWidget {
                label: "Deployment".to_string(),
                value: 0,
                state: sanitize_saber_admin_deployment_state(deployment_state),
                route: "/api/saber-admin/system-health".to_string(),
            },
        ],
    }
}

fn saber_admin_health_widget(label: &str, value: i64, route: &str) -> SaberAdminHealthWidget {
    SaberAdminHealthWidget {
        label: label.to_string(),
        value,
        state: if value == 0 { "empty" } else { "ready" }.to_string(),
        route: route.to_string(),
    }
}

fn saber_admin_lead_metrics_response(
    row: SaberAdminLeadMetricsRow,
    filters: LeadMetricFilters,
) -> SaberAdminLeadMetricsResponse {
    let date_suffix = lead_metric_date_suffix(&filters);
    let cards = [
        (
            "Total leads",
            row.total_leads,
            "all",
            lead_metric_state(row.total_leads),
        ),
        (
            "New",
            row.new_leads,
            "new",
            lead_metric_state(row.new_leads),
        ),
        (
            "Contacted",
            row.contacted_leads,
            "contacted",
            lead_metric_state(row.contacted_leads),
        ),
        (
            "Follow-up due",
            row.follow_ups_due,
            "follow_up_due",
            if row.follow_ups_due > 0 {
                "attention"
            } else {
                "clear"
            },
        ),
        (
            "Hot",
            row.hot_leads,
            "hot",
            if row.hot_leads > 0 {
                "attention"
            } else {
                "empty"
            },
        ),
        (
            "Won",
            row.conversions,
            "won",
            lead_metric_state(row.conversions),
        ),
        (
            "Do Not Contact",
            row.do_not_contact_count,
            "do_not_contact",
            if row.do_not_contact_count > 0 {
                "restricted"
            } else {
                "clear"
            },
        ),
        (
            "Failed signup",
            row.failed_signup_count,
            "failed_signups",
            if row.failed_signup_count > 0 {
                "attention"
            } else {
                "clear"
            },
        ),
    ];

    SaberAdminLeadMetricsResponse {
        filters,
        metrics: cards
            .into_iter()
            .map(|(label, value, status, state)| SaberAdminLeadMetricCard {
                label: label.to_string(),
                value,
                state: state.to_string(),
                route: format!("/api/saber-admin/leads?status={status}{date_suffix}"),
            })
            .collect(),
    }
}

fn saber_admin_audit_response(
    records: Vec<SaberAdminAuditRecord>,
    filters: SaberAdminAuditFilters,
    next_cursor: Option<String>,
) -> SaberAdminAuditResponse {
    SaberAdminAuditResponse {
        records: records
            .into_iter()
            .map(sanitize_saber_admin_audit_record)
            .collect(),
        filters,
        next_cursor,
    }
}

fn sanitize_saber_admin_audit_record(mut record: SaberAdminAuditRecord) -> SaberAdminAuditRecord {
    record.actor = sanitize_saber_admin_audit_text(&record.actor);
    record.operation = sanitize_saber_admin_audit_text(&record.operation);
    record.lead_id = record
        .lead_id
        .as_deref()
        .map(sanitize_saber_admin_audit_text);
    record.reason = record
        .reason
        .as_deref()
        .map(sanitize_saber_admin_audit_text);
    record.before_state = sanitize_saber_admin_audit_value(record.before_state);
    record.after_state = sanitize_saber_admin_audit_value(record.after_state);
    record
}

fn sanitize_saber_admin_audit_text(value: &str) -> String {
    let lower = value.to_ascii_lowercase();
    let restricted = [
        concat!("pass", "word"),
        concat!("to", "ken"),
        concat!("coo", "kie"),
        concat!("sec", "ret"),
        concat!("private", "_note"),
        "credential",
        "database_url",
        "postgres://",
        "restricted_customer",
        "customer_operational_data",
        "raw_payload",
    ];

    if restricted
        .iter()
        .any(|restricted| lower.contains(restricted))
    {
        "[redacted]".to_string()
    } else {
        value.trim().chars().take(240).collect()
    }
}

fn sanitize_saber_admin_audit_value(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::String(value) => {
            serde_json::Value::String(sanitize_saber_admin_audit_text(&value))
        }
        serde_json::Value::Array(values) => serde_json::Value::Array(
            values
                .into_iter()
                .map(sanitize_saber_admin_audit_value)
                .collect(),
        ),
        serde_json::Value::Object(values) => serde_json::Value::Object(
            values
                .into_iter()
                .map(|(key, value)| {
                    let safe_key = sanitize_saber_admin_audit_text(&key);
                    if safe_key == "[redacted]" {
                        (
                            "redacted".to_string(),
                            serde_json::Value::String("[redacted]".to_string()),
                        )
                    } else {
                        (safe_key, sanitize_saber_admin_audit_value(value))
                    }
                })
                .collect(),
        ),
        value => value,
    }
}

fn lead_metric_state(value: i64) -> &'static str {
    if value > 0 {
        "ready"
    } else {
        "empty"
    }
}

fn lead_metric_date_suffix(filters: &LeadMetricFilters) -> String {
    let mut values = Vec::new();
    if let Some(value) = normalize_optional_text(filters.date_from.as_deref()) {
        values.push(format!("date_from={}", safe_metric_query_value(&value)));
    }
    if let Some(value) = normalize_optional_text(filters.date_to.as_deref()) {
        values.push(format!("date_to={}", safe_metric_query_value(&value)));
    }
    if let Some(value) = normalize_saber_admin_lead_source_filter(filters.source.as_deref()) {
        values.push(format!("source={}", safe_metric_query_value(&value)));
    }

    if values.is_empty() {
        String::new()
    } else {
        format!("&{}", values.join("&"))
    }
}

fn safe_metric_query_value(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
        .collect()
}

async fn write_saber_admin_read_audit(
    db: &sqlx::PgPool,
    headers: &HeaderMap,
    user: &AuthUser,
    route: &'static str,
    operation: &'static str,
    record_id: Option<&str>,
    result_count: usize,
    filters: serde_json::Value,
) -> Result<(), sqlx::Error> {
    let audit = SearchAuditEvent::new(Some(user.id), None, "saber_admin", filters, result_count, 0)
        .for_company(Some("Saber Tech"))
        .with_route(route)
        .with_operation(operation)
        .with_record(Some("saber_admin_leads"), record_id)
        .with_source("saber_tms")
        .with_correlation_id(Some(&correlation_id_for_request(headers)));
    write_search_audit(db, audit).await
}

fn lead_read_audit_filters(filters: &LeadListFilters) -> serde_json::Value {
    serde_json::json!({
        "reason": "Lead list read",
        "status": normalize_optional_text(filters.status.as_deref()),
        "trial_status": normalize_optional_text(filters.trial_status.as_deref()),
        "source": normalize_saber_admin_lead_source_filter(filters.source.as_deref()),
        "company_filter_present": filters.company.as_deref().is_some_and(|value| !value.trim().is_empty()),
        "owner_filter_present": filters.owner.as_deref().is_some_and(|value| !value.trim().is_empty()),
        "date_from": normalize_optional_text(filters.date_from.as_deref()),
        "date_to": normalize_optional_text(filters.date_to.as_deref()),
        "q_present": filters.q.as_deref().is_some_and(|value| !value.trim().is_empty()),
        "before": {"state": "not_applicable"},
        "after": {"result": "returned"},
    })
}

fn lead_detail_read_audit_filters(reason: &'static str) -> serde_json::Value {
    serde_json::json!({
        "reason": reason,
        "before": {"state": "not_applicable"},
        "after": {"result": "returned"},
    })
}

fn saber_admin_degraded_health_widgets() -> Vec<SaberAdminHealthWidget> {
    [
        "Registrations",
        "Active trials",
        "Failed signups",
        "Auth failures",
        "Conversions",
        "Deployment",
    ]
    .into_iter()
    .map(|label| SaberAdminHealthWidget {
        label: label.to_string(),
        value: 0,
        state: "degraded".to_string(),
        route: "/api/saber-admin/system-health".to_string(),
    })
    .collect()
}

fn saber_admin_deployment_state() -> Option<String> {
    [
        "K_REVISION",
        "CE_REVISION",
        "CODE_ENGINE_REVISION",
        "APP_REVISION",
    ]
    .into_iter()
    .find_map(|key| std::env::var(key).ok())
}

fn sanitize_saber_admin_deployment_state(value: Option<&str>) -> String {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return "Not reported".to_string();
    };
    let lower = value.to_ascii_lowercase();
    if [
        "secret",
        "token",
        "password",
        "cookie",
        "database_url",
        "postgres",
    ]
    .into_iter()
    .any(|restricted| lower.contains(restricted))
    {
        return "Reported".to_string();
    }

    value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'))
        .take(80)
        .collect::<String>()
}

async fn list_leads(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(filters): Query<LeadListFilters>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_saber_admin_permission(&user, SaberAdminPermission::LeadRead) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_leads(db, &filters).await {
        Ok(page) => {
            if write_saber_admin_read_audit(
                db,
                &headers,
                &user,
                "GET /api/saber-admin/leads",
                "saber_admin_lead_list_read",
                None,
                page.records.len(),
                lead_read_audit_filters(&filters),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "saber_admin_lead_read_audit_failed",
                );
            }
            Json(LeadListResponse {
                records: page.records,
                filters,
                next_cursor: page.next_cursor,
            })
            .into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saber_admin_leads_query_failed",
        ),
    }
}

async fn get_lead_metrics(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(filters): Query<LeadMetricFilters>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_saber_admin_permission(&user, SaberAdminPermission::LeadRead) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let source = normalize_saber_admin_lead_source_filter(filters.source.as_deref());
    match sqlx::query_as::<_, SaberAdminLeadMetricsRow>(SABER_ADMIN_LEAD_METRICS_SQL)
        .bind(filters.date_from.as_deref())
        .bind(filters.date_to.as_deref())
        .bind(source.as_deref())
        .fetch_one(db)
        .await
    {
        Ok(row) => Json(saber_admin_lead_metrics_response(row, filters)).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saber_admin_lead_metrics_query_failed",
        ),
    }
}

async fn list_admin_audit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(filters): Query<SaberAdminAuditFilters>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_saber_admin_permission(&user, SaberAdminPermission::AuditRead) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_saber_admin_audit(db, &filters).await {
        Ok(records) => Json(saber_admin_audit_response(records, filters, None)).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saber_admin_audit_query_failed",
        ),
    }
}

async fn get_lead(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_saber_admin_permission(&user, SaberAdminPermission::LeadRead) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_lead_detail(db, id).await {
        Ok(Some(detail)) => {
            let record_id = id.to_string();
            if write_saber_admin_read_audit(
                db,
                &headers,
                &user,
                "GET /api/saber-admin/leads/:id",
                "saber_admin_lead_read",
                Some(&record_id),
                1,
                lead_detail_read_audit_filters("Lead detail read"),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "saber_admin_lead_read_audit_failed",
                );
            }
            Json(detail).into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saber_admin_lead_query_failed",
        ),
    }
}

async fn export_leads(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(filters): Query<LeadListFilters>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_saber_admin_permission(&user, SaberAdminPermission::LeadExport) {
        return response;
    }

    if !check_saber_admin_rate_limit(&state, &user, RateLimitTier::Export) {
        return api_error(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    }

    if filters
        .reason
        .as_deref()
        .is_none_or(|reason| reason.trim().is_empty())
    {
        return api_error(
            StatusCode::BAD_REQUEST,
            "saber_admin_export_reason_required",
        );
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let records = match fetch_lead_export_records(db, &filters).await {
        Ok(records) => records,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "saber_admin_lead_export_query_failed",
            )
        }
    };

    let reason = normalize_optional_text(filters.reason.as_deref())
        .unwrap_or_else(|| "lead-export".to_string());
    let correlation_id = correlation_id_for_request(&headers);
    let audit = SearchAuditEvent::new(
        Some(user.id),
        filters.company.as_deref(),
        "saber_admin_leads",
        lead_export_audit_filters(&filters, &reason),
        records.len(),
        0,
    )
    .for_company(Some("Saber Tech"))
    .with_route(LEAD_EXPORT_AUDIT_ROUTE)
    .with_operation("saber_admin_lead_export")
    .with_record(Some("saber_admin_leads"), None)
    .with_source("saber_tms")
    .with_correlation_id(Some(&correlation_id));

    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saber_admin_lead_export_audit_failed",
        );
    }

    lead_export_response(&filters, &records)
}

async fn get_lead_usage(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_saber_admin_permission(&user, SaberAdminPermission::LeadRead) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_lead_usage(db, id).await {
        Ok(Some(usage)) => {
            let record_id = id.to_string();
            if write_saber_admin_read_audit(
                db,
                &headers,
                &user,
                "GET /api/saber-admin/leads/:id/usage",
                "saber_admin_lead_usage_read",
                Some(&record_id),
                1,
                lead_detail_read_audit_filters("Lead usage read"),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "saber_admin_lead_read_audit_failed",
                );
            }
            Json(usage).into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saber_admin_lead_usage_query_failed",
        ),
    }
}

async fn get_system_health(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_saber_admin_permission(&user, SaberAdminPermission::SystemHealth)
    {
        return response;
    }

    let Some(db) = &state.db else {
        return Json(saber_admin_system_health_response(
            None,
            false,
            saber_admin_deployment_state().as_deref(),
        ))
        .into_response();
    };

    let row = sqlx::query_as::<_, SaberAdminSystemHealthRow>(SABER_ADMIN_SYSTEM_HEALTH_SQL)
        .fetch_one(db)
        .await
        .ok();

    Json(saber_admin_system_health_response(
        row,
        true,
        saber_admin_deployment_state().as_deref(),
    ))
    .into_response()
}

async fn update_lead_workflow(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LeadWorkflowRequest>,
) -> Response {
    if let Err(response) = require_saber_admin_csrf(&headers) {
        return response;
    }

    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_saber_admin_permission(&user, SaberAdminPermission::LeadUpdate) {
        return response;
    }

    if saber_admin_idempotency_key(&headers).is_err() {
        return api_error(StatusCode::BAD_REQUEST, "saber_admin_idempotency_required");
    }

    if !check_saber_admin_rate_limit(&state, &user, RateLimitTier::SavedViewMutation) {
        return api_error(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    }

    if let Err(error) = validate_lead_workflow_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    if let Err(error) = validate_saber_admin_mutation_security(
        &request,
        saber_admin_can(&user, SaberAdminPermission::LeadSuppress),
    ) {
        return api_error(StatusCode::FORBIDDEN, error);
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let before = match sqlx::query_as::<_, LeadWorkflowSnapshot>(LEAD_WORKFLOW_SNAPSHOT_SQL)
        .bind(id)
        .fetch_optional(db)
        .await
    {
        Ok(Some(before)) => before,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "saber_admin_lead_workflow_lookup_failed",
            )
        }
    };

    let clear_suppression = request.clear_do_not_contact.unwrap_or(false);
    let lead_owner =
        normalize_optional_text(request.lead_owner.as_deref()).or(before.lead_owner.clone());
    let lead_status = normalize_lead_status(request.lead_status.as_deref()).unwrap_or_else(|| {
        if clear_suppression && before.do_not_contact {
            "contacted".to_string()
        } else if request.mark_converted.unwrap_or(false) {
            "won".to_string()
        } else {
            before.lead_status.clone()
        }
    });
    let follow_up_at = normalize_optional_text(request.follow_up_at.as_deref())
        .or_else(|| before.follow_up_at.map(|value| value.to_rfc3339()));
    let suppress_lead = request.mark_do_not_contact.unwrap_or(false)
        || normalize_lead_status(request.lead_status.as_deref()).as_deref()
            == Some("do_not_contact");
    let suppression_reason = normalize_optional_text(request.suppression_reason.as_deref())
        .or_else(|| normalize_optional_text(request.reason.as_deref()))
        .or(before.suppression_reason.clone());

    let after = match sqlx::query_as::<_, LeadWorkflowSnapshot>(LEAD_WORKFLOW_UPDATE_SQL)
        .bind(id)
        .bind(lead_owner)
        .bind(lead_status)
        .bind(follow_up_at)
        .bind(request.mark_contacted.unwrap_or(false))
        .bind(request.mark_converted.unwrap_or(false))
        .bind(suppress_lead)
        .bind(suppression_reason)
        .bind(user.id)
        .bind(clear_suppression)
        .fetch_one(db)
        .await
    {
        Ok(after) => after,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "saber_admin_lead_workflow_update_failed",
            )
        }
    };

    let note_saved = if let Some(note) = normalize_optional_text(request.internal_note.as_deref()) {
        match sqlx::query(LEAD_NOTE_INSERT_SQL)
            .bind(Uuid::new_v4())
            .bind(id)
            .bind(note)
            .bind(user.id)
            .execute(db)
            .await
        {
            Ok(_) => true,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "saber_admin_lead_note_create_failed",
                )
            }
        }
    } else {
        false
    };

    let follow_up_task_id = if request.create_follow_up_task.unwrap_or(false) {
        match sqlx::query_scalar::<_, Uuid>(LEAD_FOLLOW_UP_TASK_SQL)
            .bind(Uuid::new_v4())
            .bind("Saber Tech")
            .bind(id)
            .bind(user.id)
            .bind(after.follow_up_at)
            .fetch_one(db)
            .await
        {
            Ok(task_id) => Some(task_id),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "saber_admin_lead_follow_up_task_create_failed",
                )
            }
        }
    } else {
        None
    };

    let correlation_id = correlation_id_for_request(&headers);
    if let Err(_) = sqlx::query(LEAD_WORKFLOW_EVENT_SQL)
        .bind(Uuid::new_v4())
        .bind(id)
        .bind(user.id)
        .bind(workflow_event_type(&request))
        .bind(normalize_optional_text(request.reason.as_deref()).unwrap_or_default())
        .bind(serde_json::to_value(&before).unwrap_or_default())
        .bind(serde_json::to_value(&after).unwrap_or_default())
        .bind(follow_up_task_id)
        .bind(&correlation_id)
        .execute(db)
        .await
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saber_admin_lead_workflow_event_failed",
        );
    }

    let audit_filters = lead_workflow_audit_filters(
        &before,
        &after,
        request.reason.as_deref(),
        request.internal_note.as_deref(),
        request.create_follow_up_task.unwrap_or(false),
    );
    let audit = SearchAuditEvent::new(Some(user.id), None, "saber_admin", audit_filters, 1, 0)
        .for_company(Some("Saber Tech"))
        .with_route(LEAD_WORKFLOW_AUDIT_ROUTE)
        .with_operation("saber_admin_lead_workflow_update")
        .with_record(Some("saber_admin_lead"), Some(&id.to_string()))
        .with_source("saber_tms")
        .with_correlation_id(Some(&correlation_id));
    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saber_admin_lead_workflow_audit_failed",
        );
    }

    Json(LeadWorkflowResponse {
        lead_id: id,
        lead_owner: after.lead_owner,
        lead_status: after.lead_status,
        follow_up_at: after.follow_up_at,
        lead_contact_state: after.lead_contact_state,
        converted_at: after.converted_at,
        note_saved,
        follow_up_task_id,
        follow_up_task_route: follow_up_task_id.map(|task_id| format!("/tasks?selected={task_id}")),
    })
    .into_response()
}

async fn create_lead_note(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LeadNoteRequest>,
) -> Response {
    if let Err(response) = require_saber_admin_csrf(&headers) {
        return response;
    }

    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_saber_admin_permission(&user, SaberAdminPermission::LeadUpdate) {
        return response;
    }

    if saber_admin_idempotency_key(&headers).is_err() {
        return api_error(StatusCode::BAD_REQUEST, "saber_admin_idempotency_required");
    }

    if !check_saber_admin_rate_limit(&state, &user, RateLimitTier::SavedViewMutation) {
        return api_error(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    }

    if let Err(error) = validate_lead_note_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let body = normalize_optional_text(request.body.as_deref()).unwrap_or_default();
    let note = match sqlx::query_as::<_, LeadNote>(LEAD_NOTE_INSERT_SQL)
        .bind(Uuid::new_v4())
        .bind(id)
        .bind(&body)
        .bind(user.id)
        .fetch_optional(db)
        .await
    {
        Ok(Some(note)) => note,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "saber_admin_lead_note_create_failed",
            )
        }
    };

    let correlation_id = correlation_id_for_request(&headers);
    let audit = SearchAuditEvent::new(
        Some(user.id),
        None,
        "saber_admin",
        lead_note_audit_filters(&request),
        1,
        0,
    )
    .for_company(Some("Saber Tech"))
    .with_route(LEAD_NOTE_AUDIT_ROUTE)
    .with_operation("saber_admin_lead_note_create")
    .with_record(Some("saber_admin_lead"), Some(&id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(Some(&correlation_id));

    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saber_admin_lead_note_audit_failed",
        );
    }

    Json(LeadNoteResponse { lead_id: id, note }).into_response()
}

async fn schedule_lead_follow_up(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LeadFollowUpScheduleRequest>,
) -> Response {
    if let Err(response) = require_saber_admin_csrf(&headers) {
        return response;
    }

    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_saber_admin_permission(&user, SaberAdminPermission::LeadUpdate) {
        return response;
    }

    if saber_admin_idempotency_key(&headers).is_err() {
        return api_error(StatusCode::BAD_REQUEST, "saber_admin_idempotency_required");
    }

    if !check_saber_admin_rate_limit(&state, &user, RateLimitTier::SavedViewMutation) {
        return api_error(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    }

    if let Err(error) = validate_lead_follow_up_schedule_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let before = match sqlx::query_as::<_, LeadWorkflowSnapshot>(LEAD_WORKFLOW_SNAPSHOT_SQL)
        .bind(id)
        .fetch_optional(db)
        .await
    {
        Ok(Some(before)) => before,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "saber_admin_follow_up_lookup_failed",
            )
        }
    };

    if before.do_not_contact || before.lead_status == "suppressed" {
        return api_error(StatusCode::FORBIDDEN, "saber_admin_follow_up_suppressed");
    }

    if !request.allow_duplicate.unwrap_or(false) {
        match sqlx::query_scalar::<_, i64>(LEAD_FOLLOW_UP_ACTIVE_DUPLICATE_SQL)
            .bind(id)
            .fetch_one(db)
            .await
        {
            Ok(count) if count > 0 => {
                return api_error(
                    StatusCode::CONFLICT,
                    "saber_admin_follow_up_duplicate_active",
                )
            }
            Ok(_) => {}
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "saber_admin_follow_up_duplicate_check_failed",
                )
            }
        }
    }

    let owner = normalize_optional_text(request.owner.as_deref()).unwrap_or_default();
    let due_at_text = normalize_optional_text(request.due_at.as_deref()).unwrap_or_default();
    let due_at = match parse_utc_datetime(&due_at_text) {
        Ok(value) => value,
        Err(_) => {
            return api_error(
                StatusCode::BAD_REQUEST,
                "saber_admin_follow_up_due_at_invalid",
            )
        }
    };
    let priority = normalize_follow_up_priority(request.priority.as_deref()).unwrap_or("normal");
    let reminder_state =
        normalize_follow_up_reminder_state(request.reminder_state.as_deref()).unwrap_or("enabled");
    let owner_user_id = match saber_admin_follow_up_owner_user_id(db, &owner).await {
        Ok(owner_user_id) => owner_user_id,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "saber_admin_follow_up_owner_lookup_failed",
            )
        }
    };

    let after = match sqlx::query_as::<_, LeadWorkflowSnapshot>(LEAD_FOLLOW_UP_LEAD_UPDATE_SQL)
        .bind(id)
        .bind(&owner)
        .bind(due_at)
        .fetch_one(db)
        .await
    {
        Ok(after) => after,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "saber_admin_follow_up_lead_update_failed",
            )
        }
    };

    let follow_up = match sqlx::query_as::<_, LeadFollowUpTask>(LEAD_FOLLOW_UP_SCHEDULE_SQL)
        .bind(Uuid::new_v4())
        .bind("Saber Tech")
        .bind(id)
        .bind(owner_user_id)
        .bind(due_at)
        .bind(priority)
        .bind(user.id)
        .bind(&owner)
        .bind(reminder_state)
        .fetch_one(db)
        .await
    {
        Ok(follow_up) => follow_up,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "saber_admin_follow_up_create_failed",
            )
        }
    };

    let correlation_id = correlation_id_for_request(&headers);
    if sqlx::query(LEAD_WORKFLOW_EVENT_SQL)
        .bind(Uuid::new_v4())
        .bind(id)
        .bind(user.id)
        .bind("follow_up_scheduled")
        .bind(format!("Follow-up scheduled for {owner}"))
        .bind(serde_json::to_value(&before).unwrap_or_default())
        .bind(serde_json::to_value(&after).unwrap_or_default())
        .bind(follow_up.id)
        .bind(&correlation_id)
        .execute(db)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saber_admin_follow_up_event_failed",
        );
    }

    let audit = SearchAuditEvent::new(
        Some(user.id),
        None,
        "saber_admin",
        lead_follow_up_audit_filters(
            "scheduled",
            Some(&owner),
            Some(priority),
            Some(reminder_state),
            None,
            request.allow_duplicate.unwrap_or(false),
        ),
        1,
        0,
    )
    .for_company(Some("Saber Tech"))
    .with_route(LEAD_FOLLOW_UP_SCHEDULE_AUDIT_ROUTE)
    .with_operation("saber_admin_follow_up_schedule")
    .with_record(Some("saber_admin_lead"), Some(&id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(Some(&correlation_id));

    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saber_admin_follow_up_audit_failed",
        );
    }

    Json(LeadFollowUpResponse {
        lead_id: id,
        follow_up,
    })
    .into_response()
}

async fn complete_lead_follow_up(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, task_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<LeadFollowUpCompleteRequest>,
) -> Response {
    if let Err(response) = require_saber_admin_csrf(&headers) {
        return response;
    }

    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_saber_admin_permission(&user, SaberAdminPermission::LeadUpdate) {
        return response;
    }

    if saber_admin_idempotency_key(&headers).is_err() {
        return api_error(StatusCode::BAD_REQUEST, "saber_admin_idempotency_required");
    }

    if !check_saber_admin_rate_limit(&state, &user, RateLimitTier::SavedViewMutation) {
        return api_error(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    }

    if let Err(error) = validate_lead_follow_up_complete_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let follow_up = match sqlx::query_as::<_, LeadFollowUpTask>(LEAD_FOLLOW_UP_COMPLETE_SQL)
        .bind(id)
        .bind(task_id)
        .fetch_optional(db)
        .await
    {
        Ok(Some(follow_up)) => follow_up,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "saber_admin_follow_up_complete_failed",
            )
        }
    };

    if sqlx::query(LEAD_FOLLOW_UP_RECALCULATE_LEAD_SQL)
        .bind(id)
        .execute(db)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saber_admin_follow_up_recalculate_failed",
        );
    }

    let outcome = normalize_optional_text(request.outcome.as_deref()).unwrap_or_default();
    let correlation_id = correlation_id_for_request(&headers);
    if sqlx::query(LEAD_WORKFLOW_EVENT_SQL)
        .bind(Uuid::new_v4())
        .bind(id)
        .bind(user.id)
        .bind("follow_up_completed")
        .bind(&outcome)
        .bind(serde_json::json!({ "task_id": task_id }))
        .bind(serde_json::json!({ "status": "completed" }))
        .bind(task_id)
        .bind(&correlation_id)
        .execute(db)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saber_admin_follow_up_event_failed",
        );
    }

    let audit = SearchAuditEvent::new(
        Some(user.id),
        None,
        "saber_admin",
        lead_follow_up_audit_filters(
            "completed",
            None,
            Some(&follow_up.priority),
            Some(&follow_up.reminder_state),
            Some(&outcome),
            false,
        ),
        1,
        0,
    )
    .for_company(Some("Saber Tech"))
    .with_route(LEAD_FOLLOW_UP_COMPLETE_AUDIT_ROUTE)
    .with_operation("saber_admin_follow_up_complete")
    .with_record(Some("saber_admin_lead"), Some(&id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(Some(&correlation_id));

    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saber_admin_follow_up_audit_failed",
        );
    }

    Json(LeadFollowUpResponse {
        lead_id: id,
        follow_up,
    })
    .into_response()
}

async fn create_lead_contact_event(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LeadContactEventRequest>,
) -> Response {
    if let Err(response) = require_saber_admin_csrf(&headers) {
        return response;
    }

    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_saber_admin_permission(&user, SaberAdminPermission::LeadUpdate) {
        return response;
    }

    if saber_admin_idempotency_key(&headers).is_err() {
        return api_error(StatusCode::BAD_REQUEST, "saber_admin_idempotency_required");
    }

    if !check_saber_admin_rate_limit(&state, &user, RateLimitTier::SavedViewMutation) {
        return api_error(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    }

    if let Err(error) = validate_lead_contact_event_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let Some(method) = normalize_contact_method(request.contact_method.as_deref()) else {
        return api_error(
            StatusCode::BAD_REQUEST,
            "saber_admin_contact_method_invalid",
        );
    };
    let Some(contacted_at_text) = normalize_optional_text(request.contacted_at.as_deref()) else {
        return api_error(StatusCode::BAD_REQUEST, "saber_admin_contacted_at_required");
    };
    let contacted_at = match parse_utc_datetime(&contacted_at_text) {
        Ok(value) => value,
        Err(_) => return api_error(StatusCode::BAD_REQUEST, "saber_admin_contacted_at_invalid"),
    };
    let outcome = normalize_optional_text(request.outcome.as_deref()).unwrap_or_default();
    let contacted_by = normalize_optional_text(request.contacted_by.as_deref())
        .unwrap_or_else(|| user.display_name.clone());
    let note_body = normalize_optional_text(request.note_body.as_deref()).unwrap_or_default();
    let correlation_id = correlation_id_for_request(&headers);

    let event = match sqlx::query_as::<_, LeadContactEvent>(LEAD_CONTACT_EVENT_INSERT_SQL)
        .bind(Uuid::new_v4())
        .bind(id)
        .bind(&method)
        .bind(contacted_at)
        .bind(&outcome)
        .bind(&contacted_by)
        .bind(&note_body)
        .bind(user.id)
        .bind(&correlation_id)
        .fetch_optional(db)
        .await
    {
        Ok(Some(event)) => event,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "saber_admin_contact_event_create_failed",
            )
        }
    };

    let audit = SearchAuditEvent::new(
        Some(user.id),
        None,
        "saber_admin",
        lead_contact_event_audit_filters(&request, &method, contacted_at),
        1,
        0,
    )
    .for_company(Some("Saber Tech"))
    .with_route(LEAD_CONTACT_EVENT_AUDIT_ROUTE)
    .with_operation("saber_admin_lead_contact_event_create")
    .with_record(Some("saber_admin_lead"), Some(&id.to_string()))
    .with_source("saber_tms")
    .with_correlation_id(Some(&correlation_id));

    if write_search_audit(db, audit).await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "saber_admin_contact_event_audit_failed",
        );
    }

    Json(LeadContactEventResponse { lead_id: id, event }).into_response()
}

async fn fetch_leads(
    db: &sqlx::PgPool,
    filters: &LeadListFilters,
) -> Result<LeadListPage, sqlx::Error> {
    let limit = filters.limit.unwrap_or(50).clamp(1, 100);
    let cursor = filters.cursor.unwrap_or(0).clamp(0, 10_000);
    let sort = lead_list_sort(filters.sort.as_deref());
    let query_exact =
        normalize_optional_text(filters.q.as_deref()).map(|value| value.to_lowercase());
    let query_digits = filters
        .q
        .as_deref()
        .and_then(normalize_admin_lead_search_digits);
    let query_text = filters
        .q
        .as_deref()
        .and_then(normalize_admin_lead_search_text);
    let source = normalize_saber_admin_lead_source_filter(filters.source.as_deref());
    let mut records = sqlx::query_as::<_, LeadListRecord>(LEAD_LIST_SQL)
        .bind(filters.trial_status.as_deref())
        .bind(filters.company.as_deref())
        .bind(filters.owner.as_deref())
        .bind(filters.date_from.as_deref())
        .bind(filters.date_to.as_deref())
        .bind(filters.status.as_deref())
        .bind(limit + 1)
        .bind(query_exact.as_deref())
        .bind(sort)
        .bind(cursor)
        .bind(query_digits.as_deref())
        .bind(query_text.as_deref())
        .bind(source.as_deref())
        .fetch_all(db)
        .await?;
    let next_cursor = if records.len() > limit as usize {
        records.truncate(limit as usize);
        Some((cursor + limit).to_string())
    } else {
        None
    };

    Ok(LeadListPage {
        records,
        next_cursor,
    })
}

async fn fetch_lead_detail(
    db: &sqlx::PgPool,
    id: Uuid,
) -> Result<Option<LeadDetailResponse>, sqlx::Error> {
    let Some(record) = sqlx::query_as::<_, LeadListRecord>(LEAD_DETAIL_SQL)
        .bind(id)
        .fetch_optional(db)
        .await?
    else {
        return Ok(None);
    };

    let metadata = sqlx::query_as::<_, LeadMetadataRow>(LEAD_METADATA_SQL)
        .bind(id)
        .fetch_one(db)
        .await?;
    let notes = sqlx::query_as::<_, LeadNote>(LEAD_NOTES_SQL)
        .bind(id)
        .fetch_all(db)
        .await?;
    let contact_events = sqlx::query_as::<_, LeadContactEvent>(LEAD_CONTACT_EVENTS_SQL)
        .bind(id)
        .fetch_all(db)
        .await?;
    let follow_up_tasks = sqlx::query_as::<_, LeadFollowUpTask>(LEAD_FOLLOW_UP_TASKS_SQL)
        .bind(id)
        .fetch_all(db)
        .await?;
    let workflow_activity =
        sqlx::query_as::<_, LeadWorkflowActivityRow>(LEAD_WORKFLOW_ACTIVITY_SQL)
            .bind(id)
            .fetch_all(db)
            .await?;
    let usage_summary = fetch_lead_usage(db, id)
        .await?
        .unwrap_or_else(empty_lead_usage_summary);

    Ok(Some(lead_detail_response(
        record,
        metadata,
        usage_summary,
        notes,
        contact_events,
        follow_up_tasks,
        workflow_activity,
    )))
}

async fn fetch_lead_usage(
    db: &sqlx::PgPool,
    id: Uuid,
) -> Result<Option<LeadUsageSummary>, sqlx::Error> {
    sqlx::query_as::<_, LeadUsageRow>(LEAD_USAGE_SQL)
        .bind(id)
        .fetch_optional(db)
        .await
        .map(|row| row.map(|row| lead_usage_summary(row, Utc::now())))
}

async fn fetch_lead_export_records(
    db: &sqlx::PgPool,
    filters: &LeadListFilters,
) -> Result<Vec<LeadExportRecord>, sqlx::Error> {
    let limit = filters.limit.unwrap_or(500).clamp(1, 1000);
    let query_exact =
        normalize_optional_text(filters.q.as_deref()).map(|value| value.to_lowercase());
    let query_digits = filters
        .q
        .as_deref()
        .and_then(normalize_admin_lead_search_digits);
    let query_text = filters
        .q
        .as_deref()
        .and_then(normalize_admin_lead_search_text);
    let source = normalize_saber_admin_lead_source_filter(filters.source.as_deref());
    sqlx::query_as::<_, LeadExportRecord>(LEAD_EXPORT_SQL)
        .bind(filters.trial_status.as_deref())
        .bind(filters.company.as_deref())
        .bind(filters.owner.as_deref())
        .bind(filters.date_from.as_deref())
        .bind(filters.date_to.as_deref())
        .bind(filters.status.as_deref())
        .bind(limit)
        .bind(query_exact.as_deref())
        .bind(query_digits.as_deref())
        .bind(query_text.as_deref())
        .bind(source.as_deref())
        .fetch_all(db)
        .await
}

async fn fetch_saber_admin_audit(
    db: &sqlx::PgPool,
    filters: &SaberAdminAuditFilters,
) -> Result<Vec<SaberAdminAuditRecord>, sqlx::Error> {
    let limit = filters.limit.unwrap_or(100).clamp(1, 500);
    sqlx::query_as::<_, SaberAdminAuditRecord>(SABER_ADMIN_AUDIT_TRAIL_SQL)
        .bind(filters.lead_id.as_deref())
        .bind(filters.actor.as_deref())
        .bind(filters.route.as_deref())
        .bind(filters.operation.as_deref())
        .bind(filters.date_from.as_deref())
        .bind(filters.date_to.as_deref())
        .bind(limit)
        .fetch_all(db)
        .await
}

fn lead_list_sort(value: Option<&str>) -> &'static str {
    match value.unwrap_or("signup_desc").trim() {
        "signup_asc" => "signup_asc",
        "follow_up_asc" => "follow_up_asc",
        "follow_up_desc" => "follow_up_desc",
        "company_asc" => "company_asc",
        "owner_asc" => "owner_asc",
        "status_asc" => "status_asc",
        _ => "signup_desc",
    }
}

fn lead_export_response(filters: &LeadListFilters, records: &[LeadExportRecord]) -> Response {
    let metadata = lead_export_file_metadata(
        filters.format.as_deref().unwrap_or("csv"),
        filters.reason.as_deref().unwrap_or("export"),
    );
    let body = match metadata.format {
        "excel" => format!("\u{feff}{}", lead_export_csv(records)),
        _ => lead_export_csv(records),
    };
    let disposition = format!("attachment; filename=\"{}\"", metadata.filename);
    let mut response = body.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static(metadata.content_type),
    );
    if let Ok(value) = header::HeaderValue::from_str(&disposition) {
        response
            .headers_mut()
            .insert(header::CONTENT_DISPOSITION, value);
    }
    response
}

fn lead_export_file_metadata(format: &str, reason: &str) -> LeadExportFileMetadata {
    let format = match format.trim().to_ascii_lowercase().as_str() {
        "excel" | "xls" | "xlsx" => "excel",
        _ => "csv",
    };
    let reason_slug = safe_lead_export_slug(reason);
    let suffix = if reason_slug.is_empty() {
        "export".to_string()
    } else {
        reason_slug
    };
    let extension = if format == "excel" { "xls" } else { "csv" };
    let content_type = if format == "excel" {
        "application/vnd.ms-excel; charset=utf-8"
    } else {
        "text/csv; charset=utf-8"
    };

    LeadExportFileMetadata {
        filename: format!("saber-admin-leads-{suffix}.{extension}"),
        content_type,
        format,
    }
}

fn safe_lead_export_slug(value: &str) -> String {
    let mut safe = value
        .trim()
        .chars()
        .filter_map(|ch| {
            if ch.is_ascii_alphanumeric() {
                Some(ch.to_ascii_lowercase())
            } else if matches!(ch, '-' | '_' | ' ' | '.') {
                Some('-')
            } else {
                None
            }
        })
        .collect::<String>();
    while safe.contains("--") {
        safe = safe.replace("--", "-");
    }
    safe.trim_matches('-').chars().take(48).collect()
}

fn lead_export_headers() -> Vec<&'static str> {
    vec![
        "Name",
        "Email",
        "Phone",
        "Company",
        "Role",
        "Signup Time",
        "Trial Status",
        "Pipeline Stage",
        "Contact State",
        "Lead Owner",
        "Follow-up Date",
        "Lead Source",
        "Hot Lead State",
        "Usage Summary",
    ]
}

fn lead_export_plain_label(value: &str) -> String {
    let normalized = value.trim().replace(['_', '-'], " ");
    if normalized.is_empty() {
        return String::new();
    }
    let mut chars = normalized.chars();
    match chars.next() {
        Some(first) => format!(
            "{}{}",
            first.to_uppercase(),
            chars.as_str().to_ascii_lowercase()
        ),
        None => String::new(),
    }
}

fn lead_export_status_label(record: &LeadExportRecord) -> String {
    let normalized = record
        .lead_status
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_");
    lead_pipeline_stage_label(&normalized).to_string()
}

fn lead_export_contact_label(value: &str) -> String {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "contacted" => "Contacted".to_string(),
        "uncontacted" => "Uncontacted".to_string(),
        "do_not_contact" | "suppressed" => "Do not contact".to_string(),
        other => lead_export_plain_label(other),
    }
}

fn lead_export_priority_label(value: &str) -> String {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "hot" => "Hot".to_string(),
        "won" | "converted" => "Won".to_string(),
        "lost" | "not_a_fit" | "disqualified" => "Lost".to_string(),
        "do_not_contact" | "suppressed" => "Do Not Contact".to_string(),
        _ => "New".to_string(),
    }
}

fn lead_export_source_label(value: &str) -> String {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "website" => "Website".to_string(),
        "referral" => "Referral".to_string(),
        "campaign" => "Campaign".to_string(),
        "direct" => "Direct".to_string(),
        "internal_demo" => "Internal demo".to_string(),
        _ => "Unknown".to_string(),
    }
}

fn lead_export_csv(records: &[LeadExportRecord]) -> String {
    let mut output = vec![lead_export_headers().join(",")];
    for record in records {
        output.push(
            [
                lead_export_csv_cell(&record.display_name),
                lead_export_csv_cell(&record.submitted_email),
                lead_export_csv_cell(record.submitted_phone.as_deref().unwrap_or_default()),
                lead_export_csv_cell(&record.company_name),
                lead_export_csv_cell(record.role_title.as_deref().unwrap_or_default()),
                lead_export_csv_cell(&record.signup_time.to_rfc3339()),
                lead_export_csv_cell(&lead_export_plain_label(&record.trial_status)),
                lead_export_csv_cell(&lead_export_status_label(record)),
                lead_export_csv_cell(&lead_export_contact_label(&record.lead_contact_state)),
                lead_export_csv_cell(record.lead_owner.as_deref().unwrap_or_default()),
                lead_export_csv_cell(
                    &record
                        .follow_up_at
                        .map(|value| value.to_rfc3339())
                        .unwrap_or_default(),
                ),
                lead_export_csv_cell(&lead_export_source_label(&record.lead_source)),
                lead_export_csv_cell(&lead_export_priority_label(&record.hot_lead_state)),
                lead_export_csv_cell(&lead_export_usage_summary(record)),
            ]
            .join(","),
        );
    }
    output.join("\n") + "\n"
}

fn lead_export_usage_summary(record: &LeadExportRecord) -> String {
    format!(
        "Loads {}; Documents {}; Searches {}; Invites {}",
        record.load_created_count,
        record.document_generated_count,
        record.search_use_count,
        record.invite_count
    )
}

fn lead_export_csv_cell(value: &str) -> String {
    let mut raw = value.replace("\r\n", "\n").replace('\r', "\n");
    if matches!(raw.trim_start().chars().next(), Some('=' | '+' | '-' | '@')) {
        raw = format!("'{raw}");
    }
    if raw.contains(',') || raw.contains('"') || raw.contains('\n') {
        format!("\"{}\"", raw.replace('"', "\"\""))
    } else {
        raw
    }
}

fn lead_export_audit_filters(filters: &LeadListFilters, reason: &str) -> serde_json::Value {
    serde_json::json!({
        "status": normalize_optional_text(filters.status.as_deref()),
        "trial_status": normalize_optional_text(filters.trial_status.as_deref()),
        "source": normalize_saber_admin_lead_source_filter(filters.source.as_deref()),
        "company_filter_present": filters.company.as_deref().is_some_and(|value| !value.trim().is_empty()),
        "owner_filter_present": filters.owner.as_deref().is_some_and(|value| !value.trim().is_empty()),
        "date_from": normalize_optional_text(filters.date_from.as_deref()),
        "date_to": normalize_optional_text(filters.date_to.as_deref()),
        "format": normalize_optional_text(filters.format.as_deref()).unwrap_or_else(|| "csv".to_string()),
        "reason": reason,
        "row_limit": filters.limit.unwrap_or(500).clamp(1, 1000),
        "redaction": "saber_admin_lead_export_safe",
    })
}

fn lead_detail_response(
    record: LeadListRecord,
    metadata: LeadMetadataRow,
    usage_summary: LeadUsageSummary,
    notes: Vec<LeadNote>,
    contact_events: Vec<LeadContactEvent>,
    follow_up_tasks: Vec<LeadFollowUpTask>,
    workflow_activity: Vec<LeadWorkflowActivityRow>,
) -> LeadDetailResponse {
    let mut activity = vec![LeadActivityItem {
        label: "Registered".to_string(),
        occurred_at: record.signup_time,
    }];
    activity.extend(workflow_activity.into_iter().map(|event| LeadActivityItem {
        label: format!(
            "{}: {}",
            workflow_event_label(&event.event_type),
            event.reason
        ),
        occurred_at: event.created_at,
    }));
    activity.extend(contact_events.iter().map(|event| LeadActivityItem {
        label: format!(
            "{}: {}",
            contact_method_label(&event.contact_method),
            event.outcome
        ),
        occurred_at: event.contacted_at,
    }));
    activity.sort_by(|left, right| right.occurred_at.cmp(&left.occurred_at));

    LeadDetailResponse {
        activity,
        usage_summary,
        notes,
        contact_events,
        follow_up_tasks,
        conversion_state: if record.trial_status == "trial_created" {
            "trial".to_string()
        } else {
            "unconverted".to_string()
        },
        metadata: LeadDetailMetadata {
            source_route: metadata.source_route,
            lead_source: metadata.lead_source,
            privacy_policy_version: metadata.privacy_policy_version,
            marketing_contact_consent: metadata.marketing_contact_consent,
            phone_contact_consent: metadata.phone_contact_consent,
            do_not_contact: metadata.do_not_contact,
            suppression_reason: metadata.suppression_reason,
            suppressed_at: metadata.suppressed_at,
            retention_classification: metadata.retention_classification,
        },
        record,
    }
}

fn workflow_event_label(event_type: &str) -> &'static str {
    match event_type.trim() {
        "contacted" => "Contacted",
        "demo_scheduled" => "Demo scheduled",
        "proposal_sent" => "Proposal sent",
        "won" | "converted" => "Won",
        "lost" | "not_a_fit" => "Lost",
        "do_not_contact" => "Do not contact",
        "suppressed" => "Suppressed",
        "follow_up_task_created" => "Follow-up task",
        "lead_status_updated" => "Status updated",
        _ => "Workflow updated",
    }
}

fn empty_lead_usage_summary() -> LeadUsageSummary {
    LeadUsageSummary {
        account_created: false,
        last_login: None,
        repeated_signup_count: 0,
        repeated_login_count: 0,
        modules_visited: Vec::new(),
        load_created_count: 0,
        document_generated_count: 0,
        search_use_count: 0,
        invite_count: 0,
        hot_lead_signals: Vec::new(),
        hot_lead_reasons: Vec::new(),
    }
}

fn lead_usage_summary(row: LeadUsageRow, now: DateTime<Utc>) -> LeadUsageSummary {
    let mut signals = Vec::new();
    let mut reasons = Vec::new();

    if row
        .trial_expires_at
        .is_some_and(|trial_expires_at| trial_expires_at > now)
    {
        signals.push("active_trial".to_string());
        reasons.push("Trial account activated".to_string());
    }
    if row.load_created_count > 0 {
        signals.push("created_first_load".to_string());
        reasons.push("Created a load".to_string());
    }
    if row.document_generated_count > 0 {
        signals.push("generated_first_document".to_string());
        reasons.push("Generated documents".to_string());
    }
    if row.search_use_count > 0 {
        signals.push("used_search".to_string());
        reasons.push("Used search".to_string());
    }
    if row.invite_count > 0 {
        signals.push("invited_users".to_string());
        reasons.push("Invited team members".to_string());
    }
    if row.repeated_login_count > 1 {
        signals.push("repeated_logins".to_string());
        reasons.push("Logged in multiple times".to_string());
    }
    if row.repeated_signup_count > 1 {
        signals.push("repeat_signup".to_string());
        reasons.push("Repeated signup activity".to_string());
    }
    if row.company_info_complete {
        signals.push("company_profile_complete".to_string());
        reasons.push("Company profile complete".to_string());
    }
    if row.executive_title_signal {
        signals.push("executive_role".to_string());
        reasons.push("Executive or owner role".to_string());
    }

    LeadUsageSummary {
        account_created: row.account_created,
        last_login: row.last_login,
        repeated_signup_count: row.repeated_signup_count,
        repeated_login_count: row.repeated_login_count,
        modules_visited: row.modules_visited,
        load_created_count: row.load_created_count,
        document_generated_count: row.document_generated_count,
        search_use_count: row.search_use_count,
        invite_count: row.invite_count,
        hot_lead_signals: signals,
        hot_lead_reasons: reasons,
    }
}

fn require_saber_admin_csrf(headers: &HeaderMap) -> Result<(), Response> {
    headers
        .get(SABER_ADMIN_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| *value == SABER_ADMIN_CSRF_TOKEN)
        .map(|_| ())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "saber_admin_csrf_required"))
}

fn validate_lead_workflow_request(request: &LeadWorkflowRequest) -> Result<(), &'static str> {
    let has_change = request
        .lead_owner
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
        || request
            .lead_status
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
        || request
            .follow_up_at
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
        || request
            .internal_note
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
        || request.mark_contacted.unwrap_or(false)
        || request.mark_converted.unwrap_or(false)
        || request.mark_do_not_contact.unwrap_or(false)
        || request.clear_do_not_contact.unwrap_or(false)
        || request
            .suppression_reason
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
        || request.create_follow_up_task.unwrap_or(false);

    if !has_change {
        return Err("saber_admin_lead_workflow_change_required");
    }

    if request
        .lead_status
        .as_deref()
        .and_then(|value| normalize_lead_status(Some(value)))
        .is_none()
        && request
            .lead_status
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
    {
        return Err("saber_admin_lead_status_invalid");
    }

    if normalize_optional_text(request.reason.as_deref()).is_none() {
        return Err("saber_admin_lead_workflow_reason_required");
    }

    let normalized_status = normalize_lead_status(request.lead_status.as_deref());
    if request.create_follow_up_task.unwrap_or(false)
        && (request.mark_do_not_contact.unwrap_or(false)
            || normalized_status
                .as_deref()
                .is_some_and(lead_pipeline_stage_is_closed))
    {
        return Err("saber_admin_lead_closed_follow_up_blocked");
    }

    Ok(())
}

fn validate_lead_contact_event_request(
    request: &LeadContactEventRequest,
) -> Result<(), &'static str> {
    let Some(method) = normalize_optional_text(request.contact_method.as_deref()) else {
        return Err("saber_admin_contact_method_required");
    };
    if normalize_contact_method(Some(&method)).is_none() {
        return Err("saber_admin_contact_method_invalid");
    }
    let Some(contacted_at) = normalize_optional_text(request.contacted_at.as_deref()) else {
        return Err("saber_admin_contacted_at_required");
    };
    if parse_utc_datetime(&contacted_at).is_err() {
        return Err("saber_admin_contacted_at_invalid");
    }
    if normalize_optional_text(request.outcome.as_deref()).is_none() {
        return Err("saber_admin_contact_outcome_required");
    }
    if normalize_optional_text(request.note_body.as_deref()).is_none() {
        return Err("saber_admin_contact_note_required");
    }

    Ok(())
}

fn validate_lead_note_request(request: &LeadNoteRequest) -> Result<(), &'static str> {
    if normalize_optional_text(request.body.as_deref()).is_none() {
        return Err("saber_admin_lead_note_body_required");
    }

    Ok(())
}

fn validate_lead_follow_up_schedule_request(
    request: &LeadFollowUpScheduleRequest,
) -> Result<(), &'static str> {
    if normalize_optional_text(request.owner.as_deref()).is_none() {
        return Err("saber_admin_follow_up_owner_required");
    }
    let Some(due_at) = normalize_optional_text(request.due_at.as_deref()) else {
        return Err("saber_admin_follow_up_due_at_required");
    };
    if parse_utc_datetime(&due_at).is_err() {
        return Err("saber_admin_follow_up_due_at_invalid");
    }
    if normalize_follow_up_priority(request.priority.as_deref()).is_none() {
        return Err("saber_admin_follow_up_priority_invalid");
    }
    if normalize_follow_up_reminder_state(request.reminder_state.as_deref()).is_none() {
        return Err("saber_admin_follow_up_reminder_state_invalid");
    }

    Ok(())
}

fn validate_lead_follow_up_complete_request(
    request: &LeadFollowUpCompleteRequest,
) -> Result<(), &'static str> {
    if normalize_optional_text(request.outcome.as_deref()).is_none() {
        return Err("saber_admin_follow_up_outcome_required");
    }

    Ok(())
}

fn normalize_optional_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(512).collect())
}

fn normalize_admin_lead_search_digits(value: &str) -> Option<String> {
    let digits = value
        .chars()
        .filter(|character| character.is_ascii_digit())
        .collect::<String>();
    (!digits.is_empty()).then_some(digits)
}

fn normalize_admin_lead_search_text(value: &str) -> Option<String> {
    let normalized = value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    (!normalized.is_empty()).then_some(normalized)
}

fn normalize_saber_admin_lead_source_filter(value: Option<&str>) -> Option<String> {
    let value = value?.trim().to_ascii_lowercase().replace(['-', ' '], "_");
    match value.as_str() {
        "website" | "referral" | "campaign" | "direct" | "internal_demo" | "unknown" => Some(value),
        "internal demo" | "demo" | "internal" => Some("internal_demo".to_string()),
        _ => None,
    }
}

fn saber_admin_lead_source_from_route(source_route: &str) -> &'static str {
    let source = source_route.trim().to_ascii_lowercase();
    if source.is_empty() {
        return "unknown";
    }
    if source.contains("referral") || source.contains("ref=") {
        "referral"
    } else if source.contains("utm_")
        || source.contains("campaign")
        || source.contains("gclid")
        || source.contains("fbclid")
        || source.contains("msclkid")
    {
        "campaign"
    } else if source.contains("internal")
        || source.contains("demo")
        || source.contains("saber-admin")
    {
        "internal_demo"
    } else if source == "direct" || source == "/direct" {
        "direct"
    } else if source.starts_with('/') || source.starts_with("http") {
        "website"
    } else {
        "unknown"
    }
}

fn normalize_contact_method(value: Option<&str>) -> Option<String> {
    let value = value?.trim().to_ascii_lowercase();
    matches!(
        value.as_str(),
        "phone" | "email" | "meeting" | "text" | "demo" | "voicemail" | "no_answer"
    )
    .then_some(value)
}

fn normalize_follow_up_priority(value: Option<&str>) -> Option<&'static str> {
    match value?.trim().to_ascii_lowercase().as_str() {
        "low" => Some("low"),
        "normal" => Some("normal"),
        "high" => Some("high"),
        "urgent" => Some("urgent"),
        "critical" => Some("critical"),
        _ => None,
    }
}

fn normalize_follow_up_reminder_state(value: Option<&str>) -> Option<&'static str> {
    match value?.trim().to_ascii_lowercase().as_str() {
        "enabled" => Some("enabled"),
        "disabled" => Some("disabled"),
        "sent" => Some("sent"),
        "snoozed" => Some("snoozed"),
        _ => None,
    }
}

async fn saber_admin_follow_up_owner_user_id(
    db: &sqlx::PgPool,
    owner: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    if !owner.contains('@') {
        return Ok(None);
    }

    sqlx::query_scalar::<_, Uuid>(
        r#"
        select id
        from users
        where lower(email) = lower($1)
          and (
              company_name = 'Saber Tech'
              or exists (
                  select 1
                  from user_roles
                  join roles on roles.id = user_roles.role_id
                  where user_roles.user_id = users.id
                    and roles.name = 'sabertech_admin'
              )
          )
        limit 1
        "#,
    )
    .bind(owner)
    .fetch_optional(db)
    .await
}

fn contact_method_label(value: &str) -> &'static str {
    match value {
        "phone" => "Phone call",
        "email" => "Email",
        "meeting" => "Meeting",
        "text" => "Text",
        "demo" => "Demo",
        "voicemail" => "Voicemail",
        "no_answer" => "No answer",
        _ => "Contact",
    }
}

fn parse_utc_datetime(value: &str) -> Result<DateTime<Utc>, chrono::ParseError> {
    DateTime::parse_from_rfc3339(value).map(|value| value.with_timezone(&Utc))
}

fn normalize_lead_status(value: Option<&str>) -> Option<String> {
    let value = value?
        .trim()
        .to_ascii_lowercase()
        .replace('-', "_")
        .replace(' ', "_");
    match value.as_str() {
        "new" => Some("new".to_string()),
        "contacted" | "qualified" => Some("contacted".to_string()),
        "demo_scheduled" => Some("demo_scheduled".to_string()),
        "proposal_sent" => Some("proposal_sent".to_string()),
        "won" | "converted" => Some("won".to_string()),
        "lost" | "not_a_fit" | "disqualified" => Some("lost".to_string()),
        "do_not_contact" | "suppressed" => Some("do_not_contact".to_string()),
        _ => None,
    }
}

fn lead_pipeline_stage_label(value: &str) -> &'static str {
    match normalize_lead_status(Some(value)).as_deref() {
        Some("new") => "New",
        Some("contacted") => "Contacted",
        Some("demo_scheduled") => "Demo Scheduled",
        Some("proposal_sent") => "Proposal Sent",
        Some("won") => "Won",
        Some("lost") => "Lost",
        Some("do_not_contact") => "Do Not Contact",
        _ => "New",
    }
}

fn lead_pipeline_stage_is_closed(value: &str) -> bool {
    matches!(
        normalize_lead_status(Some(value)).as_deref(),
        Some("won" | "lost" | "do_not_contact")
    )
}

fn lead_retention_classification(
    do_not_contact: bool,
    converted_at: Option<DateTime<Utc>>,
    created_user_id: Option<Uuid>,
) -> &'static str {
    if do_not_contact {
        "suppressed_lead_retention"
    } else if converted_at.is_some() {
        "converted_customer_retention"
    } else if created_user_id.is_none() {
        "abandoned_trial_lead_retention"
    } else {
        "active_trial_lead_retention"
    }
}

fn workflow_event_type(request: &LeadWorkflowRequest) -> &'static str {
    if request.mark_converted.unwrap_or(false)
        || normalize_lead_status(request.lead_status.as_deref()).as_deref() == Some("won")
    {
        "won"
    } else if normalize_lead_status(request.lead_status.as_deref()).as_deref()
        == Some("demo_scheduled")
    {
        "demo_scheduled"
    } else if normalize_lead_status(request.lead_status.as_deref()).as_deref()
        == Some("proposal_sent")
    {
        "proposal_sent"
    } else if normalize_lead_status(request.lead_status.as_deref()).as_deref() == Some("lost") {
        "lost"
    } else if request.mark_do_not_contact.unwrap_or(false)
        || normalize_lead_status(request.lead_status.as_deref()).as_deref()
            == Some("do_not_contact")
    {
        "do_not_contact"
    } else if request.clear_do_not_contact.unwrap_or(false) {
        "suppression_cleared"
    } else if request.lead_status.as_deref().is_some_and(|value| {
        normalize_lead_status(Some(value)).is_some()
            && normalize_lead_status(Some(value)).as_deref() != Some("new")
    }) {
        "lead_status_updated"
    } else if request
        .lead_owner
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
    {
        "owner_assigned"
    } else if request.create_follow_up_task.unwrap_or(false) {
        "follow_up_task_created"
    } else {
        "updated"
    }
}

fn lead_workflow_audit_filters(
    before: &LeadWorkflowSnapshot,
    after: &LeadWorkflowSnapshot,
    reason: Option<&str>,
    internal_note: Option<&str>,
    task_requested: bool,
) -> serde_json::Value {
    serde_json::json!({
        "before": before,
        "after": after,
        "previous_stage": lead_pipeline_stage_label(&before.lead_status),
        "new_stage": lead_pipeline_stage_label(&after.lead_status),
        "previous_stage_key": normalize_lead_status(Some(&before.lead_status)),
        "new_stage_key": normalize_lead_status(Some(&after.lead_status)),
        "reason": normalize_optional_text(reason),
        "note_present": internal_note
            .map(str::trim)
            .is_some_and(|value| !value.is_empty()),
        "task_requested": task_requested,
        "owner_changed": before.lead_owner != after.lead_owner,
        "status_changed": before.lead_status != after.lead_status,
        "suppression_changed": before.do_not_contact != after.do_not_contact
            || before.suppression_reason != after.suppression_reason
            || before.suppressed_at != after.suppressed_at,
    })
}

fn lead_contact_event_audit_filters(
    request: &LeadContactEventRequest,
    contact_method: &str,
    contacted_at: DateTime<Utc>,
) -> serde_json::Value {
    serde_json::json!({
        "contact_method": contact_method,
        "contacted_at": contacted_at,
        "outcome": normalize_optional_text(request.outcome.as_deref()),
        "contacted_by_present": request
            .contacted_by
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty()),
        "note_present": request
            .note_body
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty()),
    })
}

fn lead_note_audit_filters(request: &LeadNoteRequest) -> serde_json::Value {
    let normalized = normalize_optional_text(request.body.as_deref());
    serde_json::json!({
        "note_present": normalized.is_some(),
        "note_length": normalized.as_deref().map(str::len).unwrap_or_default(),
    })
}

fn lead_follow_up_audit_filters(
    action: &str,
    owner: Option<&str>,
    priority: Option<&str>,
    reminder_state: Option<&str>,
    outcome: Option<&str>,
    duplicate_confirmed: bool,
) -> serde_json::Value {
    serde_json::json!({
        "action": action,
        "owner": normalize_optional_text(owner),
        "priority": priority.and_then(|value| normalize_follow_up_priority(Some(value))),
        "reminder_state": reminder_state
            .and_then(|value| normalize_follow_up_reminder_state(Some(value))),
        "outcome_present": outcome
            .map(str::trim)
            .is_some_and(|value| !value.is_empty()),
        "duplicate_confirmed": duplicate_confirmed,
    })
}

#[derive(Debug, FromRow)]
struct LeadMetadataRow {
    source_route: String,
    lead_source: String,
    privacy_policy_version: Option<String>,
    marketing_contact_consent: bool,
    phone_contact_consent: bool,
    do_not_contact: bool,
    suppression_reason: Option<String>,
    suppressed_at: Option<DateTime<Utc>>,
    retention_classification: String,
}

#[derive(Debug, FromRow)]
struct LeadUsageRow {
    account_created: bool,
    last_login: Option<DateTime<Utc>>,
    trial_expires_at: Option<DateTime<Utc>>,
    repeated_signup_count: i64,
    repeated_login_count: i64,
    modules_visited: Vec<String>,
    load_created_count: i64,
    document_generated_count: i64,
    search_use_count: i64,
    invite_count: i64,
    company_info_complete: bool,
    executive_title_signal: bool,
}

const LEAD_LIST_SQL: &str = r#"
    select
        leads.id,
        leads.display_name,
        leads.submitted_email,
        leads.submitted_phone,
        leads.company_name,
        leads.role_title,
        leads.created_at as signup_time,
        leads.trial_status,
        (
            select max(user_sessions.created_at)
            from user_sessions
            where user_sessions.user_id = leads.created_user_id
        ) as last_login,
        case
            when users.disabled = true then 'disabled'
            when leads.created_user_id is not null then 'active'
            else 'lead'
        end as account_status,
        leads.lead_owner,
        leads.lead_status,
        leads.lead_contact_state,
        leads.contacted_at,
        leads.follow_up_at,
        leads.converted_at,
        leads.do_not_contact,
        case
            when leads.converted_at is not null then 'Converted'
            when users.trial_expires_at > now()
                 and leads.created_user_id is not null
                 and (
                    exists (
                        select 1 from loads
                        where loads.company_name = leads.company_name
                          and loads.created_at >= leads.created_at
                        limit 1
                    )
                    or exists (
                        select 1 from documents
                        where documents.company_name = leads.company_name
                          and documents.created_at >= leads.created_at
                        limit 1
                    )
                    or exists (
                        select 1 from users company_users
                        where company_users.company_name = leads.company_name
                          and company_users.created_at >= leads.created_at
                          and (leads.created_user_id is null or company_users.id <> leads.created_user_id)
                        limit 1
                    )
                    or lower(coalesce(leads.role_title, '')) like any (array['%owner%', '%president%', '%ceo%', '%chief%', '%executive%', '%founder%', '%partner%'])
                 ) then 'Hot'
            when exists (
                select 1
                from loads
                where loads.company_name = leads.company_name
                  and loads.created_at >= leads.created_at
                limit 1
            ) then 'Hot'
            when exists (
                select 1
                from documents
                where documents.company_name = leads.company_name
                  and documents.created_at >= leads.created_at
                limit 1
            ) then 'Hot'
            when exists (
                select 1
                from search_audit_log
                where search_audit_log.user_id = leads.created_user_id
                limit 1
            ) then 'Warm'
            when leads.submitted_email <> ''
                 and leads.company_name <> ''
                 and coalesce(leads.submitted_phone, '') <> ''
                 and coalesce(leads.role_title, '') <> '' then 'Warm'
            when leads.created_user_id is not null then 'Active Trial'
            when leads.lead_contact_state = 'contacted' then 'Warm'
            else 'New'
        end as hot_lead_state,
        case
            when lower(coalesce(leads.source_route, '')) like '%referral%' or lower(coalesce(leads.source_route, '')) like '%ref=%' then 'referral'
            when lower(coalesce(leads.source_route, '')) like '%utm_%' or lower(coalesce(leads.source_route, '')) like '%campaign%' or lower(coalesce(leads.source_route, '')) like '%gclid%' or lower(coalesce(leads.source_route, '')) like '%fbclid%' or lower(coalesce(leads.source_route, '')) like '%msclkid%' then 'campaign'
            when lower(coalesce(leads.source_route, '')) like '%internal%' or lower(coalesce(leads.source_route, '')) like '%demo%' or lower(coalesce(leads.source_route, '')) like '%saber-admin%' then 'internal_demo'
            when lower(coalesce(leads.source_route, '')) in ('direct', '/direct') then 'direct'
            when coalesce(leads.source_route, '') = '' then 'unknown'
            when lower(coalesce(leads.source_route, '')) like '/%' or lower(coalesce(leads.source_route, '')) like 'http%' then 'website'
            else 'unknown'
        end as lead_source
    from saber_admin_trial_leads leads
    left join users on users.id = leads.created_user_id
    where ($1::text is null or leads.trial_status = $1)
      and ($2::text is null or leads.normalized_company_name like '%' || lower(trim($2)) || '%')
      and ($3::text is null or lower(coalesce(leads.lead_owner, '')) like '%' || lower(trim($3)) || '%')
      and ($4::text is null or leads.created_at >= $4::timestamptz)
      and ($5::text is null or leads.created_at < $5::timestamptz)
      and (
          $6::text is null
          or $6::text = 'all'
          or ($6::text = 'new' and leads.trial_status = 'trial_created')
          or ($6::text = 'active_trials' and leads.created_user_id is not null)
          or ($6::text = 'expired_trials' and users.trial_expires_at < now())
          or ($6::text = 'converted_accounts' and leads.converted_at is not null)
          or ($6::text in ('won', 'converted') and (leads.lead_status in ('won', 'converted') or leads.converted_at is not null))
          or ($6::text = 'lost' and leads.lead_status in ('lost', 'not_a_fit', 'disqualified'))
          or ($6::text = 'demo_scheduled' and leads.lead_status = 'demo_scheduled')
          or ($6::text = 'proposal_sent' and leads.lead_status = 'proposal_sent')
          or ($6::text = 'contacted' and (leads.lead_contact_state = 'contacted' or leads.lead_status in ('contacted', 'qualified')))
          or ($6::text = 'uncontacted' and leads.lead_contact_state = 'uncontacted')
          or ($6::text = 'hot' and leads.converted_at is null and (
              exists (
                  select 1 from loads
                  where loads.company_name = leads.company_name
                    and loads.created_at >= leads.created_at
                  limit 1
              )
              or exists (
                  select 1 from documents
                  where documents.company_name = leads.company_name
                    and documents.created_at >= leads.created_at
                  limit 1
              )
              or exists (
                  select 1 from users company_users
                  where company_users.company_name = leads.company_name
                    and company_users.created_at >= leads.created_at
                    and (leads.created_user_id is null or company_users.id <> leads.created_user_id)
                  limit 1
              )
              or lower(coalesce(leads.role_title, '')) like any (array['%owner%', '%president%', '%ceo%', '%chief%', '%executive%', '%founder%', '%partner%'])
          ))
          or ($6::text = 'follow_up_due' and leads.follow_up_at <= now())
          or ($6::text = 'do_not_contact' and leads.do_not_contact = true)
      )
      and (
          $8::text is null
          or lower(leads.display_name) like '%' || lower(trim($8)) || '%'
          or leads.normalized_email like '%' || lower(trim($8)) || '%'
          or coalesce(leads.normalized_phone, '') like '%' || coalesce($11::text, lower(trim($8))) || '%'
          or leads.normalized_company_name like '%' || lower(trim($8)) || '%'
          or regexp_replace(leads.normalized_company_name, '[^a-z0-9]+', ' ', 'g') like '%' || $12::text || '%'
          or regexp_replace(lower(leads.display_name), '[^a-z0-9]+', ' ', 'g') like '%' || $12::text || '%'
          or lower(coalesce(leads.role_title, '')) like '%' || lower(trim($8)) || '%'
          or lower(coalesce(leads.lead_owner, '')) like '%' || lower(trim($8)) || '%'
          or lower(coalesce(leads.source_route, '')) like '%' || lower(trim($8)) || '%'
          or regexp_replace(lower(coalesce(leads.source_route, '')), '[^a-z0-9]+', ' ', 'g') like '%' || $12::text || '%'
          or lower(coalesce(leads.trial_status, '')) like '%' || lower(trim($8)) || '%'
          or lower(coalesce(leads.lead_status, '')) like '%' || lower(trim($8)) || '%'
          or lower(coalesce(leads.lead_contact_state, '')) like '%' || lower(trim($8)) || '%'
      )
      and (
          $13::text is null
          or case
              when lower(coalesce(leads.source_route, '')) like '%referral%' or lower(coalesce(leads.source_route, '')) like '%ref=%' then 'referral'
              when lower(coalesce(leads.source_route, '')) like '%utm_%' or lower(coalesce(leads.source_route, '')) like '%campaign%' or lower(coalesce(leads.source_route, '')) like '%gclid%' or lower(coalesce(leads.source_route, '')) like '%fbclid%' or lower(coalesce(leads.source_route, '')) like '%msclkid%' then 'campaign'
              when lower(coalesce(leads.source_route, '')) like '%internal%' or lower(coalesce(leads.source_route, '')) like '%demo%' or lower(coalesce(leads.source_route, '')) like '%saber-admin%' then 'internal_demo'
              when lower(coalesce(leads.source_route, '')) in ('direct', '/direct') then 'direct'
              when coalesce(leads.source_route, '') = '' then 'unknown'
              when lower(coalesce(leads.source_route, '')) like '/%' or lower(coalesce(leads.source_route, '')) like 'http%' then 'website'
              else 'unknown'
          end = $13::text
      )
    order by
        case
            when $8::text is not null and lower(leads.display_name) = lower(trim($8)) then 0
            when $8::text is not null and leads.normalized_email = lower(trim($8)) then 1
            when $11::text is not null and coalesce(leads.normalized_phone, '') = $11::text then 2
            when $12::text is not null and regexp_replace(leads.normalized_company_name, '[^a-z0-9]+', ' ', 'g') = $12::text then 3
            when $8::text is not null and lower(coalesce(leads.lead_owner, '')) = lower(trim($8)) then 4
            else 9
        end asc,
        case when $9::text = 'follow_up_asc' then leads.follow_up_at end asc nulls last,
        case when $9::text = 'follow_up_desc' then leads.follow_up_at end desc nulls last,
        case when $9::text = 'company_asc' then lower(leads.company_name) end asc,
        case when $9::text = 'owner_asc' then lower(coalesce(leads.lead_owner, '')) end asc,
        case when $9::text = 'status_asc' then lower(leads.lead_status) end asc,
        case when $9::text = 'signup_asc' then leads.created_at end asc,
        leads.created_at desc,
        leads.id
    limit $7
    offset $10
"#;

const LEAD_DETAIL_SQL: &str = r#"
    select
        leads.id,
        leads.display_name,
        leads.submitted_email,
        leads.submitted_phone,
        leads.company_name,
        leads.role_title,
        leads.created_at as signup_time,
        leads.trial_status,
        (
            select max(user_sessions.created_at)
            from user_sessions
            where user_sessions.user_id = leads.created_user_id
        ) as last_login,
        case
            when users.disabled = true then 'disabled'
            when leads.created_user_id is not null then 'active'
            else 'lead'
        end as account_status,
        leads.lead_owner,
        leads.lead_status,
        leads.lead_contact_state,
        leads.contacted_at,
        leads.follow_up_at,
        leads.converted_at,
        leads.do_not_contact,
        case
            when leads.converted_at is not null then 'Converted'
            when users.trial_expires_at > now()
                 and leads.created_user_id is not null
                 and (
                    exists (
                        select 1 from loads
                        where loads.company_name = leads.company_name
                          and loads.created_at >= leads.created_at
                        limit 1
                    )
                    or exists (
                        select 1 from documents
                        where documents.company_name = leads.company_name
                          and documents.created_at >= leads.created_at
                        limit 1
                    )
                    or exists (
                        select 1 from users company_users
                        where company_users.company_name = leads.company_name
                          and company_users.created_at >= leads.created_at
                          and (leads.created_user_id is null or company_users.id <> leads.created_user_id)
                        limit 1
                    )
                    or lower(coalesce(leads.role_title, '')) like any (array['%owner%', '%president%', '%ceo%', '%chief%', '%executive%', '%founder%', '%partner%'])
                 ) then 'Hot'
            when exists (
                select 1
                from loads
                where loads.company_name = leads.company_name
                  and loads.created_at >= leads.created_at
                limit 1
            ) then 'Hot'
            when exists (
                select 1
                from documents
                where documents.company_name = leads.company_name
                  and documents.created_at >= leads.created_at
                limit 1
            ) then 'Hot'
            when exists (
                select 1
                from search_audit_log
                where search_audit_log.user_id = leads.created_user_id
                limit 1
            ) then 'Warm'
            when leads.submitted_email <> ''
                 and leads.company_name <> ''
                 and coalesce(leads.submitted_phone, '') <> ''
                 and coalesce(leads.role_title, '') <> '' then 'Warm'
            when leads.created_user_id is not null then 'Active Trial'
            when leads.lead_contact_state = 'contacted' then 'Warm'
            else 'New'
        end as hot_lead_state,
        case
            when lower(coalesce(leads.source_route, '')) like '%referral%' or lower(coalesce(leads.source_route, '')) like '%ref=%' then 'referral'
            when lower(coalesce(leads.source_route, '')) like '%utm_%' or lower(coalesce(leads.source_route, '')) like '%campaign%' or lower(coalesce(leads.source_route, '')) like '%gclid%' or lower(coalesce(leads.source_route, '')) like '%fbclid%' or lower(coalesce(leads.source_route, '')) like '%msclkid%' then 'campaign'
            when lower(coalesce(leads.source_route, '')) like '%internal%' or lower(coalesce(leads.source_route, '')) like '%demo%' or lower(coalesce(leads.source_route, '')) like '%saber-admin%' then 'internal_demo'
            when lower(coalesce(leads.source_route, '')) in ('direct', '/direct') then 'direct'
            when coalesce(leads.source_route, '') = '' then 'unknown'
            when lower(coalesce(leads.source_route, '')) like '/%' or lower(coalesce(leads.source_route, '')) like 'http%' then 'website'
            else 'unknown'
        end as lead_source
    from saber_admin_trial_leads leads
    left join users on users.id = leads.created_user_id
    where leads.id = $1
    limit 1
"#;

const LEAD_EXPORT_SQL: &str = r#"
    select
        leads.display_name,
        leads.submitted_email,
        leads.submitted_phone,
        leads.company_name,
        leads.role_title,
        leads.created_at as signup_time,
        leads.trial_status,
        leads.lead_status,
        leads.lead_contact_state,
        leads.lead_owner,
        leads.follow_up_at,
        case
            when leads.converted_at is not null then 'Converted'
            when (
                users.trial_expires_at > now()
                and leads.created_user_id is not null
                and (
                    exists (
                        select 1
                        from loads
                        where loads.company_name = leads.company_name
                          and loads.created_at >= leads.created_at
                    )
                    or exists (
                        select 1
                        from documents
                        where documents.company_name = leads.company_name
                          and documents.created_at >= leads.created_at
                    )
                    or exists (
                        select 1
                        from users company_users
                        where company_users.company_name = leads.company_name
                          and company_users.created_at >= leads.created_at
                          and company_users.id <> leads.created_user_id
                    )
                    or lower(coalesce(leads.role_title, '')) like any (
                        array['%owner%', '%president%', '%ceo%', '%chief%', '%executive%', '%founder%', '%partner%']
                    )
                )
            ) then 'Hot'
            when exists (
                select 1
                from search_audit_log
                where search_audit_log.user_id = leads.created_user_id
            ) then 'Warm'
            when (
                leads.submitted_email <> ''
                and leads.company_name <> ''
                and coalesce(leads.submitted_phone, '') <> ''
                and coalesce(leads.role_title, '') <> ''
            ) then 'Warm'
            when users.trial_expires_at > now() and leads.created_user_id is not null then 'Active Trial'
            else 'New'
        end as hot_lead_state,
        case
            when lower(coalesce(leads.source_route, '')) like '%referral%' or lower(coalesce(leads.source_route, '')) like '%ref=%' then 'referral'
            when lower(coalesce(leads.source_route, '')) like '%utm_%' or lower(coalesce(leads.source_route, '')) like '%campaign%' or lower(coalesce(leads.source_route, '')) like '%gclid%' or lower(coalesce(leads.source_route, '')) like '%fbclid%' or lower(coalesce(leads.source_route, '')) like '%msclkid%' then 'campaign'
            when lower(coalesce(leads.source_route, '')) like '%internal%' or lower(coalesce(leads.source_route, '')) like '%demo%' or lower(coalesce(leads.source_route, '')) like '%saber-admin%' then 'internal_demo'
            when lower(coalesce(leads.source_route, '')) in ('direct', '/direct') then 'direct'
            when coalesce(leads.source_route, '') = '' then 'unknown'
            when lower(coalesce(leads.source_route, '')) like '/%' or lower(coalesce(leads.source_route, '')) like 'http%' then 'website'
            else 'unknown'
        end as lead_source,
        coalesce((
            select count(*)::bigint
            from loads
            where loads.company_name = leads.company_name
              and loads.created_at >= leads.created_at
        ), 0) as load_created_count,
        coalesce((
            select count(*)::bigint
            from documents
            where documents.company_name = leads.company_name
              and documents.created_at >= leads.created_at
        ), 0) as document_generated_count,
        coalesce((
            select count(*)::bigint
            from search_audit_log
            where search_audit_log.user_id = leads.created_user_id
        ), 0) as search_use_count,
        coalesce((
            select count(*)::bigint
            from users company_users
            where company_users.company_name = leads.company_name
              and company_users.created_at >= leads.created_at
              and (leads.created_user_id is null or company_users.id <> leads.created_user_id)
        ), 0) as invite_count,
        (
            leads.submitted_email <> ''
            and leads.company_name <> ''
            and coalesce(leads.submitted_phone, '') <> ''
            and coalesce(leads.role_title, '') <> ''
        ) as company_info_complete,
        (
            lower(coalesce(leads.role_title, '')) like any (
                array['%owner%', '%president%', '%ceo%', '%chief%', '%executive%', '%founder%', '%partner%']
            )
        ) as executive_title_signal
    from saber_admin_trial_leads leads
    left join users on users.id = leads.created_user_id
    where (coalesce(leads.do_not_contact, false) = false or $6::text = 'do_not_contact')
      and (leads.lead_status <> 'suppressed' or $6::text = 'do_not_contact')
      and ($1::text is null or leads.trial_status = $1)
      and ($2::text is null or leads.normalized_company_name like '%' || lower(trim($2)) || '%')
      and ($3::text is null or lower(coalesce(leads.lead_owner, '')) like '%' || lower(trim($3)) || '%')
      and ($4::text is null or leads.created_at >= $4::timestamptz)
      and ($5::text is null or leads.created_at < $5::timestamptz)
      and (
          $6::text is null
          or $6::text = 'all'
          or ($6::text = 'new' and leads.trial_status = 'trial_created')
          or ($6::text = 'active_trials' and leads.created_user_id is not null)
          or ($6::text = 'expired_trials' and users.trial_expires_at < now())
          or ($6::text = 'converted_accounts' and leads.converted_at is not null)
          or ($6::text in ('won', 'converted') and (leads.lead_status in ('won', 'converted') or leads.converted_at is not null))
          or ($6::text = 'lost' and leads.lead_status in ('lost', 'not_a_fit', 'disqualified'))
          or ($6::text = 'demo_scheduled' and leads.lead_status = 'demo_scheduled')
          or ($6::text = 'proposal_sent' and leads.lead_status = 'proposal_sent')
          or ($6::text = 'contacted' and (leads.lead_contact_state = 'contacted' or leads.lead_status in ('contacted', 'qualified')))
          or ($6::text = 'uncontacted' and leads.lead_contact_state = 'uncontacted')
          or (
              $6::text = 'hot'
              and leads.converted_at is null
              and users.trial_expires_at > now()
              and leads.created_user_id is not null
              and (
                  exists (
                      select 1
                      from loads
                      where loads.company_name = leads.company_name
                        and loads.created_at >= leads.created_at
                  )
                  or exists (
                      select 1
                      from documents
                      where documents.company_name = leads.company_name
                        and documents.created_at >= leads.created_at
                  )
                  or exists (
                      select 1
                      from users company_users
                      where company_users.company_name = leads.company_name
                        and company_users.created_at >= leads.created_at
                        and (leads.created_user_id is null or company_users.id <> leads.created_user_id)
                  )
                  or lower(coalesce(leads.role_title, '')) like any (
                      array['%owner%', '%president%', '%ceo%', '%chief%', '%executive%', '%founder%', '%partner%']
                  )
              )
          )
      )
      and (
          $8::text is null
          or lower(leads.display_name) like '%' || lower(trim($8)) || '%'
          or leads.normalized_email like '%' || lower(trim($8)) || '%'
          or coalesce(leads.normalized_phone, '') like '%' || coalesce($9::text, lower(trim($8))) || '%'
          or leads.normalized_company_name like '%' || lower(trim($8)) || '%'
          or regexp_replace(leads.normalized_company_name, '[^a-z0-9]+', ' ', 'g') like '%' || $10::text || '%'
          or regexp_replace(lower(leads.display_name), '[^a-z0-9]+', ' ', 'g') like '%' || $10::text || '%'
          or lower(coalesce(leads.role_title, '')) like '%' || lower(trim($8)) || '%'
          or lower(coalesce(leads.lead_owner, '')) like '%' || lower(trim($8)) || '%'
          or lower(coalesce(leads.source_route, '')) like '%' || lower(trim($8)) || '%'
          or regexp_replace(lower(coalesce(leads.source_route, '')), '[^a-z0-9]+', ' ', 'g') like '%' || $10::text || '%'
          or lower(coalesce(leads.trial_status, '')) like '%' || lower(trim($8)) || '%'
          or lower(coalesce(leads.lead_status, '')) like '%' || lower(trim($8)) || '%'
          or lower(coalesce(leads.lead_contact_state, '')) like '%' || lower(trim($8)) || '%'
      )
      and (
          $11::text is null
          or case
              when lower(coalesce(leads.source_route, '')) like '%referral%' or lower(coalesce(leads.source_route, '')) like '%ref=%' then 'referral'
              when lower(coalesce(leads.source_route, '')) like '%utm_%' or lower(coalesce(leads.source_route, '')) like '%campaign%' or lower(coalesce(leads.source_route, '')) like '%gclid%' or lower(coalesce(leads.source_route, '')) like '%fbclid%' or lower(coalesce(leads.source_route, '')) like '%msclkid%' then 'campaign'
              when lower(coalesce(leads.source_route, '')) like '%internal%' or lower(coalesce(leads.source_route, '')) like '%demo%' or lower(coalesce(leads.source_route, '')) like '%saber-admin%' then 'internal_demo'
              when lower(coalesce(leads.source_route, '')) in ('direct', '/direct') then 'direct'
              when coalesce(leads.source_route, '') = '' then 'unknown'
              when lower(coalesce(leads.source_route, '')) like '/%' or lower(coalesce(leads.source_route, '')) like 'http%' then 'website'
              else 'unknown'
          end = $11::text
      )
    order by leads.created_at desc, leads.id
    limit $7
"#;

const LEAD_METADATA_SQL: &str = r#"
    select
        source_route,
        case
            when lower(coalesce(source_route, '')) like '%referral%' or lower(coalesce(source_route, '')) like '%ref=%' then 'referral'
            when lower(coalesce(source_route, '')) like '%utm_%' or lower(coalesce(source_route, '')) like '%campaign%' or lower(coalesce(source_route, '')) like '%gclid%' or lower(coalesce(source_route, '')) like '%fbclid%' or lower(coalesce(source_route, '')) like '%msclkid%' then 'campaign'
            when lower(coalesce(source_route, '')) like '%internal%' or lower(coalesce(source_route, '')) like '%demo%' or lower(coalesce(source_route, '')) like '%saber-admin%' then 'internal_demo'
            when lower(coalesce(source_route, '')) in ('direct', '/direct') then 'direct'
            when coalesce(source_route, '') = '' then 'unknown'
            when lower(coalesce(source_route, '')) like '/%' or lower(coalesce(source_route, '')) like 'http%' then 'website'
            else 'unknown'
        end as lead_source,
        privacy_policy_version,
        marketing_contact_consent,
        phone_contact_consent,
        do_not_contact,
        suppression_reason,
        suppressed_at,
        retention_classification
    from saber_admin_trial_leads
    where id = $1
    limit 1
"#;

const LEAD_NOTES_SQL: &str = r#"
    select
        notes.note_body as body,
        notes.created_at,
        coalesce(nullif(users.email, ''), 'Saber Tech') as author
    from saber_admin_lead_notes notes
    left join users on users.id = notes.created_by_user_id
    where notes.lead_id = $1
    order by notes.created_at desc
    limit 25
"#;

const LEAD_CONTACT_EVENTS_SQL: &str = r#"
    select
        events.id,
        events.contact_method,
        events.outcome,
        events.note_body,
        events.contacted_by,
        events.contacted_at,
        events.created_at
    from saber_admin_lead_contact_events events
    where events.lead_id = $1
    order by events.contacted_at desc, events.created_at desc
    limit 50
"#;

const LEAD_FOLLOW_UP_TASKS_SQL: &str = r#"
    select
        tasks.id,
        tasks.title,
        tasks.status,
        coalesce(tasks.queue, 'sales_follow_up') as queue,
        tasks.due_at,
        coalesce(tasks.priority, 'normal') as priority,
        coalesce(nullif(users.email, ''), 'Unassigned') as owner,
        case
            when tasks.status in ('completed', 'closed', 'done') then 'sent'
            when tasks.due_at is null then 'disabled'
            else 'enabled'
        end as reminder_state,
        case
            when tasks.status in ('completed', 'closed', 'done') then 'completed'
            when tasks.due_at < now() then 'overdue'
            when tasks.due_at <= now() + interval '24 hours' then 'due_soon'
            when tasks.due_at is null then 'unscheduled'
            else 'scheduled'
        end as due_state
    from tasks
    left join users on users.id = tasks.assigned_user_id
    where tasks.entity_type = 'saber_admin_lead'
      and tasks.source = 'saber_admin'
      and tasks.source_record_ref = $1::text
      and tasks.company_name = 'Saber Tech'
    order by
        case when tasks.status not in ('completed', 'closed', 'done', 'cancelled', 'canceled') then 0 else 1 end,
        tasks.due_at asc nulls last,
        tasks.created_at desc
    limit 25
"#;

const LEAD_WORKFLOW_ACTIVITY_SQL: &str = r#"
    select
        event_type,
        reason,
        created_at
    from saber_admin_lead_workflow_events
    where lead_id = $1
    order by created_at desc
    limit 25
"#;

const LEAD_USAGE_SQL: &str = r#"
    select
        leads.created_user_id is not null as account_created,
        (
            select max(user_sessions.created_at)
            from user_sessions
            where user_sessions.user_id = leads.created_user_id
        ) as last_login,
        users.trial_expires_at,
        count(*) over (partition by leads.duplicate_group_key) as repeated_signup_count,
        coalesce((
            select count(*)::bigint
            from user_sessions
            where user_sessions.user_id = leads.created_user_id
        ), 0) as repeated_login_count,
        coalesce((
            select array_agg(distinct nullif(search_audit_log.scope, '') order by nullif(search_audit_log.scope, ''))
            from search_audit_log
            where search_audit_log.user_id = leads.created_user_id
              and search_audit_log.scope is not null
              and search_audit_log.scope <> ''
        ), array[]::text[]) as modules_visited,
        coalesce((
            select count(*)::bigint
            from loads
            where loads.company_name = leads.company_name
              and loads.created_at >= leads.created_at
        ), 0) as load_created_count,
        coalesce((
            select count(*)::bigint
            from documents
            where documents.company_name = leads.company_name
              and documents.created_at >= leads.created_at
        ), 0) as document_generated_count,
        coalesce((
            select count(*)::bigint
            from search_audit_log
            where search_audit_log.user_id = leads.created_user_id
        ), 0) as search_use_count,
        coalesce((
            select count(*)::bigint
            from users company_users
            where company_users.company_name = leads.company_name
              and company_users.created_at >= leads.created_at
              and (leads.created_user_id is null or company_users.id <> leads.created_user_id)
        ), 0) as invite_count,
        (
            leads.submitted_email <> ''
            and leads.company_name <> ''
            and coalesce(leads.submitted_phone, '') <> ''
            and coalesce(leads.role_title, '') <> ''
        ) as company_info_complete,
        (
            lower(coalesce(leads.role_title, '')) like any (
                array['%owner%', '%president%', '%ceo%', '%chief%', '%executive%', '%founder%', '%partner%']
            )
        ) as executive_title_signal
    from saber_admin_trial_leads leads
    left join users on users.id = leads.created_user_id
    where leads.id = $1
    limit 1
"#;

const LEAD_WORKFLOW_SNAPSHOT_SQL: &str = r#"
    select
        lead_owner,
        lead_status,
        follow_up_at,
        lead_contact_state,
        converted_at,
        do_not_contact,
        suppression_reason,
        suppressed_at,
        retention_classification
    from saber_admin_trial_leads
    where id = $1
    limit 1
"#;

const LEAD_WORKFLOW_UPDATE_SQL: &str = r#"
    update saber_admin_trial_leads
    set lead_owner = $2,
        lead_status = $3,
        follow_up_at = $4::timestamptz,
        lead_contact_state = case
            when $5::bool then 'contacted'
            when $6::bool then 'contacted'
            when $3::text in ('contacted', 'demo_scheduled', 'proposal_sent', 'won', 'lost') then 'contacted'
            when $7::bool then 'suppressed'
            when $10::bool then 'contacted'
            else lead_contact_state
        end,
        contacted_at = case
            when $5::bool or $6::bool or $3::text in ('contacted', 'demo_scheduled', 'proposal_sent', 'won', 'lost') or $10::bool
                then coalesce(contacted_at, now())
            else contacted_at
        end,
        converted_at = case
            when $6::bool or $3::text = 'won' then coalesce(converted_at, now())
            else converted_at
        end,
        do_not_contact = case
            when $7::bool then true
            when $10::bool then false
            else do_not_contact
        end,
        suppression_reason = case
            when $7::bool then $8::text
            when $10::bool then null
            else suppression_reason
        end,
        suppressed_at = case
            when $7::bool then coalesce(suppressed_at, now())
            when $10::bool then null
            else suppressed_at
        end,
        suppressed_by_user_id = case
            when $7::bool then $9
            when $10::bool then null
            else suppressed_by_user_id
        end,
        retention_classification = case
            when $7::bool then 'suppressed_lead_retention'
            when $6::bool or $3::text = 'won' then 'converted_customer_retention'
            when $10::bool then 'active_trial_lead_retention'
            when created_user_id is null then 'abandoned_trial_lead_retention'
            else retention_classification
        end
    where id = $1
    returning
        lead_owner,
        lead_status,
        follow_up_at,
        lead_contact_state,
        converted_at,
        do_not_contact,
        suppression_reason,
        suppressed_at,
        retention_classification
"#;

const LEAD_NOTE_INSERT_SQL: &str = r#"
    insert into saber_admin_lead_notes (
        id, lead_id, note_body, created_by_user_id
    )
    select $1, leads.id, $3, $4
    from saber_admin_trial_leads leads
    where leads.id = $2
    returning
        note_body as body,
        created_at,
        (
            select coalesce(nullif(users.email, ''), 'Saber Tech')
            from users
            where users.id = $4
        ) as author
"#;

const LEAD_CONTACT_EVENT_INSERT_SQL: &str = r#"
    insert into saber_admin_lead_contact_events (
        id, lead_id, contact_method, contacted_at, outcome, contacted_by,
        note_body, created_by_user_id, correlation_id
    )
    select $1, leads.id, $3, $4, $5, $6, $7, $8, $9
    from saber_admin_trial_leads leads
    where leads.id = $2
    returning id, contact_method, outcome, note_body, contacted_by, contacted_at, created_at
"#;

const LEAD_FOLLOW_UP_TASK_SQL: &str = r#"
    insert into tasks (
        id,
        company_name,
        entity_type,
        entity_id,
        source_record_ref,
        title,
        status,
        priority,
        source,
        task_type,
        queue,
        created_by_user_id,
        due_at
    )
    select
        $1,
        $2,
        'saber_admin_lead',
        $3,
        $3::text,
        'Follow up trial lead',
        'open',
        'normal',
        'saber_admin',
        'internal_admin',
        'sales_follow_up',
        $4,
        $5
    where exists (
        select 1
        from saber_admin_trial_leads
        where id = $3
          and do_not_contact = false
          and lead_status <> 'suppressed'
    )
    returning id
"#;

const LEAD_FOLLOW_UP_ACTIVE_DUPLICATE_SQL: &str = r#"
    select count(*)::bigint
    from tasks
    where company_name = 'Saber Tech'
      and entity_type = 'saber_admin_lead'
      and source = 'saber_admin'
      and source_record_ref = $1::text
      and status not in ('completed', 'closed', 'done', 'cancelled', 'canceled')
"#;

const LEAD_FOLLOW_UP_LEAD_UPDATE_SQL: &str = r#"
    update saber_admin_trial_leads
    set lead_owner = $2,
        follow_up_at = $3,
        lead_status = case
            when lead_status = 'new' then 'contacted'
            else lead_status
        end
    where id = $1
    returning
        lead_owner,
        lead_status,
        follow_up_at,
        lead_contact_state,
        converted_at,
        do_not_contact,
        suppression_reason,
        suppressed_at,
        retention_classification
"#;

const LEAD_FOLLOW_UP_SCHEDULE_SQL: &str = r#"
    insert into tasks (
        id,
        company_name,
        entity_type,
        entity_id,
        source_record_ref,
        title,
        status,
        assigned_user_id,
        due_at,
        priority,
        source,
        task_type,
        queue,
        created_by_user_id
    )
    values (
        $1,
        $2,
        'saber_admin_lead',
        $3,
        $3::text,
        'Follow up trial lead',
        'open',
        $4,
        $5,
        $6,
        'saber_admin',
        'internal_admin',
        'sales_follow_up',
        $7
    )
    returning
        id,
        title,
        status,
        queue,
        due_at,
        priority,
        coalesce(
            (select nullif(users.email, '') from users where users.id = $4),
            $8
        ) as owner,
        $9::text as reminder_state,
        case
            when $5 < now() then 'overdue'
            when $5 <= now() + interval '24 hours' then 'due_soon'
            else 'scheduled'
        end as due_state
"#;

const LEAD_FOLLOW_UP_COMPLETE_SQL: &str = r#"
    update tasks
    set status = 'completed',
        updated_at = now()
    where id = $2
      and entity_type = 'saber_admin_lead'
      and source = 'saber_admin'
      and source_record_ref = $1::text
      and company_name = 'Saber Tech'
      and status not in ('completed', 'closed', 'done', 'cancelled', 'canceled')
    returning
        id,
        title,
        status,
        queue,
        due_at,
        priority,
        coalesce(
            (select nullif(users.email, '') from users where users.id = tasks.assigned_user_id),
            'Unassigned'
        ) as owner,
        'sent' as reminder_state,
        'completed' as due_state
"#;

const LEAD_FOLLOW_UP_RECALCULATE_LEAD_SQL: &str = r#"
    update saber_admin_trial_leads
    set follow_up_at = (
            select min(tasks.due_at)
            from tasks
            where tasks.company_name = 'Saber Tech'
              and tasks.entity_type = 'saber_admin_lead'
              and tasks.source = 'saber_admin'
              and tasks.source_record_ref = saber_admin_trial_leads.id::text
              and tasks.status not in ('completed', 'closed', 'done', 'cancelled', 'canceled')
        )
    where id = $1
"#;

const LEAD_WORKFLOW_EVENT_SQL: &str = r#"
    insert into saber_admin_lead_workflow_events (
        id,
        lead_id,
        actor_user_id,
        event_type,
        reason,
        before_state,
        after_state,
        task_id,
        correlation_id
    )
    values ($1, $2, $3, $4, $5, $6::jsonb, $7::jsonb, $8, $9)
"#;

const SABER_ADMIN_LEAD_METRICS_SQL: &str = r#"
    select
        count(*)::bigint as total_leads,
        count(*) filter (
            where leads.trial_status = 'trial_created'
              and leads.converted_at is null
              and coalesce(leads.do_not_contact, false) = false
        )::bigint as new_leads,
        count(*) filter (where leads.lead_contact_state = 'contacted')::bigint as contacted_leads,
        count(*) filter (
            where leads.follow_up_at is not null
              and leads.follow_up_at <= now()
              and leads.converted_at is null
              and coalesce(leads.do_not_contact, false) = false
        )::bigint as follow_ups_due,
        count(*) filter (
            where leads.converted_at is null
              and users.trial_expires_at > now()
              and leads.created_user_id is not null
              and coalesce(leads.do_not_contact, false) = false
              and (
                  exists (
                      select 1
                      from loads
                      where loads.company_name = leads.company_name
                        and loads.created_at >= leads.created_at
                  )
                  or exists (
                      select 1
                      from documents
                      where documents.company_name = leads.company_name
                        and documents.created_at >= leads.created_at
                  )
                  or exists (
                      select 1
                      from users company_users
                      where company_users.company_name = leads.company_name
                        and company_users.created_at >= leads.created_at
                        and (leads.created_user_id is null or company_users.id <> leads.created_user_id)
                  )
                  or exists (
                      select 1
                      from search_audit_log
                      where search_audit_log.user_id = leads.created_user_id
                  )
                  or lower(coalesce(leads.role_title, '')) like any (
                      array['%owner%', '%president%', '%ceo%', '%chief%', '%executive%', '%founder%', '%partner%']
                  )
              )
        )::bigint as hot_leads,
        count(*) filter (where leads.converted_at is not null)::bigint as conversions,
        count(*) filter (where coalesce(leads.do_not_contact, false) = true)::bigint as do_not_contact_count,
        count(*) filter (
            where leads.trial_status not in ('trial_created', 'duplicate_account')
        )::bigint as failed_signup_count
    from saber_admin_trial_leads leads
    left join users on users.id = leads.created_user_id
    where ($1::text is null or leads.created_at >= $1::timestamptz)
      and ($2::text is null or leads.created_at < $2::timestamptz)
      and (
          $3::text is null
          or case
              when lower(coalesce(leads.source_route, '')) like '%referral%' or lower(coalesce(leads.source_route, '')) like '%ref=%' then 'referral'
              when lower(coalesce(leads.source_route, '')) like '%utm_%' or lower(coalesce(leads.source_route, '')) like '%campaign%' or lower(coalesce(leads.source_route, '')) like '%gclid%' or lower(coalesce(leads.source_route, '')) like '%fbclid%' or lower(coalesce(leads.source_route, '')) like '%msclkid%' then 'campaign'
              when lower(coalesce(leads.source_route, '')) like '%internal%' or lower(coalesce(leads.source_route, '')) like '%demo%' or lower(coalesce(leads.source_route, '')) like '%saber-admin%' then 'internal_demo'
              when lower(coalesce(leads.source_route, '')) in ('direct', '/direct') then 'direct'
              when coalesce(leads.source_route, '') = '' then 'unknown'
              when lower(coalesce(leads.source_route, '')) like '/%' or lower(coalesce(leads.source_route, '')) like 'http%' then 'website'
              else 'unknown'
          end = $3::text
      )
"#;

const SABER_ADMIN_AUDIT_TRAIL_SQL: &str = r#"
    select
        audit.id,
        coalesce(nullif(actor.email, ''), 'System') as actor,
        audit.route,
        audit.operation,
        audit.record_id as lead_id,
        audit.correlation_id,
        audit.created_at as occurred_at,
        coalesce(audit.filters->>'reason', audit.filters->>'event', audit.filters->>'source') as reason,
        coalesce(audit.filters->'before', jsonb_build_object('state', 'not_applicable')) as before_state,
        coalesce(audit.filters->'after', audit.filters->'changed_fields', jsonb_build_object('result', 'recorded')) as after_state
    from search_audit_log audit
    left join users actor on actor.id = audit.user_id
    where audit.scope like 'saber_admin%'
      and ($1::text is null or audit.record_id = $1)
      and ($2::text is null or lower(coalesce(actor.email, '')) like '%' || lower(trim($2)) || '%')
      and ($3::text is null or audit.route = $3 or audit.route like $3 || '/%')
      and ($4::text is null or audit.operation = $4)
      and ($5::text is null or audit.created_at >= $5::timestamptz)
      and ($6::text is null or audit.created_at < $6::timestamptz)
    order by audit.created_at desc, audit.id desc
    limit $7
"#;

const SABER_ADMIN_SYSTEM_HEALTH_SQL: &str = r#"
    with lead_metrics as (
        select
            count(*)::bigint as registration_volume,
            count(*) filter (where created_user_id is not null)::bigint as trial_activation_count,
            count(*) filter (
                where trial_status not in ('trial_created', 'duplicate_account')
            )::bigint as failed_signup_count,
            count(*) filter (where converted_at is not null)::bigint as conversion_count
        from saber_admin_trial_leads
    ),
    auth_metrics as (
        select count(*)::bigint as auth_failure_count
        from search_audit_log
        where created_at >= now() - interval '24 hours'
          and (
              operation in ('login_failed', 'auth_failed', 'authentication_required')
              or route in ('POST /api/auth/login', 'GET /api/auth/session')
          )
          and success = false
    )
    select
        lead_metrics.registration_volume,
        lead_metrics.trial_activation_count,
        lead_metrics.failed_signup_count,
        auth_metrics.auth_failure_count,
        lead_metrics.conversion_count
    from lead_metrics
    cross join auth_metrics
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::permissions::SABERTECH_ADMIN;
    use chrono::TimeZone;

    #[test]
    fn saber_admin_lead_routes_are_permission_owned() {
        assert!(format!("{:?}", saber_admin_routes()).contains("/leads"));
        assert!(LEAD_LIST_SQL.contains("from saber_admin_trial_leads leads"));
        assert!(LEAD_LIST_SQL.contains("left join users"));
        assert!(LEAD_LIST_SQL.contains("max(user_sessions.created_at)"));
        assert!(LEAD_DETAIL_SQL.contains("where leads.id = $1"));
        assert!(LEAD_USAGE_SQL.contains("partition by leads.duplicate_group_key"));
    }

    #[test]
    fn saber_admin_lead_desk_reads_persisted_tms_signup_capture() {
        let auth_source = include_str!("auth.rs").to_ascii_lowercase();
        let docs = include_str!("../../../apiroutes.md").to_ascii_lowercase();

        assert!(auth_source.contains("insert into saber_admin_trial_leads"));
        assert!(auth_source.contains("registration_lead_input"));
        assert!(auth_source.contains("source_route"));

        for sql in [
            LEAD_LIST_SQL,
            LEAD_DETAIL_SQL,
            LEAD_EXPORT_SQL,
            LEAD_USAGE_SQL,
            SABER_ADMIN_LEAD_METRICS_SQL,
            SABER_ADMIN_SYSTEM_HEALTH_SQL,
        ] {
            let lowered = sql.to_ascii_lowercase();
            assert!(
                lowered.contains("saber_admin_trial_leads"),
                "admin lead read surface must be backed by TMS signup capture"
            );
            for forbidden in [
                "browser placeholder",
                "static fixture",
                "fake crm",
                "demo lead",
            ] {
                assert!(
                    !lowered.contains(forbidden),
                    "forbidden fake source {forbidden}"
                );
            }
        }

        for required in [
            "leads.display_name",
            "leads.submitted_email",
            "leads.submitted_phone",
            "leads.company_name",
            "leads.created_at as signup_time",
            "leads.trial_status",
            "leads.created_user_id",
        ] {
            assert!(
                LEAD_LIST_SQL.to_ascii_lowercase().contains(required),
                "lead list missing signup field {required}"
            );
        }

        let detail_metadata = LEAD_METADATA_SQL.to_ascii_lowercase();
        assert!(detail_metadata.contains("from saber_admin_trial_leads"));
        for required in [
            "source_route",
            "marketing_contact_consent",
            "phone_contact_consent",
            "retention_classification",
        ] {
            assert!(
                detail_metadata.contains(required),
                "lead detail metadata missing signup field {required}"
            );
        }

        for required in [
            "saber tech admin signup data source contract",
            "post /api/auth/register",
            "get /api/saber-admin/leads",
            "get /api/saber-admin/lead-metrics",
            "get /api/saber-admin/leads/:id",
            "get /api/saber-admin/leads/export",
            "saber_admin_trial_leads",
            "sabertech.admin.access",
        ] {
            assert!(docs.contains(required), "apiroutes.md missing {required}");
        }
    }

    #[test]
    fn saber_admin_lead_filters_cover_required_views() {
        let sql = LEAD_LIST_SQL.to_ascii_lowercase();
        for required in [
            "trial_created",
            "active_trials",
            "expired_trials",
            "converted_accounts",
            "contacted",
            "uncontacted",
            "follow_up_due",
            "do_not_contact",
            "leads.converted_at is not null",
            "submitted_email",
            "normalized_email",
            "submitted_phone",
            "role_title",
            "order by",
            "offset",
            "normalized_company_name",
            "lead_owner",
            "created_at >=",
            "created_at <",
        ] {
            assert!(sql.contains(required), "missing {required}");
        }
    }

    #[test]
    fn saber_admin_lead_search_normalizes_queries_ranks_results_and_stays_admin_scoped() {
        let sql = LEAD_LIST_SQL.to_ascii_lowercase();
        let docs = include_str!("../../../apiroutes.md").to_ascii_lowercase();

        assert_eq!(
            normalize_admin_lead_search_text("  XYZ,   Xpress--LTD  "),
            Some("xyz xpress ltd".to_string())
        );
        assert_eq!(
            normalize_admin_lead_search_text(" INFO@XYZXPRESSLTD.COM "),
            Some("info xyzxpressltd com".to_string())
        );
        assert_eq!(
            normalize_admin_lead_search_digits(" (555) 010-7788 "),
            Some("5550107788".to_string())
        );
        assert_eq!(normalize_admin_lead_search_text("   "), None);
        assert_eq!(normalize_admin_lead_search_digits("No digits"), None);

        for required in [
            "$8::text",
            "$11::text",
            "lower(leads.display_name)",
            "leads.normalized_email",
            "leads.normalized_phone",
            "leads.normalized_company_name",
            "lower(coalesce(leads.lead_owner, ''))",
            "lower(coalesce(leads.source_route, ''))",
            "lower(coalesce(leads.trial_status, ''))",
            "lower(coalesce(leads.lead_status, ''))",
            "lower(coalesce(leads.lead_contact_state, ''))",
            "case",
            "lower(leads.display_name) = lower(trim($8))",
            "then 0",
            "then 1",
            "then 2",
            "then 3",
            "then 4",
            "from saber_admin_trial_leads leads",
        ] {
            assert!(sql.contains(required), "lead search missing {required}");
        }

        assert!(!sql.contains("from users leads"));
        assert!(!sql.contains("company_name = $"));
        assert!(docs.contains("saber tech admin lead search contract"));
        assert!(docs.contains("get /api/saber-admin/leads?q={query}"));
        assert!(docs.contains("name, email, phone, company, owner, lead source, trial state, lead status, and contact state"));
        assert!(docs.contains("company-safe and permission-safe"));
    }

    #[test]
    fn saber_admin_lead_source_tracking_uses_safe_categories_across_reads_filters_and_exports() {
        let docs = include_str!("../../../apiroutes.md").to_ascii_lowercase();
        let list_sql = LEAD_LIST_SQL.to_ascii_lowercase();
        let detail_sql = LEAD_DETAIL_SQL.to_ascii_lowercase();
        let export_sql = LEAD_EXPORT_SQL.to_ascii_lowercase();
        let metrics_sql = SABER_ADMIN_LEAD_METRICS_SQL.to_ascii_lowercase();
        let metadata_sql = LEAD_METADATA_SQL.to_ascii_lowercase();

        assert_eq!(
            normalize_saber_admin_lead_source_filter(Some("Internal Demo")).as_deref(),
            Some("internal_demo")
        );
        assert_eq!(
            normalize_saber_admin_lead_source_filter(Some("utm_campaign=private")),
            None
        );
        assert_eq!(
            saber_admin_lead_source_from_route("/signup?utm_campaign=spring"),
            "campaign"
        );
        assert_eq!(
            saber_admin_lead_source_from_route("/signup?ref=partner"),
            "referral"
        );
        assert_eq!(saber_admin_lead_source_from_route("/direct"), "direct");
        assert_eq!(
            saber_admin_lead_source_from_route("/saber-admin/demo"),
            "internal_demo"
        );
        assert_eq!(saber_admin_lead_source_from_route("/signup"), "website");
        assert_eq!(saber_admin_lead_source_from_route(""), "unknown");

        for sql in [&list_sql, &detail_sql, &export_sql, &metadata_sql] {
            assert!(
                sql.contains("lead_source"),
                "source category missing from SQL"
            );
            assert!(sql.contains("like '%utm_%'"), "campaign detection missing");
            assert!(sql.contains("like '%ref=%'"), "referral detection missing");
        }
        assert!(list_sql.contains("$13::text"));
        assert!(export_sql.contains("$11::text"));
        assert!(metrics_sql.contains("$3::text"));

        let filtered_metrics = LeadMetricFilters {
            date_from: Some("2026-06-01".to_string()),
            date_to: Some("2026-06-08".to_string()),
            source: Some("campaign".to_string()),
        };
        let date_suffix = lead_metric_date_suffix(&filtered_metrics);
        assert!(date_suffix.contains("source=campaign"));

        let record = LeadExportRecord {
            display_name: "Lead User".to_string(),
            submitted_email: "lead@example.com".to_string(),
            submitted_phone: None,
            company_name: "XYZ Xpress LTD".to_string(),
            role_title: None,
            signup_time: Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap(),
            trial_status: "trial_created".to_string(),
            lead_status: "new".to_string(),
            lead_contact_state: "uncontacted".to_string(),
            lead_owner: None,
            follow_up_at: None,
            lead_source: "campaign".to_string(),
            hot_lead_state: "New".to_string(),
            load_created_count: 0,
            document_generated_count: 0,
            search_use_count: 0,
            invite_count: 0,
        };
        let csv = lead_export_csv(&[record]);
        assert!(csv
            .lines()
            .next()
            .unwrap_or_default()
            .contains("Lead Source"));
        assert!(csv.contains(",Campaign,New,"));
        for forbidden in ["utm_campaign", "gclid", "fbclid", "msclkid", "raw request"] {
            assert!(!csv.to_ascii_lowercase().contains(forbidden));
        }

        for required in [
            "saber tech admin lead source tracking contract",
            "get /api/saber-admin/leads?source={source}",
            "get /api/saber-admin/lead-metrics?source={source}",
            "get /api/saber-admin/leads/export?source={source}",
            "website, referral, campaign, direct, internal_demo, unknown",
            "raw marketing tokens",
        ] {
            assert!(docs.contains(required), "apiroutes.md missing {required}");
        }
    }

    #[test]
    fn saber_admin_lead_dashboard_record_exposes_sales_workflow_fields() {
        let sql = LEAD_LIST_SQL.to_ascii_lowercase();
        for required in [
            "leads.lead_status",
            "leads.lead_contact_state",
            "leads.contacted_at",
            "leads.follow_up_at",
            "leads.converted_at",
            "leads.do_not_contact",
            "hot_lead_state",
        ] {
            assert!(sql.contains(required), "missing {required}");
        }
    }

    #[test]
    fn saber_admin_lead_detail_redacts_restricted_fields() {
        let created = Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap();
        let record = LeadListRecord {
            id: Uuid::from_u128(1),
            display_name: "Lead User".to_string(),
            submitted_email: "lead@example.com".to_string(),
            submitted_phone: Some("555-0100".to_string()),
            company_name: "XYZ Xpress LTD".to_string(),
            role_title: Some("Dispatcher".to_string()),
            signup_time: created,
            trial_status: "trial_created".to_string(),
            last_login: None,
            account_status: "active".to_string(),
            lead_owner: None,
            lead_status: "new".to_string(),
            lead_contact_state: "uncontacted".to_string(),
            contacted_at: None,
            follow_up_at: None,
            converted_at: None,
            do_not_contact: false,
            lead_source: "website".to_string(),
            hot_lead_state: "New".to_string(),
        };
        let detail = lead_detail_response(
            record,
            LeadMetadataRow {
                source_route: "/signup".to_string(),
                lead_source: "website".to_string(),
                privacy_policy_version: Some("2026-06".to_string()),
                marketing_contact_consent: true,
                phone_contact_consent: false,
                do_not_contact: false,
                suppression_reason: None,
                suppressed_at: None,
                retention_classification: "active_trial_lead_retention".to_string(),
            },
            lead_usage_summary(
                LeadUsageRow {
                    account_created: true,
                    last_login: None,
                    trial_expires_at: None,
                    repeated_signup_count: 2,
                    repeated_login_count: 0,
                    modules_visited: Vec::new(),
                    load_created_count: 0,
                    document_generated_count: 0,
                    search_use_count: 0,
                    invite_count: 0,
                    company_info_complete: false,
                    executive_title_signal: false,
                },
                Utc.with_ymd_and_hms(2026, 6, 6, 12, 0, 0).unwrap(),
            ),
            vec![LeadNote {
                body: "Call before noon".to_string(),
                created_at: created,
                author: "admin@sabertech.test".to_string(),
            }],
            vec![LeadContactEvent {
                id: Uuid::from_u128(2),
                contact_method: "phone".to_string(),
                outcome: "Demo scheduled".to_string(),
                note_body: "Reviewed freight needs".to_string(),
                contacted_by: "Sales executive".to_string(),
                contacted_at: created,
                created_at: created,
            }],
            vec![LeadFollowUpTask {
                id: Uuid::from_u128(3),
                title: "Follow up trial lead".to_string(),
                status: "open".to_string(),
                queue: "sales_follow_up".to_string(),
                due_at: None,
                priority: "normal".to_string(),
                owner: "sales@sabertech.test".to_string(),
                reminder_state: "enabled".to_string(),
                due_state: "scheduled".to_string(),
            }],
            vec![LeadWorkflowActivityRow {
                event_type: "contacted".to_string(),
                reason: "Initial call".to_string(),
                created_at: created,
            }],
        );
        let json = serde_json::to_value(detail).unwrap().to_string();

        assert!(json.contains("Registered"));
        assert!(json.contains("Contacted: Initial call"));
        assert!(json.contains("Phone call: Demo scheduled"));
        assert!(json.contains("Reviewed freight needs"));
        assert!(json.contains("usage_summary"));
        assert!(json.contains("Call before noon"));
        assert!(json.contains("admin@sabertech.test"));
        assert!(json.contains("Follow up trial lead"));
        assert!(json.contains("sales_follow_up"));
        assert!(!json.contains("password"));
        assert!(!json.contains("token"));
        assert!(!json.contains("cookie"));
        assert!(!json.contains("private_notes"));
        assert!(!json.contains("margin"));
    }

    #[test]
    fn saber_admin_lead_workflow_route_requires_permission_reason_and_audit() {
        let routes = format!("{:?}", saber_admin_routes());

        assert!(routes.contains("/leads/:id/workflow"));
        assert!(routes.contains("PATCH"));
        assert!(LEAD_WORKFLOW_UPDATE_SQL.contains("lead_owner = $2"));
        assert!(LEAD_WORKFLOW_UPDATE_SQL.contains("lead_status = $3"));
        assert!(LEAD_WORKFLOW_UPDATE_SQL.contains("follow_up_at = $4::timestamptz"));
        assert!(LEAD_WORKFLOW_UPDATE_SQL.contains("lead_contact_state"));
        assert!(LEAD_WORKFLOW_UPDATE_SQL.contains("converted_at"));
        assert!(LEAD_WORKFLOW_AUDIT_ROUTE.contains("PATCH /api/saber-admin/leads/:id/workflow"));
        assert_eq!(SABER_ADMIN_CSRF_TOKEN, "saber-admin.v1");
    }

    #[test]
    fn saber_admin_contact_event_route_requires_permission_csrf_idempotency_and_audit() {
        let routes = format!("{:?}", saber_admin_routes());
        let policies = saber_admin_route_policies();
        let policy = policies
            .iter()
            .find(|policy| policy.route == LEAD_CONTACT_EVENT_AUDIT_ROUTE)
            .expect("contact event route policy");

        assert!(routes.contains("/leads/:id/contact-events"));
        assert!(routes.contains("POST"));
        assert_eq!(policy.permission, SABERTECH_LEADS_UPDATE);
        assert!(policy.csrf_required);
        assert!(policy.idempotency_required);
        assert_eq!(policy.rate_limit, Some(RateLimitTier::SavedViewMutation));
        assert!(policy.audited);
        assert_eq!(
            LEAD_CONTACT_EVENT_AUDIT_ROUTE,
            "POST /api/saber-admin/leads/:id/contact-events"
        );
    }

    #[test]
    fn saber_admin_lead_note_route_requires_permission_csrf_idempotency_and_audit() {
        let routes = format!("{:?}", saber_admin_routes());
        let policies = saber_admin_route_policies();
        let policy = policies
            .iter()
            .find(|policy| policy.route == LEAD_NOTE_AUDIT_ROUTE)
            .expect("lead note route policy");

        assert!(routes.contains("/leads/:id/notes"));
        assert!(routes.contains("POST"));
        assert_eq!(policy.permission, SABERTECH_LEADS_UPDATE);
        assert!(policy.csrf_required);
        assert!(policy.idempotency_required);
        assert_eq!(policy.rate_limit, Some(RateLimitTier::SavedViewMutation));
        assert!(policy.audited);
        assert_eq!(
            LEAD_NOTE_AUDIT_ROUTE,
            "POST /api/saber-admin/leads/:id/notes"
        );
    }

    #[test]
    fn saber_admin_lead_note_validation_requires_internal_note_body() {
        let missing = LeadNoteRequest {
            body: Some("   ".to_string()),
        };
        assert_eq!(
            validate_lead_note_request(&missing),
            Err("saber_admin_lead_note_body_required")
        );

        let valid = LeadNoteRequest {
            body: Some("  Call back after board meeting  ".to_string()),
        };
        assert!(validate_lead_note_request(&valid).is_ok());
    }

    #[test]
    fn saber_admin_lead_note_sql_is_append_only_internal_and_audit_redacted() {
        assert!(LEAD_NOTE_INSERT_SQL.contains("insert into saber_admin_lead_notes"));
        assert!(LEAD_NOTE_INSERT_SQL.contains("select $1, leads.id"));
        assert!(LEAD_NOTE_INSERT_SQL.contains("from saber_admin_trial_leads leads"));
        assert!(LEAD_NOTE_INSERT_SQL.contains("returning"));
        assert!(LEAD_NOTE_INSERT_SQL.contains("note_body as body"));
        assert!(LEAD_NOTE_INSERT_SQL.contains("created_at"));
        assert!(LEAD_NOTE_INSERT_SQL.contains("as author"));
        assert!(!LEAD_NOTE_INSERT_SQL
            .to_ascii_lowercase()
            .contains("update "));
        assert!(!LEAD_NOTE_INSERT_SQL.contains("submitted_email"));
        assert!(!LEAD_NOTE_INSERT_SQL.contains("submitted_phone"));

        let audit = lead_note_audit_filters(&LeadNoteRequest {
            body: Some("Private note body with password".to_string()),
        });
        let rendered = audit.to_string();

        assert!(rendered.contains("note_present"));
        assert!(rendered.contains("note_length"));
        assert!(!rendered.contains("Private note body"));
        assert!(!rendered.contains("password"));
    }

    #[test]
    fn saber_admin_follow_up_schedule_routes_require_permission_csrf_idempotency_and_audit() {
        let routes = format!("{:?}", saber_admin_routes());
        let policies = saber_admin_route_policies();
        let schedule = policies
            .iter()
            .find(|policy| policy.route == LEAD_FOLLOW_UP_SCHEDULE_AUDIT_ROUTE)
            .expect("follow-up schedule route policy");
        let complete = policies
            .iter()
            .find(|policy| policy.route == LEAD_FOLLOW_UP_COMPLETE_AUDIT_ROUTE)
            .expect("follow-up complete route policy");

        assert!(routes.contains("/leads/:id/follow-ups"));
        assert!(routes.contains("/leads/:id/follow-ups/:task_id/complete"));
        for policy in [schedule, complete] {
            assert_eq!(policy.permission, SABERTECH_LEADS_UPDATE);
            assert!(policy.csrf_required);
            assert!(policy.idempotency_required);
            assert_eq!(policy.rate_limit, Some(RateLimitTier::SavedViewMutation));
            assert!(policy.audited);
        }
    }

    #[test]
    fn saber_admin_follow_up_schedule_validation_requires_owner_due_priority_and_reminder() {
        let missing_owner = LeadFollowUpScheduleRequest {
            due_at: Some("2026-06-10T14:30:00Z".to_string()),
            priority: Some("high".to_string()),
            reminder_state: Some("enabled".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_lead_follow_up_schedule_request(&missing_owner),
            Err("saber_admin_follow_up_owner_required")
        );

        let invalid_due = LeadFollowUpScheduleRequest {
            owner: Some("sales@sabertech.test".to_string()),
            due_at: Some("soon".to_string()),
            priority: Some("high".to_string()),
            reminder_state: Some("enabled".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_lead_follow_up_schedule_request(&invalid_due),
            Err("saber_admin_follow_up_due_at_invalid")
        );

        let invalid_priority = LeadFollowUpScheduleRequest {
            owner: Some("sales@sabertech.test".to_string()),
            due_at: Some("2026-06-10T14:30:00Z".to_string()),
            priority: Some("immediate".to_string()),
            reminder_state: Some("enabled".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_lead_follow_up_schedule_request(&invalid_priority),
            Err("saber_admin_follow_up_priority_invalid")
        );

        let invalid_reminder = LeadFollowUpScheduleRequest {
            owner: Some("sales@sabertech.test".to_string()),
            due_at: Some("2026-06-10T14:30:00Z".to_string()),
            priority: Some("high".to_string()),
            reminder_state: Some("push".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_lead_follow_up_schedule_request(&invalid_reminder),
            Err("saber_admin_follow_up_reminder_state_invalid")
        );

        let valid = LeadFollowUpScheduleRequest {
            owner: Some("sales@sabertech.test".to_string()),
            due_at: Some("2026-06-10T14:30:00Z".to_string()),
            priority: Some("high".to_string()),
            reminder_state: Some("enabled".to_string()),
            allow_duplicate: Some(false),
            ..Default::default()
        };
        assert!(validate_lead_follow_up_schedule_request(&valid).is_ok());
    }

    #[test]
    fn saber_admin_follow_up_schedule_sql_uses_existing_tasks_and_prevents_duplicates() {
        assert!(LEAD_FOLLOW_UP_SCHEDULE_SQL.contains("insert into tasks"));
        assert!(LEAD_FOLLOW_UP_SCHEDULE_SQL.contains("'saber_admin_lead'"));
        assert!(LEAD_FOLLOW_UP_SCHEDULE_SQL.contains("'sales_follow_up'"));
        assert!(LEAD_FOLLOW_UP_SCHEDULE_SQL.contains("assigned_user_id"));
        assert!(LEAD_FOLLOW_UP_SCHEDULE_SQL.contains("priority"));
        assert!(LEAD_FOLLOW_UP_SCHEDULE_SQL.contains("due_at"));
        assert!(LEAD_FOLLOW_UP_ACTIVE_DUPLICATE_SQL.contains("status not in"));
        assert!(LEAD_FOLLOW_UP_ACTIVE_DUPLICATE_SQL.contains("completed"));
        assert!(LEAD_FOLLOW_UP_ACTIVE_DUPLICATE_SQL.contains("cancelled"));
        assert!(LEAD_FOLLOW_UP_COMPLETE_SQL.contains("set status = 'completed'"));
        assert!(LEAD_FOLLOW_UP_COMPLETE_SQL.contains("where id = $2"));
        assert!(LEAD_FOLLOW_UP_COMPLETE_SQL.contains("entity_type = 'saber_admin_lead'"));
    }

    #[test]
    fn saber_admin_follow_up_complete_validation_requires_outcome_and_redacts_audit() {
        let missing = LeadFollowUpCompleteRequest {
            outcome: Some(" ".to_string()),
        };
        assert_eq!(
            validate_lead_follow_up_complete_request(&missing),
            Err("saber_admin_follow_up_outcome_required")
        );

        let valid = LeadFollowUpCompleteRequest {
            outcome: Some("Demo scheduled".to_string()),
        };
        assert!(validate_lead_follow_up_complete_request(&valid).is_ok());

        let audit = lead_follow_up_audit_filters(
            "scheduled",
            Some("sales@sabertech.test"),
            Some("high"),
            Some("enabled"),
            Some("Private password outcome"),
            false,
        );
        let rendered = audit.to_string();
        assert!(rendered.contains("scheduled"));
        assert!(rendered.contains("sales@sabertech.test"));
        assert!(rendered.contains("high"));
        assert!(rendered.contains("enabled"));
        assert!(rendered.contains("outcome_present"));
        assert!(!rendered.contains("Private password outcome"));
        assert!(!rendered.contains("password"));
    }

    #[test]
    fn saber_admin_contact_event_validation_requires_plain_required_fields() {
        let missing_method = LeadContactEventRequest {
            contacted_at: Some("2026-06-07T12:00:00Z".to_string()),
            outcome: Some("Demo scheduled".to_string()),
            note_body: Some("Discussed operations fit".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_lead_contact_event_request(&missing_method),
            Err("saber_admin_contact_method_required")
        );

        let missing_time = LeadContactEventRequest {
            contact_method: Some("phone".to_string()),
            outcome: Some("Demo scheduled".to_string()),
            note_body: Some("Discussed operations fit".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_lead_contact_event_request(&missing_time),
            Err("saber_admin_contacted_at_required")
        );

        let invalid_method = LeadContactEventRequest {
            contact_method: Some("fax".to_string()),
            contacted_at: Some("2026-06-07T12:00:00Z".to_string()),
            outcome: Some("Demo scheduled".to_string()),
            note_body: Some("Discussed operations fit".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_lead_contact_event_request(&invalid_method),
            Err("saber_admin_contact_method_invalid")
        );

        let valid = LeadContactEventRequest {
            contact_method: Some("meeting".to_string()),
            contacted_at: Some("2026-06-07T12:00:00Z".to_string()),
            outcome: Some("Demo scheduled".to_string()),
            contacted_by: Some("Executive team".to_string()),
            note_body: Some("Discussed operations fit".to_string()),
        };
        assert!(validate_lead_contact_event_request(&valid).is_ok());
    }

    #[test]
    fn saber_admin_contact_event_sql_is_append_only_ordered_and_audited() {
        assert!(
            include_str!("../../migrations/0296_saber_admin_contact_events.sql")
                .contains("create table if not exists saber_admin_lead_contact_events")
        );
        assert!(LEAD_CONTACT_EVENTS_SQL.contains("from saber_admin_lead_contact_events"));
        assert!(LEAD_CONTACT_EVENTS_SQL.contains("order by events.contacted_at desc"));
        assert!(
            LEAD_CONTACT_EVENT_INSERT_SQL.contains("insert into saber_admin_lead_contact_events")
        );
        assert!(!LEAD_CONTACT_EVENT_INSERT_SQL
            .to_ascii_lowercase()
            .contains("update "));
        assert!(LEAD_CONTACT_EVENT_INSERT_SQL.contains("returning"));
        assert!(LEAD_CONTACT_EVENT_AUDIT_ROUTE.contains("/contact-events"));

        let audit = lead_contact_event_audit_filters(
            &LeadContactEventRequest {
                contact_method: Some("phone".to_string()),
                contacted_at: Some("2026-06-07T12:00:00Z".to_string()),
                outcome: Some("Demo scheduled".to_string()),
                contacted_by: Some("Sales executive".to_string()),
                note_body: Some("Private lead note body".to_string()),
            },
            "phone",
            Utc.with_ymd_and_hms(2026, 6, 7, 12, 0, 0).unwrap(),
        );
        let rendered = audit.to_string();
        assert!(rendered.contains("phone"));
        assert!(rendered.contains("Demo scheduled"));
        assert!(rendered.contains("note_present"));
        assert!(!rendered.contains("Private lead note body"));
    }

    #[test]
    fn saber_admin_lead_workflow_validation_requires_reasons_for_risky_changes() {
        let missing_owner_reason = LeadWorkflowRequest {
            lead_owner: Some("ops@saber.test".to_string()),
            reason: None,
            ..Default::default()
        };
        assert_eq!(
            validate_lead_workflow_request(&missing_owner_reason),
            Err("saber_admin_lead_workflow_reason_required")
        );

        let missing_disqualified_reason = LeadWorkflowRequest {
            lead_status: Some("disqualified".to_string()),
            reason: None,
            ..Default::default()
        };
        assert_eq!(
            validate_lead_workflow_request(&missing_disqualified_reason),
            Err("saber_admin_lead_workflow_reason_required")
        );

        let valid = LeadWorkflowRequest {
            lead_owner: Some("ops@saber.test".to_string()),
            lead_status: Some("contacted".to_string()),
            reason: Some("Assigned for follow up".to_string()),
            ..Default::default()
        };
        assert!(validate_lead_workflow_request(&valid).is_ok());
    }

    #[test]
    fn saber_admin_lead_workflow_supports_sales_status_contract_and_suppression_clear() {
        for (raw, normalized) in [
            ("new", "new"),
            ("contacted", "contacted"),
            ("qualified", "contacted"),
            ("demo scheduled", "demo_scheduled"),
            ("demo_scheduled", "demo_scheduled"),
            ("proposal sent", "proposal_sent"),
            ("proposal_sent", "proposal_sent"),
            ("won", "won"),
            ("converted", "won"),
            ("lost", "lost"),
            ("not a fit", "lost"),
            ("not_a_fit", "lost"),
            ("do not contact", "do_not_contact"),
            ("do_not_contact", "do_not_contact"),
        ] {
            assert_eq!(
                normalize_lead_status(Some(raw)).as_deref(),
                Some(normalized),
                "status {raw} should normalize to {normalized}"
            );
            assert!(
                validate_lead_workflow_request(&LeadWorkflowRequest {
                    lead_status: Some(raw.to_string()),
                    reason: Some("Sales workflow update".to_string()),
                    ..Default::default()
                })
                .is_ok(),
                "status {raw} should validate"
            );
        }

        let clear_request = LeadWorkflowRequest {
            clear_do_not_contact: Some(true),
            reason: Some("Lead opted back into contact".to_string()),
            ..Default::default()
        };
        assert!(validate_lead_workflow_request(&clear_request).is_ok());
        assert!(LEAD_WORKFLOW_UPDATE_SQL.contains("when $10::bool then false"));
        assert!(LEAD_WORKFLOW_UPDATE_SQL.contains("when $10::bool then null"));
        assert!(
            LEAD_WORKFLOW_UPDATE_SQL.contains("when $10::bool then 'active_trial_lead_retention'")
        );
    }

    #[test]
    fn saber_admin_lead_workflow_status_events_and_audit_cover_owner_status_and_suppression() {
        assert_eq!(
            workflow_event_type(&LeadWorkflowRequest {
                lead_status: Some("demo_scheduled".to_string()),
                reason: Some("Demo booked".to_string()),
                ..Default::default()
            }),
            "demo_scheduled"
        );
        assert_eq!(
            workflow_event_type(&LeadWorkflowRequest {
                lead_status: Some("proposal_sent".to_string()),
                reason: Some("Proposal sent".to_string()),
                ..Default::default()
            }),
            "proposal_sent"
        );
        assert_eq!(
            workflow_event_type(&LeadWorkflowRequest {
                lead_status: Some("lost".to_string()),
                reason: Some("Lead declined".to_string()),
                ..Default::default()
            }),
            "lost"
        );
        assert_eq!(
            workflow_event_type(&LeadWorkflowRequest {
                lead_status: Some("converted".to_string()),
                reason: Some("Lead became a customer".to_string()),
                ..Default::default()
            }),
            "won"
        );
        assert_eq!(
            workflow_event_type(&LeadWorkflowRequest {
                clear_do_not_contact: Some(true),
                reason: Some("Suppression cleared".to_string()),
                ..Default::default()
            }),
            "suppression_cleared"
        );

        let before = LeadWorkflowSnapshot {
            lead_owner: Some("old@saber.test".to_string()),
            lead_status: "do_not_contact".to_string(),
            follow_up_at: None,
            lead_contact_state: "suppressed".to_string(),
            converted_at: None,
            do_not_contact: true,
            suppression_reason: Some("Requested no contact".to_string()),
            suppressed_at: Some(Utc.with_ymd_and_hms(2026, 6, 3, 12, 0, 0).unwrap()),
            retention_classification: "suppressed_lead_retention".to_string(),
        };
        let after = LeadWorkflowSnapshot {
            lead_owner: Some("new@saber.test".to_string()),
            lead_status: "proposal_sent".to_string(),
            follow_up_at: None,
            lead_contact_state: "contacted".to_string(),
            converted_at: None,
            do_not_contact: false,
            suppression_reason: None,
            suppressed_at: None,
            retention_classification: "active_trial_lead_retention".to_string(),
        };
        let payload = lead_workflow_audit_filters(
            &before,
            &after,
            Some("Lead opted back in and proposal was sent"),
            Some("Private executive note"),
            false,
        );
        let rendered = payload.to_string();

        assert!(rendered.contains("owner_changed"));
        assert!(rendered.contains("status_changed"));
        assert!(rendered.contains("suppression_changed"));
        assert!(rendered.contains("previous_stage"));
        assert!(rendered.contains("Do Not Contact"));
        assert!(rendered.contains("new_stage"));
        assert!(rendered.contains("Proposal Sent"));
        assert!(rendered.contains("Lead opted back in and proposal was sent"));
        assert!(!rendered.contains("Private executive note"));
    }

    #[test]
    fn saber_admin_follow_up_task_sql_is_internal_only_and_safe() {
        assert!(LEAD_FOLLOW_UP_TASK_SQL.contains("'saber_admin_lead'"));
        assert!(LEAD_FOLLOW_UP_TASK_SQL.contains("'saber_admin'"));
        assert!(LEAD_FOLLOW_UP_TASK_SQL.contains("'internal_admin'"));
        assert!(LEAD_FOLLOW_UP_TASK_SQL.contains("company_name"));
        assert!(LEAD_FOLLOW_UP_TASK_SQL.contains("created_by_user_id"));
        assert!(!LEAD_FOLLOW_UP_TASK_SQL.contains("submitted_email"));
        assert!(!LEAD_FOLLOW_UP_TASK_SQL.contains("submitted_phone"));
    }

    #[test]
    fn saber_admin_lead_workflow_audit_payload_redacts_private_note_body() {
        let before = LeadWorkflowSnapshot {
            lead_owner: None,
            lead_status: "new".to_string(),
            follow_up_at: None,
            lead_contact_state: "uncontacted".to_string(),
            converted_at: None,
            do_not_contact: false,
            suppression_reason: None,
            suppressed_at: None,
            retention_classification: "active_trial_lead_retention".to_string(),
        };
        let after = LeadWorkflowSnapshot {
            lead_owner: Some("ops@saber.test".to_string()),
            lead_status: "contacted".to_string(),
            follow_up_at: None,
            lead_contact_state: "contacted".to_string(),
            converted_at: None,
            do_not_contact: false,
            suppression_reason: None,
            suppressed_at: None,
            retention_classification: "active_trial_lead_retention".to_string(),
        };
        let payload = lead_workflow_audit_filters(
            &before,
            &after,
            Some("Assigned for follow up"),
            Some("Private note body"),
            true,
        );
        let rendered = payload.to_string();

        assert!(rendered.contains("Assigned for follow up"));
        assert!(rendered.contains("note_present"));
        assert!(rendered.contains("task_requested"));
        assert!(!rendered.contains("Private note body"));
    }

    #[test]
    fn saber_admin_follow_up_workflow_contract_is_documented_and_enforced() {
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "Saber Tech admin follow-up workflow contract",
            "PATCH /api/saber-admin/leads/:id/workflow",
            "POST /api/saber-admin/leads/:id/notes",
            "POST /api/saber-admin/leads/:id/follow-ups",
            "PATCH /api/saber-admin/leads/:id/follow-ups/:task_id/complete",
            "POST /api/saber-admin/leads/:id/contact-events",
            "owner reassignment requires a reason",
            "private note bodies are never stored in audit payloads",
        ] {
            assert!(docs.contains(required), "missing workflow docs {required}");
        }

        let owner_without_reason = LeadWorkflowRequest {
            lead_owner: Some("new-owner@saber.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_lead_workflow_request(&owner_without_reason),
            Err("saber_admin_lead_workflow_reason_required")
        );

        let converted_without_reason = LeadWorkflowRequest {
            lead_status: Some("converted".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_lead_workflow_request(&converted_without_reason),
            Err("saber_admin_lead_workflow_reason_required")
        );

        let suppression_without_reason = LeadWorkflowRequest {
            lead_status: Some("do_not_contact".to_string()),
            mark_do_not_contact: Some(true),
            ..Default::default()
        };
        assert_eq!(
            validate_lead_workflow_request(&suppression_without_reason),
            Err("saber_admin_lead_workflow_reason_required")
        );
    }

    #[test]
    fn saber_admin_usage_route_and_sql_use_safe_aggregates_only() {
        let routes = format!("{:?}", saber_admin_routes());
        let sql = LEAD_USAGE_SQL.to_ascii_lowercase();

        assert!(routes.contains("/leads/:id/usage"));
        assert!(sql.contains("from saber_admin_trial_leads leads"));
        assert!(sql.contains("user_sessions"));
        assert!(sql.contains("loads"));
        assert!(sql.contains("documents"));
        assert!(sql.contains("search_audit_log"));
        assert!(sql.contains("load_created_count"));
        assert!(sql.contains("document_generated_count"));
        assert!(sql.contains("search_use_count"));
        assert!(sql.contains("invite_count"));
        assert!(!sql.contains("margin"));
        assert!(!sql.contains("token_hash"));
        assert!(!sql.contains("password_hash"));
        assert!(!sql.contains("private_notes"));
        assert!(!sql.contains("precise"));
        assert!(!sql.contains("coordinates"));
    }

    #[test]
    fn saber_admin_lead_detail_workspace_queries_safe_crm_sections() {
        let haystack = format!(
            "{}\n{}\n{}",
            LEAD_NOTES_SQL, LEAD_WORKFLOW_ACTIVITY_SQL, LEAD_FOLLOW_UP_TASKS_SQL
        );

        for required in [
            "saber_admin_lead_notes",
            "notes.created_at",
            "coalesce(nullif(users.email",
            "saber_admin_lead_workflow_events",
            "event_type",
            "reason",
            "tasks",
            "tasks.status",
            "tasks.queue",
            "tasks.due_at",
            "tasks.company_name = 'Saber Tech'",
        ] {
            assert!(haystack.contains(required), "missing {required}");
        }
        for ambiguous in [
            " where entity_type ",
            " and source = ",
            " and source_record_ref ",
            " and company_name ",
            " when status ",
            " when due_at ",
            " order by\n        case when status ",
        ] {
            assert!(
                !LEAD_FOLLOW_UP_TASKS_SQL.contains(ambiguous),
                "unqualified task column can break selected-lead detail queries: {ambiguous}"
            );
        }
        assert!(!haystack.contains("password"));
        assert!(!haystack.contains("private_notes"));
        assert!(!haystack.contains("margin"));
    }

    #[test]
    fn saber_admin_usage_summary_is_rule_based_and_redacted() {
        let expires = Utc.with_ymd_and_hms(2026, 6, 8, 12, 0, 0).unwrap();
        let row = LeadUsageRow {
            account_created: true,
            last_login: Some(Utc.with_ymd_and_hms(2026, 6, 2, 12, 0, 0).unwrap()),
            trial_expires_at: Some(expires),
            repeated_signup_count: 1,
            repeated_login_count: 3,
            modules_visited: vec!["search".to_string()],
            load_created_count: 1,
            document_generated_count: 1,
            search_use_count: 4,
            invite_count: 2,
            company_info_complete: true,
            executive_title_signal: false,
        };
        let summary = lead_usage_summary(row, Utc.with_ymd_and_hms(2026, 6, 6, 12, 0, 0).unwrap());
        let rendered = serde_json::to_value(summary).unwrap().to_string();

        for signal in [
            "active_trial",
            "created_first_load",
            "generated_first_document",
            "used_search",
            "invited_users",
            "repeated_logins",
        ] {
            assert!(rendered.contains(signal), "missing {signal}");
        }
        assert!(!rendered.contains("score"));
        assert!(!rendered.contains("password"));
        assert!(!rendered.contains("token"));
        assert!(!rendered.contains("margin"));
        assert!(!rendered.contains("private"));
    }

    #[test]
    fn saber_admin_hot_lead_scoring_is_explainable_without_numeric_score() {
        let row = LeadUsageRow {
            account_created: true,
            last_login: Some(Utc.with_ymd_and_hms(2026, 6, 3, 12, 0, 0).unwrap()),
            trial_expires_at: Some(Utc.with_ymd_and_hms(2026, 6, 12, 12, 0, 0).unwrap()),
            repeated_signup_count: 2,
            repeated_login_count: 4,
            modules_visited: vec!["search".to_string(), "loads".to_string()],
            load_created_count: 1,
            document_generated_count: 1,
            search_use_count: 6,
            invite_count: 2,
            company_info_complete: true,
            executive_title_signal: true,
        };
        let summary = lead_usage_summary(row, Utc.with_ymd_and_hms(2026, 6, 6, 12, 0, 0).unwrap());
        let rendered = serde_json::to_value(&summary).unwrap().to_string();

        for reason in [
            "Trial account activated",
            "Logged in multiple times",
            "Used search",
            "Created a load",
            "Generated documents",
            "Invited team members",
            "Company profile complete",
            "Executive or owner role",
        ] {
            assert!(
                summary.hot_lead_reasons.iter().any(|value| value == reason),
                "missing {reason}"
            );
        }
        assert!(rendered.contains("hot_lead_reasons"));
        assert!(!rendered.contains("score"));
        assert!(!rendered.contains("rank"));
        assert!(!rendered.contains("password"));
        assert!(!rendered.contains("token"));
        assert!(!rendered.contains("margin"));
    }

    #[test]
    fn saber_admin_hot_lead_sql_uses_complete_signup_role_and_usage_inputs() {
        let list_sql = LEAD_LIST_SQL.to_ascii_lowercase();
        let detail_sql = LEAD_DETAIL_SQL.to_ascii_lowercase();
        let usage_sql = LEAD_USAGE_SQL.to_ascii_lowercase();

        for sql in [&list_sql, &detail_sql] {
            assert!(sql.contains("leads.submitted_email"));
            assert!(sql.contains("leads.company_name"));
            assert!(sql.contains("leads.role_title"));
            assert!(sql.contains("owner"));
            assert!(sql.contains("president"));
            assert!(sql.contains("executive"));
            assert!(sql.contains("search_audit_log"));
            assert!(sql.contains("loads"));
            assert!(sql.contains("documents"));
            assert!(sql.contains("active trial"));
            assert!(sql.contains("converted"));
        }

        assert!(usage_sql.contains("company_info_complete"));
        assert!(usage_sql.contains("executive_title_signal"));
        assert!(usage_sql.contains("repeated_signup_count"));
        assert!(usage_sql.contains("repeated_login_count"));
        assert!(usage_sql.contains("load_created_count"));
        assert!(usage_sql.contains("document_generated_count"));
        assert!(usage_sql.contains("search_use_count"));
        assert!(usage_sql.contains("invite_count"));
    }

    #[test]
    fn saber_admin_lead_export_route_headers_and_audit_contract_are_owned() {
        let routes = format!("{:?}", saber_admin_routes());
        let sql = LEAD_EXPORT_SQL.to_ascii_lowercase();

        assert!(routes.contains("/leads/export"));
        assert!(routes.contains("GET"));
        assert!(sql.contains("from saber_admin_trial_leads leads"));
        assert!(sql.contains("lead_owner"));
        assert!(LEAD_EXPORT_AUDIT_ROUTE.contains("GET /api/saber-admin/leads/export"));
        assert_eq!(
            lead_export_headers(),
            vec![
                "Name",
                "Email",
                "Phone",
                "Company",
                "Role",
                "Signup Time",
                "Trial Status",
                "Pipeline Stage",
                "Contact State",
                "Lead Owner",
                "Follow-up Date",
                "Lead Source",
                "Hot Lead State",
                "Usage Summary",
            ]
        );
        assert!(sql.contains("leads.lead_status"));
        assert!(sql.contains("leads.lead_contact_state"));
        assert!(sql.contains("hot_lead_state"));
        assert!(sql.contains("$6::text = 'hot'"));
    }

    #[test]
    fn saber_admin_lead_export_csv_redacts_restricted_values_and_formats_empty_exports() {
        let empty_csv = lead_export_csv(&[]);
        assert_eq!(
            empty_csv.trim_end(),
            "Name,Email,Phone,Company,Role,Signup Time,Trial Status,Pipeline Stage,Contact State,Lead Owner,Follow-up Date,Lead Source,Hot Lead State,Usage Summary"
        );

        let record = LeadExportRecord {
            display_name: "Lead User".to_string(),
            submitted_email: "=lead@example.com".to_string(),
            submitted_phone: Some("555-0100".to_string()),
            company_name: "XYZ Xpress LTD".to_string(),
            role_title: Some("Dispatcher".to_string()),
            signup_time: Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap(),
            trial_status: "trial_created".to_string(),
            lead_status: "new".to_string(),
            lead_contact_state: "uncontacted".to_string(),
            lead_owner: Some("ops@saber.test".to_string()),
            follow_up_at: Some(Utc.with_ymd_and_hms(2026, 6, 8, 12, 0, 0).unwrap()),
            lead_source: "campaign".to_string(),
            hot_lead_state: "Hot".to_string(),
            load_created_count: 1,
            document_generated_count: 2,
            search_use_count: 3,
            invite_count: 4,
        };
        let csv = lead_export_csv(&[record]);

        assert!(csv.contains("'=lead@example.com"));
        assert!(csv.contains(",New,Uncontacted,ops@saber.test,"));
        assert!(csv.contains(",Campaign,Hot,Loads 1; Documents 2; Searches 3; Invites 4"));
        assert!(csv.contains("Loads 1; Documents 2; Searches 3; Invites 4"));
        assert!(!csv.contains("password"));
        assert!(!csv.contains("token"));
        assert!(!csv.contains("cookie"));
        assert!(!csv.contains("margin"));
        assert!(!csv.contains("private_notes"));
    }

    #[test]
    fn saber_admin_lead_export_outputs_plain_priority_and_status_labels() {
        let records = vec![
            LeadExportRecord {
                display_name: "New Lead".to_string(),
                submitted_email: "new@example.com".to_string(),
                submitted_phone: None,
                company_name: "New Co".to_string(),
                role_title: None,
                signup_time: Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap(),
                trial_status: "trial_created".to_string(),
                lead_status: "new".to_string(),
                lead_contact_state: "uncontacted".to_string(),
                lead_owner: None,
                follow_up_at: None,
                lead_source: "website".to_string(),
                hot_lead_state: "Active Trial".to_string(),
                load_created_count: 0,
                document_generated_count: 0,
                search_use_count: 0,
                invite_count: 0,
            },
            LeadExportRecord {
                display_name: "Follow Up".to_string(),
                submitted_email: "follow@example.com".to_string(),
                submitted_phone: None,
                company_name: "Follow Co".to_string(),
                role_title: None,
                signup_time: Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap(),
                trial_status: "trial_created".to_string(),
                lead_status: "qualified".to_string(),
                lead_contact_state: "contacted".to_string(),
                lead_owner: Some("exec@saber.test".to_string()),
                follow_up_at: Some(Utc.with_ymd_and_hms(2026, 6, 10, 12, 0, 0).unwrap()),
                lead_source: "referral".to_string(),
                hot_lead_state: "Hot".to_string(),
                load_created_count: 1,
                document_generated_count: 0,
                search_use_count: 0,
                invite_count: 0,
            },
            LeadExportRecord {
                display_name: "Suppressed".to_string(),
                submitted_email: "suppressed@example.com".to_string(),
                submitted_phone: None,
                company_name: "Suppressed Co".to_string(),
                role_title: None,
                signup_time: Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap(),
                trial_status: "trial_created".to_string(),
                lead_status: "do_not_contact".to_string(),
                lead_contact_state: "uncontacted".to_string(),
                lead_owner: None,
                follow_up_at: None,
                lead_source: "unknown".to_string(),
                hot_lead_state: "New".to_string(),
                load_created_count: 0,
                document_generated_count: 0,
                search_use_count: 0,
                invite_count: 0,
            },
        ];
        let csv = lead_export_csv(&records);

        assert!(csv.contains(",New,Uncontacted,"));
        assert!(csv.contains(",Contacted,Contacted,exec@saber.test,"));
        assert!(csv.contains(",Do Not Contact,Uncontacted,"));
        assert!(csv.contains(",Referral,Hot,Loads 1; Documents 0; Searches 0; Invites 0"));
        assert!(!csv.contains("do_not_contact"));
        assert!(!csv.contains("qualified"));
        assert!(!csv.contains("Active Trial"));
    }

    #[test]
    fn saber_admin_lead_export_metadata_supports_csv_and_excel_filenames() {
        let csv = lead_export_file_metadata("csv", "Lead follow up");
        assert_eq!(csv.filename, "saber-admin-leads-lead-follow-up.csv");
        assert_eq!(csv.content_type, "text/csv; charset=utf-8");

        let excel = lead_export_file_metadata("excel", "../../Lead follow up");
        assert_eq!(excel.filename, "saber-admin-leads-lead-follow-up.xls");
        assert_eq!(
            excel.content_type,
            "application/vnd.ms-excel; charset=utf-8"
        );

        let fallback = lead_export_file_metadata("pdf", "");
        assert_eq!(fallback.filename, "saber-admin-leads-export.csv");
        assert_eq!(fallback.content_type, "text/csv; charset=utf-8");
    }

    #[test]
    fn saber_admin_privacy_migration_adds_suppression_and_retention_fields() {
        let migration =
            include_str!("../../migrations/0281_saber_admin_trial_leads.sql").to_ascii_lowercase();

        for required in [
            "do_not_contact boolean not null default false",
            "suppression_reason text",
            "suppressed_at timestamptz",
            "suppressed_by_user_id uuid references users(id)",
            "retention_classification text not null default 'active_trial_lead_retention'",
            "saber_admin_trial_leads_suppression_idx",
            "saber_admin_trial_leads_retention_idx",
        ] {
            assert!(migration.contains(required), "missing {required}");
        }
    }

    #[test]
    fn saber_admin_privacy_metadata_surfaces_consent_suppression_and_retention() {
        let metadata = LeadMetadataRow {
            source_route: "/signup".to_string(),
            lead_source: "website".to_string(),
            privacy_policy_version: Some("2026-06".to_string()),
            marketing_contact_consent: false,
            phone_contact_consent: true,
            do_not_contact: true,
            suppression_reason: Some("Requested no contact".to_string()),
            suppressed_at: Some(Utc.with_ymd_and_hms(2026, 6, 3, 12, 0, 0).unwrap()),
            retention_classification: "suppressed_lead_retention".to_string(),
        };
        let detail = lead_detail_response(
            LeadListRecord {
                id: Uuid::from_u128(2),
                display_name: "Privacy Lead".to_string(),
                submitted_email: "privacy@example.com".to_string(),
                submitted_phone: Some("555-0123".to_string()),
                company_name: "Privacy Co".to_string(),
                role_title: None,
                signup_time: Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap(),
                trial_status: "trial_created".to_string(),
                last_login: None,
                account_status: "active".to_string(),
                lead_owner: None,
                lead_status: "suppressed".to_string(),
                lead_contact_state: "uncontacted".to_string(),
                contacted_at: None,
                follow_up_at: None,
                converted_at: None,
                do_not_contact: true,
                lead_source: "website".to_string(),
                hot_lead_state: "New".to_string(),
            },
            metadata,
            empty_lead_usage_summary(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        );
        let rendered = serde_json::to_value(detail).unwrap().to_string();

        assert!(rendered.contains("marketing_contact_consent"));
        assert!(rendered.contains("phone_contact_consent"));
        assert!(rendered.contains("do_not_contact"));
        assert!(rendered.contains("Requested no contact"));
        assert!(rendered.contains("suppressed_lead_retention"));
        assert!(!rendered.contains("password"));
        assert!(!rendered.contains("token"));
        assert!(!rendered.contains("cookie"));
    }

    #[test]
    fn saber_admin_suppression_requires_reason_blocks_follow_up_and_exports() {
        let request = LeadWorkflowRequest {
            mark_do_not_contact: Some(true),
            reason: None,
            ..Default::default()
        };
        assert_eq!(
            validate_lead_workflow_request(&request),
            Err("saber_admin_lead_workflow_reason_required")
        );

        let suppressed_follow_up = LeadWorkflowRequest {
            mark_do_not_contact: Some(true),
            create_follow_up_task: Some(true),
            reason: Some("Requested no contact".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_lead_workflow_request(&suppressed_follow_up),
            Err("saber_admin_lead_closed_follow_up_blocked")
        );
        let won_follow_up = LeadWorkflowRequest {
            lead_status: Some("won".to_string()),
            create_follow_up_task: Some(true),
            reason: Some("Lead became a customer".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_lead_workflow_request(&won_follow_up),
            Err("saber_admin_lead_closed_follow_up_blocked")
        );

        assert!(LEAD_WORKFLOW_UPDATE_SQL.contains("do_not_contact"));
        assert!(LEAD_WORKFLOW_UPDATE_SQL.contains("suppression_reason"));
        assert!(LEAD_WORKFLOW_UPDATE_SQL.contains("suppressed_at"));
        assert!(LEAD_EXPORT_SQL.contains("$6::text = 'do_not_contact'"));
        assert!(LEAD_FOLLOW_UP_TASK_SQL.contains("do_not_contact = false"));
    }

    #[test]
    fn saber_admin_retention_classification_is_rule_based() {
        assert_eq!(
            lead_retention_classification(true, None, None),
            "suppressed_lead_retention"
        );
        assert_eq!(
            lead_retention_classification(false, Some(Utc::now()), Some(Uuid::from_u128(1))),
            "converted_customer_retention"
        );
        assert_eq!(
            lead_retention_classification(false, None, None),
            "abandoned_trial_lead_retention"
        );
        assert_eq!(
            lead_retention_classification(false, None, Some(Uuid::from_u128(1))),
            "active_trial_lead_retention"
        );
    }

    #[test]
    fn saber_admin_security_boundary_declares_explicit_permission_matrix() {
        let policies = saber_admin_route_policies();
        let rendered = format!("{policies:?}");

        for permission in [
            SABERTECH_ADMIN_ACCESS,
            SABERTECH_AUDIT_READ,
            SABERTECH_LEADS_READ,
            SABERTECH_LEADS_UPDATE,
            SABERTECH_LEADS_EXPORT,
            SABERTECH_IMPERSONATION,
            SABERTECH_SUPPRESSION,
            SABERTECH_SYSTEM_HEALTH,
        ] {
            assert!(
                rendered.contains(permission),
                "missing permission {permission}"
            );
        }
        assert!(rendered.contains("GET /api/saber-admin/leads"));
        assert!(rendered.contains("GET /api/saber-admin/leads/export"));
        assert!(rendered.contains("PATCH /api/saber-admin/leads/:id/workflow"));
        assert!(rendered.contains("GET /api/saber-admin/system-health"));
    }

    #[test]
    fn saber_admin_security_boundary_requires_route_specific_permissions() {
        let read_user = AuthUser {
            id: Uuid::from_u128(10),
            email: "reader@saber.test".to_string(),
            display_name: "Reader".to_string(),
            company_name: Some("Saber Tech".to_string()),
            permissions: vec![
                SABERTECH_ADMIN_ACCESS.to_string(),
                SABERTECH_LEADS_READ.to_string(),
            ],
        };
        let audit_user = AuthUser {
            permissions: vec![
                SABERTECH_ADMIN_ACCESS.to_string(),
                SABERTECH_AUDIT_READ.to_string(),
            ],
            ..read_user.clone()
        };
        let export_user = AuthUser {
            permissions: vec![
                SABERTECH_ADMIN_ACCESS.to_string(),
                SABERTECH_LEADS_EXPORT.to_string(),
            ],
            ..read_user.clone()
        };
        let update_user = AuthUser {
            permissions: vec![
                SABERTECH_ADMIN_ACCESS.to_string(),
                SABERTECH_LEADS_UPDATE.to_string(),
            ],
            ..read_user.clone()
        };
        let legacy_admin_without_access = AuthUser {
            permissions: vec![
                SABERTECH_ADMIN.to_string(),
                SABERTECH_LEADS_READ.to_string(),
            ],
            ..read_user.clone()
        };

        assert!(saber_admin_can(&read_user, SaberAdminPermission::LeadRead));
        assert!(saber_admin_can(
            &audit_user,
            SaberAdminPermission::AuditRead
        ));
        assert!(!saber_admin_can(
            &read_user,
            SaberAdminPermission::AuditRead
        ));
        assert!(!saber_admin_can(
            &legacy_admin_without_access,
            SaberAdminPermission::LeadRead
        ));
        assert!(!saber_admin_can(
            &read_user,
            SaberAdminPermission::LeadExport
        ));
        assert!(!saber_admin_can(
            &read_user,
            SaberAdminPermission::LeadUpdate
        ));
        assert!(saber_admin_can(
            &export_user,
            SaberAdminPermission::LeadExport
        ));
        assert!(saber_admin_can(
            &update_user,
            SaberAdminPermission::LeadUpdate
        ));
        assert!(!saber_admin_can(
            &update_user,
            SaberAdminPermission::LeadSuppress
        ));
    }

    #[test]
    fn saber_admin_mutation_security_requires_csrf_idempotency_reason_and_suppression_permission() {
        assert_eq!(SABER_ADMIN_IDEMPOTENCY_HEADER, "idempotency-key");
        assert_eq!(
            saber_admin_idempotency_key(&HeaderMap::new()),
            Err("saber_admin_idempotency_required")
        );
        assert_eq!(
            validate_saber_admin_mutation_security(
                &LeadWorkflowRequest {
                    lead_status: Some("suppressed".to_string()),
                    mark_do_not_contact: Some(true),
                    reason: Some("Requested no contact".to_string()),
                    ..Default::default()
                },
                false,
            ),
            Err("saber_admin_suppression_permission_required")
        );
        assert_eq!(
            validate_saber_admin_mutation_security(
                &LeadWorkflowRequest {
                    lead_status: Some("suppressed".to_string()),
                    mark_do_not_contact: Some(true),
                    reason: Some("Requested no contact".to_string()),
                    ..Default::default()
                },
                true,
            ),
            Ok(())
        );
    }

    #[test]
    fn saber_admin_system_health_contract_counts_safe_operational_metrics() {
        let sql = SABER_ADMIN_SYSTEM_HEALTH_SQL.to_ascii_lowercase();

        for required in [
            "registration_volume",
            "trial_activation_count",
            "failed_signup_count",
            "auth_failure_count",
            "conversion_count",
            "saber_admin_trial_leads",
            "search_audit_log",
            "login_failed",
            "authentication_required",
            "converted_at is not null",
        ] {
            assert!(sql.contains(required), "missing {required}");
        }

        let response = saber_admin_system_health_response(
            Some(SaberAdminSystemHealthRow {
                registration_volume: 5,
                trial_activation_count: 3,
                failed_signup_count: 1,
                auth_failure_count: 2,
                conversion_count: 1,
            }),
            true,
            Some("rev-20260606-1"),
        );
        let rendered = serde_json::to_string(&response).unwrap();

        assert!(rendered.contains("registration_volume"));
        assert!(rendered.contains("trial_activation_count"));
        assert!(rendered.contains("failed_signup_count"));
        assert!(rendered.contains("auth_failure_count"));
        assert!(rendered.contains("conversion_count"));
        assert!(rendered.contains("rev-20260606-1"));
        assert!(!rendered.contains("DATABASE_URL"));
        assert!(!rendered.contains("password"));
        assert!(!rendered.contains("token"));
        assert!(!rendered.contains("cookie"));
        assert!(!rendered.contains("private"));
    }

    #[test]
    fn saber_admin_lead_metrics_contract_counts_required_dashboard_states() {
        let routes = format!("{:?}", saber_admin_routes());
        let sql = SABER_ADMIN_LEAD_METRICS_SQL.to_ascii_lowercase();

        assert!(routes.contains("/lead-metrics"));
        for required in [
            "total_leads",
            "new_leads",
            "contacted_leads",
            "follow_ups_due",
            "hot_leads",
            "conversions",
            "do_not_contact_count",
            "failed_signup_count",
            "from saber_admin_trial_leads leads",
            "$1::text is null or leads.created_at >= $1::timestamptz",
            "$2::text is null or leads.created_at < $2::timestamptz",
            "users.trial_expires_at > now()",
            "search_audit_log",
            "loads",
            "documents",
        ] {
            assert!(sql.contains(required), "missing {required}");
        }

        let response = saber_admin_lead_metrics_response(
            SaberAdminLeadMetricsRow {
                total_leads: 25,
                new_leads: 4,
                contacted_leads: 8,
                follow_ups_due: 3,
                hot_leads: 5,
                conversions: 2,
                do_not_contact_count: 1,
                failed_signup_count: 2,
            },
            LeadMetricFilters {
                date_from: Some("2026-06-01".to_string()),
                date_to: Some("2026-06-08".to_string()),
                source: None,
            },
        );
        let rendered = serde_json::to_value(response).unwrap().to_string();

        for required in [
            "Total leads",
            "New",
            "Contacted",
            "Follow-up due",
            "Hot",
            "Won",
            "Do Not Contact",
            "Failed signup",
            "/api/saber-admin/leads?status=follow_up_due",
            "date_from=2026-06-01",
            "date_to=2026-06-08",
        ] {
            assert!(rendered.contains(required), "missing {required}");
        }
        assert!(!rendered.contains("demo"));
        assert!(!rendered.contains("placeholder"));
        assert!(!rendered.contains("password"));
        assert!(!rendered.contains("token"));
    }

    #[test]
    fn saber_admin_audit_trail_is_searchable_read_only_and_redacted() {
        let routes = format!("{:?}", saber_admin_routes());
        let policies = saber_admin_route_policies();
        let sql = SABER_ADMIN_AUDIT_TRAIL_SQL.to_ascii_lowercase();

        assert!(routes.contains("/audit"));
        let policy = policies
            .iter()
            .find(|policy| policy.route == "GET /api/saber-admin/audit")
            .expect("audit route policy");
        assert_eq!(policy.permission, SABERTECH_AUDIT_READ);
        assert!(!policy.csrf_required);
        assert!(!policy.idempotency_required);
        assert!(!policy.audited);

        for required in [
            "from search_audit_log audit",
            "left join users actor",
            "audit.scope like 'saber_admin%'",
            "$1::text is null or audit.record_id = $1",
            "$2::text is null or lower(coalesce(actor.email, '')) like '%' || lower(trim($2)) || '%'",
            "$3::text is null or audit.route = $3 or audit.route like $3 || '/%'",
            "$4::text is null or audit.operation = $4",
            "$5::text is null or audit.created_at >= $5::timestamptz",
            "$6::text is null or audit.created_at < $6::timestamptz",
            "order by audit.created_at desc",
        ] {
            assert!(sql.contains(required), "missing {required}");
        }

        let filters = SaberAdminAuditFilters {
            lead_id: Some("lead-1".to_string()),
            actor: Some("exec@saber.test".to_string()),
            route: Some("GET /api/saber-admin/leads/:id".to_string()),
            operation: Some("saber_admin_lead_read".to_string()),
            date_from: Some("2026-06-01".to_string()),
            date_to: Some("2026-06-08".to_string()),
            limit: Some(50),
        };
        let record = SaberAdminAuditRecord {
            id: Uuid::from_u128(1),
            actor: "exec@saber.test".to_string(),
            route: "GET /api/saber-admin/leads/:id".to_string(),
            operation: "saber_admin_lead_read".to_string(),
            lead_id: Some("lead-1".to_string()),
            correlation_id: Some("corr-1".to_string()),
            occurred_at: Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap(),
            reason: Some(
                "Lead detail read database_url=postgres://restricted_customer".to_string(),
            ),
            before_state: serde_json::json!({"private_note":"keep internal"}),
            after_state: serde_json::json!({"result":"returned", "credential":"hidden"}),
        };
        let response = saber_admin_audit_response(vec![record], filters, None);
        let rendered = serde_json::to_value(response).unwrap().to_string();

        assert!(rendered.contains("exec@saber.test"));
        assert!(rendered.contains("saber_admin_lead_read"));
        assert!(rendered.contains("corr-1"));
        assert!(rendered.contains("returned"));
        assert!(rendered.contains("[redacted]"));
        assert!(!rendered.contains("password"));
        assert!(!rendered.contains("token"));
        assert!(!rendered.contains("cookie"));
        assert!(!rendered.contains("private_note"));
        assert!(!rendered.contains("database_url"));
        assert!(!rendered.contains("restricted_customer"));
    }

    #[test]
    fn saber_admin_system_health_empty_and_degraded_states_are_plain_and_safe() {
        let empty = saber_admin_system_health_response(
            Some(SaberAdminSystemHealthRow {
                registration_volume: 0,
                trial_activation_count: 0,
                failed_signup_count: 0,
                auth_failure_count: 0,
                conversion_count: 0,
            }),
            true,
            None,
        );
        assert_eq!(empty.status, "ready");
        assert_eq!(empty.widgets[0].value, 0);
        assert_eq!(empty.widgets[0].state, "empty");
        assert_eq!(empty.recent_deployment_state, "Not reported");

        let degraded = saber_admin_system_health_response(None, false, Some("secret-token-value"));
        let rendered = serde_json::to_string(&degraded).unwrap();

        assert_eq!(degraded.status, "degraded");
        assert_eq!(degraded.widgets.len(), 6);
        assert!(degraded
            .widgets
            .iter()
            .all(|widget| widget.state == "degraded"));
        assert!(rendered.contains("Metrics unavailable"));
        assert!(!rendered.contains("secret-token-value"));
        assert!(!rendered.contains("DATABASE_URL"));
        assert!(!rendered.contains("password"));
        assert!(!rendered.contains("cookie"));
    }

    #[test]
    fn saber_admin_production_smoke_coverage_is_repeatable_and_route_documented() {
        let smoke = include_str!("../../../docs/saber-admin-production-smoke-tests.md");
        let script = include_str!("../../../scripts/saber-admin-production-smoke-check.ps1");
        let routes = include_str!("../../../apiroutes.md");
        let smoke_lower = smoke.to_ascii_lowercase();
        let routes_lower = routes.to_ascii_lowercase();

        for required in [
            "Saber Tech Admin Production Smoke Tests",
            "GET /api/auth/session",
            "POST /api/auth/login",
            "/saber-admin",
            "GET /api/saber-admin/leads",
            "GET /api/saber-admin/lead-metrics",
            "GET /api/saber-admin/leads/export",
            "GET /api/saber-admin/leads/:id",
            "GET /api/saber-admin/leads/:id/usage",
            "GET /api/saber-admin/audit",
            "PATCH /api/saber-admin/leads/:id/workflow",
            "POST /api/saber-admin/leads/:id/notes",
            "POST /api/saber-admin/leads/:id/follow-ups",
            "PATCH /api/saber-admin/leads/:id/follow-ups/:task_id/complete",
            "POST /api/saber-admin/leads/:id/contact-events",
            "GET /api/saber-admin/system-health",
            "internal admin login",
            "lead list",
            "lead detail",
            "note creation",
            "contact event creation",
            "follow-up scheduling",
            "lead update",
            "export",
            "export denial",
            "export allow",
            "suppression",
            "SABER_ADMIN_SMOKE_EMAIL",
            "SABER_ADMIN_SMOKE_PASSWORD",
            "SABER_ADMIN_SMOKE_BASE_URL",
            "environment-provided credentials only",
            "Never store admin credentials in repo",
            "forbidden access for a non-admin user",
            "no panics",
            "failed-resource loops",
            "raw 403 spam",
            "auth redirect loops",
            "no demo or placeholder lead data",
            "scripts/saber-admin-production-smoke-check.ps1",
        ] {
            assert!(
                smoke_lower.contains(&required.to_ascii_lowercase())
                    || routes_lower.contains(&required.to_ascii_lowercase()),
                "missing Saber admin smoke coverage text {required}"
            );
        }

        for required in [
            "Saber Tech admin production smoke check passed.",
            "docs/saber-admin-production-smoke-tests.md",
            "apiroutes.md",
            "SABER_ADMIN_SMOKE_EMAIL",
            "SABER_ADMIN_SMOKE_PASSWORD",
            "SABER_ADMIN_SMOKE_BASE_URL",
            "Invoke-WebRequest",
            "WebRequestSession",
            "POST /api/auth/login",
            "GET /api/auth/session",
            "GET /api/saber-admin/leads/export",
            "PATCH /api/saber-admin/leads/:id/workflow",
            "POST /api/saber-admin/leads/:id/notes",
            "POST /api/saber-admin/leads/:id/follow-ups",
            "POST /api/saber-admin/leads/:id/contact-events",
            "GET /api/saber-admin/audit",
            "raw 403 spam",
            "placeholder lead data",
        ] {
            assert!(
                script.contains(required),
                "missing Saber admin smoke script check {required}"
            );
        }

        assert!(routes.contains("Saber Tech admin production smoke coverage"));
        assert!(routes
            .contains("saber_admin_production_smoke_coverage_is_repeatable_and_route_documented"));
    }

    #[test]
    fn saber_admin_route_documentation_gate_covers_every_policy_contract() {
        let docs = include_str!("../../../apiroutes.md");

        for policy in saber_admin_route_policies()
            .into_iter()
            .filter(|policy| policy.route.contains("/api/saber-admin"))
        {
            assert!(
                docs.contains(policy.route),
                "missing Saber Tech admin route documentation for {}",
                policy.route
            );
            assert!(
                docs.contains(policy.permission),
                "missing Saber Tech admin permission documentation for {}",
                policy.route
            );

            if policy.csrf_required {
                assert!(
                    docs.contains("x-sabertms-csrf: saber-admin.v1"),
                    "missing Saber Tech admin CSRF documentation for {}",
                    policy.route
                );
            }
            if policy.idempotency_required {
                assert!(
                    docs.contains("idempotency-key"),
                    "missing Saber Tech admin idempotency documentation for {}",
                    policy.route
                );
            }
            if policy.rate_limit.is_some() {
                assert!(
                    docs.to_ascii_lowercase().contains("rate limit"),
                    "missing Saber Tech admin rate-limit documentation for {}",
                    policy.route
                );
            }
            if policy.audited {
                assert!(
                    docs.to_ascii_lowercase().contains("audit logging")
                        || docs
                            .to_ascii_lowercase()
                            .contains("writes search_audit_log"),
                    "missing Saber Tech admin audit documentation for {}",
                    policy.route
                );
            }
        }

        for required in [
            "Saber Tech admin route documentation gate",
            "request contract",
            "response contract",
            "stable error body",
            "Saber Tech admin API route documentation gate",
            "separate from the TMS Admin section",
        ] {
            assert!(
                docs.contains(required),
                "missing Saber Tech admin route documentation gate text {required}"
            );
        }
    }
}
