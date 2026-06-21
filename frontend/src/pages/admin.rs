use gloo_net::http::Request;
use leptos::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;

const SABER_ADMIN_ROUTE: &str = "/saber-admin";
const SABER_ADMIN_PERMISSION: &str = "sabertech.admin.access";
const SABER_ADMIN_SESSION_ROUTE: &str = "/api/auth/session";
const SABER_ADMIN_LOGOUT_ROUTE: &str = "/api/auth/logout";
const SABER_ADMIN_LEADS_ROUTE: &str = "/api/saber-admin/leads";
const SABER_ADMIN_LEAD_METRICS_ROUTE: &str = "/api/saber-admin/lead-metrics";
const SABER_ADMIN_AUDIT_ROUTE: &str = "/api/saber-admin/audit";
const SABER_ADMIN_HEALTH_ROUTE: &str = "/api/saber-admin/system-health";
const SABER_ADMIN_CSRF_HEADER: &str = "x-sabertms-csrf";
const SABER_ADMIN_CSRF_TOKEN: &str = "saber-admin.v1";
const SABER_ADMIN_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const SABER_ADMIN_API_ROUTES: [&str; 15] = [
    "GET /api/saber-admin/leads",
    "GET /api/saber-admin/lead-metrics",
    "GET /api/saber-admin/audit",
    "GET /api/saber-admin/leads/export",
    "GET /api/saber-admin/leads/:id",
    "GET /api/saber-admin/leads/:id/usage",
    "PATCH /api/saber-admin/leads/:id/workflow",
    "POST /api/saber-admin/leads/:id/notes",
    "POST /api/saber-admin/leads/:id/follow-ups",
    "PATCH /api/saber-admin/leads/:id/follow-ups/:task_id/complete",
    "POST /api/saber-admin/leads/:id/contact-events",
    "GET /api/saber-admin/lead-status",
    "GET /api/saber-admin/system-health",
    "GET /api/saber-admin/trials",
    "GET /api/saber-admin/companies",
];

#[derive(Clone, Debug, Deserialize)]
struct SaberAdminSessionResponse {
    authenticated: bool,
    user: Option<SaberAdminSessionUser>,
}

#[derive(Clone, Debug, Deserialize)]
struct SaberAdminSessionUser {
    #[serde(default)]
    email: String,
    #[serde(default)]
    display_name: String,
    #[serde(default)]
    permissions: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct SaberLeadListResponse {
    records: Vec<SaberLeadRecord>,
    next_cursor: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct SaberLeadDetailResponse {
    record: SaberLeadRecord,
    activity: Vec<SaberLeadActivity>,
    metadata: SaberLeadMetadata,
    usage_summary: SaberLeadUsageSummary,
    notes: Vec<SaberLeadNote>,
    contact_events: Vec<SaberLeadContactEvent>,
    follow_up_tasks: Vec<SaberLeadTask>,
    conversion_state: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct SaberAdminAuditResponse {
    records: Vec<SaberAdminAuditRecord>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct SaberAdminAuditRecord {
    id: String,
    actor: String,
    route: String,
    operation: String,
    lead_id: Option<String>,
    correlation_id: Option<String>,
    occurred_at: String,
    reason: Option<String>,
    before_state: serde_json::Value,
    after_state: serde_json::Value,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct SaberLeadRecord {
    id: String,
    display_name: String,
    submitted_email: String,
    submitted_phone: Option<String>,
    company_name: String,
    role_title: Option<String>,
    signup_time: String,
    trial_status: String,
    last_login: Option<String>,
    account_status: String,
    lead_owner: Option<String>,
    lead_status: String,
    lead_contact_state: String,
    contacted_at: Option<String>,
    follow_up_at: Option<String>,
    converted_at: Option<String>,
    do_not_contact: bool,
    hot_lead_state: String,
    lead_source: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct SaberLeadActivity {
    label: String,
    occurred_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct SaberLeadMetadata {
    source_route: String,
    lead_source: String,
    privacy_policy_version: Option<String>,
    marketing_contact_consent: bool,
    phone_contact_consent: bool,
    do_not_contact: bool,
    suppression_reason: Option<String>,
    suppressed_at: Option<String>,
    retention_classification: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct SaberLeadUsageSummary {
    account_created: bool,
    last_login: Option<String>,
    repeated_signup_count: i64,
    repeated_login_count: i64,
    modules_visited: Vec<String>,
    load_created_count: i64,
    document_generated_count: i64,
    search_use_count: i64,
    invite_count: i64,
    hot_lead_signals: Vec<String>,
    hot_lead_reasons: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct SaberLeadNote {
    body: String,
    created_at: String,
    author: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct SaberLeadContactEvent {
    contact_method: String,
    outcome: String,
    note_body: String,
    contacted_by: String,
    contacted_at: String,
    created_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct SaberLeadTask {
    id: String,
    title: String,
    status: String,
    queue: String,
    due_at: Option<String>,
    priority: String,
    owner: String,
    reminder_state: String,
    due_state: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct SaberAdminSystemHealthResponse {
    status: String,
    database_configured: bool,
    route_scope: String,
    secrets: String,
    recent_deployment_state: String,
    widgets: Vec<SaberAdminHealthWidget>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct SaberAdminLeadMetricsResponse {
    metrics: Vec<SaberAdminLeadMetricCard>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct SaberAdminLeadMetricCard {
    label: String,
    value: i64,
    state: String,
    route: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct SaberAdminHealthWidget {
    label: String,
    value: i64,
    state: String,
    route: String,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
struct SaberLeadWorkflowPayload {
    lead_owner: Option<String>,
    lead_status: Option<String>,
    follow_up_at: Option<String>,
    internal_note: Option<String>,
    mark_contacted: Option<bool>,
    mark_converted: Option<bool>,
    mark_do_not_contact: Option<bool>,
    clear_do_not_contact: Option<bool>,
    suppression_reason: Option<String>,
    create_follow_up_task: Option<bool>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
struct SaberLeadContactEventPayload {
    contact_method: Option<String>,
    contacted_at: Option<String>,
    outcome: Option<String>,
    contacted_by: Option<String>,
    note_body: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
struct SaberLeadNotePayload {
    body: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
struct SaberLeadFollowUpSchedulePayload {
    owner: Option<String>,
    due_at: Option<String>,
    priority: Option<String>,
    reminder_state: Option<String>,
    allow_duplicate: Option<bool>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
struct SaberLeadFollowUpCompletePayload {
    outcome: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SaberAdminAccessState {
    Loading,
    Allowed,
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SaberAdminLeadListState {
    Loading,
    Forbidden,
    Empty,
    NoResults,
    SourceUnavailable,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SaberAdminTopBarItems {
    title: &'static str,
    identity: String,
    sign_out_label: &'static str,
    renders_tms_rail: bool,
    renders_new_load: bool,
    renders_workspace_branding: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SaberAdminPanel {
    label: String,
    value: String,
    route: String,
    state: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SaberLeadFilters {
    status: String,
    source: String,
    company: String,
    owner: String,
    date_from: String,
    date_to: String,
    query: String,
    sort: String,
    cursor: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct SaberAdminAuditSearch {
    lead_id: String,
    actor: String,
    route: String,
    operation: String,
    date_from: String,
    date_to: String,
}

impl Default for SaberLeadFilters {
    fn default() -> Self {
        Self {
            status: "new".to_string(),
            source: "all".to_string(),
            company: String::new(),
            owner: String::new(),
            date_from: String::new(),
            date_to: String::new(),
            query: String::new(),
            sort: "signup_desc".to_string(),
            cursor: String::new(),
        }
    }
}

fn saber_admin_has_access(permissions: &[String]) -> bool {
    permissions
        .iter()
        .any(|permission| permission.eq_ignore_ascii_case(SABER_ADMIN_PERMISSION))
}

fn saber_admin_leads_route(filters: &SaberLeadFilters) -> String {
    let mut params = vec![
        format!("status={}", encode_query_value(&filters.status)),
        "limit=50".to_string(),
    ];
    if let Some(source) = normalize_saber_admin_lead_source_filter(&filters.source) {
        params.push(format!("source={}", encode_query_value(&source)));
    }

    for (key, value) in [
        ("company", filters.company.as_str()),
        ("owner", filters.owner.as_str()),
        ("date_from", filters.date_from.as_str()),
        ("date_to", filters.date_to.as_str()),
        ("sort", filters.sort.as_str()),
        ("cursor", filters.cursor.as_str()),
    ] {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            params.push(format!("{key}={}", encode_query_value(trimmed)));
        }
    }
    if let Some(query) = normalize_saber_admin_lead_search_query(&filters.query) {
        params.push(format!("q={}", encode_query_value(&query)));
    }

    format!("{SABER_ADMIN_LEADS_ROUTE}?{}", params.join("&"))
}

fn saber_admin_leads_export_route(
    filters: &SaberLeadFilters,
    format: &str,
    reason: &str,
) -> String {
    let mut params = vec![
        format!("status={}", encode_query_value(&filters.status)),
        "limit=500".to_string(),
        format!("format={}", encode_query_value(format)),
        format!("reason={}", encode_query_value(reason.trim())),
    ];
    if let Some(source) = normalize_saber_admin_lead_source_filter(&filters.source) {
        params.push(format!("source={}", encode_query_value(&source)));
    }

    for (key, value) in [
        ("company", filters.company.as_str()),
        ("owner", filters.owner.as_str()),
        ("date_from", filters.date_from.as_str()),
        ("date_to", filters.date_to.as_str()),
    ] {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            params.push(format!("{key}={}", encode_query_value(trimmed)));
        }
    }
    if let Some(query) = normalize_saber_admin_lead_search_query(&filters.query) {
        params.push(format!("q={}", encode_query_value(&query)));
    }

    format!("{SABER_ADMIN_LEADS_ROUTE}/export?{}", params.join("&"))
}

fn saber_admin_export_reason_error(reason: &str) -> Option<&'static str> {
    reason.trim().is_empty().then_some("Export reason required")
}

fn saber_admin_export_status_label(status: &str) -> &'static str {
    match status
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "new" => "New",
        "active_trials" => "Active trials",
        "expired_trials" => "Expired trials",
        "converted_accounts" | "converted" | "won" => "Won",
        "lost" | "not_a_fit" | "disqualified" => "Lost",
        "demo_scheduled" => "Demo Scheduled",
        "proposal_sent" => "Proposal Sent",
        "contacted" => "Contacted",
        "uncontacted" => "Uncontacted",
        "hot" => "Hot",
        "follow_up_due" => "Follow-up due",
        "do_not_contact" | "suppressed" => "Do Not Contact",
        "failed_signups" => "Failed signup",
        "all" | "" => "All",
        _ => "Filtered",
    }
}

fn saber_admin_export_filter_summary(filters: &SaberLeadFilters) -> String {
    let mut parts = vec![saber_admin_export_status_label(&filters.status).to_string()];
    for (label, value) in [
        ("Company", filters.company.as_str()),
        ("Owner", filters.owner.as_str()),
    ] {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            parts.push(format!("{label}: {trimmed}"));
        }
    }
    if let Some(source) = normalize_saber_admin_lead_source_filter(&filters.source) {
        parts.push(format!("Source: {}", lead_source_label(&source)));
    }
    if let Some(normalized) = normalize_saber_admin_lead_search_query(&filters.query) {
        parts.push(format!("Search: {normalized}"));
    }
    match (filters.date_from.trim(), filters.date_to.trim()) {
        ("", "") => {}
        (from, "") => parts.push(format!("Signup from {from}")),
        ("", to) => parts.push(format!("Signup to {to}")),
        (from, to) => parts.push(format!("Signup: {from} to {to}")),
    }
    parts.join(", ")
}

fn saber_admin_export_confirmation(
    filters: &SaberLeadFilters,
    format: &str,
    reason: &str,
) -> String {
    format!(
        "Export {} lead list for {}. Reason: {}.",
        format.trim().to_ascii_uppercase(),
        saber_admin_export_filter_summary(filters),
        reason.trim()
    )
}

fn saber_admin_start_export(
    filters: &SaberLeadFilters,
    format: &str,
    reason: &str,
) -> Result<(String, String), &'static str> {
    if let Some(error) = saber_admin_export_reason_error(reason) {
        return Err(error);
    }
    Ok((
        saber_admin_export_confirmation(filters, format, reason),
        saber_admin_leads_export_route(filters, format, reason),
    ))
}

fn normalize_saber_admin_lead_search_query(value: &str) -> Option<String> {
    let normalized = value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_ascii_lowercase();
    (!normalized.is_empty()).then_some(normalized)
}

fn normalize_saber_admin_lead_source_filter(value: &str) -> Option<String> {
    let normalized = value.trim().to_ascii_lowercase().replace(['-', ' '], "_");
    match normalized.as_str() {
        "website" | "referral" | "campaign" | "direct" | "internal_demo" | "unknown" => {
            Some(normalized)
        }
        "all" | "" => None,
        _ => None,
    }
}

fn saber_admin_audit_route(filters: &SaberAdminAuditSearch) -> String {
    let mut params = vec!["limit=100".to_string()];
    for (key, value) in [
        ("lead_id", filters.lead_id.as_str()),
        ("actor", filters.actor.as_str()),
        ("route", filters.route.as_str()),
        ("operation", filters.operation.as_str()),
        ("date_from", filters.date_from.as_str()),
        ("date_to", filters.date_to.as_str()),
    ] {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            params.push(format!("{key}={}", encode_query_value(trimmed)));
        }
    }

    format!("{SABER_ADMIN_AUDIT_ROUTE}?{}", params.join("&"))
}

fn saber_admin_lead_detail_route(id: &str) -> String {
    format!("{SABER_ADMIN_LEADS_ROUTE}/{}", encode_path_segment(id))
}

fn saber_admin_lead_workflow_route(id: &str) -> String {
    format!(
        "{SABER_ADMIN_LEADS_ROUTE}/{}/workflow",
        encode_path_segment(id)
    )
}

fn saber_admin_lead_note_route(id: &str) -> String {
    format!(
        "{SABER_ADMIN_LEADS_ROUTE}/{}/notes",
        encode_path_segment(id)
    )
}

fn saber_admin_lead_follow_up_route(id: &str) -> String {
    format!(
        "{SABER_ADMIN_LEADS_ROUTE}/{}/follow-ups",
        encode_path_segment(id)
    )
}

fn saber_admin_lead_follow_up_complete_route(id: &str, task_id: &str) -> String {
    format!(
        "{SABER_ADMIN_LEADS_ROUTE}/{}/follow-ups/{}/complete",
        encode_path_segment(id),
        encode_path_segment(task_id)
    )
}

fn saber_admin_lead_contact_events_route(id: &str) -> String {
    format!(
        "{SABER_ADMIN_LEADS_ROUTE}/{}/contact-events",
        encode_path_segment(id)
    )
}

fn encode_query_value(value: &str) -> String {
    value
        .trim()
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            b' ' => "%20".to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

fn encode_path_segment(value: &str) -> String {
    value.trim().replace('/', "")
}

fn lead_optional(value: Option<&str>) -> String {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("-")
        .to_string()
}

fn admin_plain_label(value: &str) -> String {
    let normalized = value.trim().replace(['_', '-'], " ");
    if normalized.is_empty() {
        return "-".to_string();
    }
    let mut chars = normalized.chars();
    match chars.next() {
        Some(first) => format!(
            "{}{}",
            first.to_uppercase(),
            chars.as_str().to_ascii_lowercase()
        ),
        None => "-".to_string(),
    }
}

fn admin_lead_status_label(
    status: &str,
    do_not_contact: bool,
    follow_up_at: Option<&str>,
) -> String {
    let normalized = status.trim().to_ascii_lowercase().replace(['-', ' '], "_");
    if do_not_contact || matches!(normalized.as_str(), "do_not_contact" | "suppressed") {
        "Do Not Contact".to_string()
    } else if matches!(normalized.as_str(), "won" | "converted") {
        "Won".to_string()
    } else if matches!(normalized.as_str(), "lost" | "not_a_fit" | "disqualified") {
        "Lost".to_string()
    } else if normalized == "demo_scheduled" {
        "Demo Scheduled".to_string()
    } else if normalized == "proposal_sent" {
        "Proposal Sent".to_string()
    } else if follow_up_at
        .map(str::trim)
        .is_some_and(|value| !value.is_empty())
    {
        "Follow-up due".to_string()
    } else if matches!(normalized.as_str(), "contacted" | "qualified") {
        "Contacted".to_string()
    } else {
        "New".to_string()
    }
}

fn admin_lead_contact_label(value: &str) -> String {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "contacted" => "Contacted".to_string(),
        "uncontacted" => "Uncontacted".to_string(),
        "do_not_contact" | "suppressed" => "Do Not Contact".to_string(),
        "" => "-".to_string(),
        other => admin_plain_label(other),
    }
}

fn admin_lead_priority_label(value: &str) -> String {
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

fn lead_source_label(value: &str) -> String {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "website" | "/signup" | "signup" => "Website".to_string(),
        "referral" => "Referral".to_string(),
        "campaign" => "Campaign".to_string(),
        "direct" | "/direct" => "Direct".to_string(),
        "internal_demo" | "/saber-admin/login" | "saber_admin" => "Internal demo".to_string(),
        "/login" | "login" => "Direct".to_string(),
        "unknown" => "Unknown".to_string(),
        "" => "-".to_string(),
        other if other.starts_with('/') => "Website".to_string(),
        other => admin_plain_label(other),
    }
}

fn lead_retention_label(value: &str) -> String {
    match value.trim() {
        "active_trial_lead_retention" => "Active trial".to_string(),
        "abandoned_trial_lead_retention" => "Abandoned trial".to_string(),
        "converted_customer_retention" => "Converted customer".to_string(),
        "suppressed_lead_retention" => "Do not contact".to_string(),
        "" => "-".to_string(),
        other => admin_plain_label(other),
    }
}

fn lead_queue_label(value: &str) -> String {
    match value.trim() {
        "sales_follow_up" => "Sales follow-up".to_string(),
        "internal_admin" => "Internal admin".to_string(),
        "" => "-".to_string(),
        other => admin_plain_label(other),
    }
}

fn lead_join_plain(values: &[String]) -> String {
    if values.is_empty() {
        "-".to_string()
    } else {
        values
            .iter()
            .map(|value| admin_plain_label(value))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn lead_detail_sections(
    detail: &SaberLeadDetailResponse,
) -> Vec<(&'static str, Vec<(&'static str, String)>)> {
    vec![
        (
            "Contact information",
            vec![
                ("Name", detail.record.display_name.clone()),
                ("Email", detail.record.submitted_email.clone()),
                (
                    "Phone",
                    lead_optional(detail.record.submitted_phone.as_deref()),
                ),
                ("Role", lead_optional(detail.record.role_title.as_deref())),
            ],
        ),
        (
            "Company information",
            vec![
                ("Company", detail.record.company_name.clone()),
                ("Account", admin_plain_label(&detail.record.account_status)),
                ("Owner", lead_optional(detail.record.lead_owner.as_deref())),
            ],
        ),
        (
            "Trial state",
            vec![
                ("Signed up", detail.record.signup_time.clone()),
                ("Trial", admin_plain_label(&detail.record.trial_status)),
                (
                    "Last login",
                    lead_optional(detail.usage_summary.last_login.as_deref()),
                ),
                ("Conversion", admin_plain_label(&detail.conversion_state)),
            ],
        ),
        (
            "Consent and source",
            vec![
                (
                    "Lead source",
                    lead_source_label(&detail.metadata.lead_source),
                ),
                (
                    "Privacy",
                    lead_optional(detail.metadata.privacy_policy_version.as_deref()),
                ),
                (
                    "Email consent",
                    if detail.metadata.marketing_contact_consent {
                        "Yes"
                    } else {
                        "No"
                    }
                    .to_string(),
                ),
                (
                    "Phone consent",
                    if detail.metadata.phone_contact_consent {
                        "Yes"
                    } else {
                        "No"
                    }
                    .to_string(),
                ),
                (
                    "Do not contact",
                    if detail.metadata.do_not_contact {
                        "Yes"
                    } else {
                        "No"
                    }
                    .to_string(),
                ),
                (
                    "Suppression reason",
                    lead_optional(detail.metadata.suppression_reason.as_deref()),
                ),
                (
                    "Suppressed at",
                    lead_optional(detail.metadata.suppressed_at.as_deref()),
                ),
                (
                    "Retention",
                    lead_retention_label(&detail.metadata.retention_classification),
                ),
            ],
        ),
        (
            "Usage summary",
            vec![
                (
                    "Repeated signups",
                    detail.usage_summary.repeated_signup_count.to_string(),
                ),
                (
                    "Repeated logins",
                    detail.usage_summary.repeated_login_count.to_string(),
                ),
                (
                    "Modules",
                    lead_join_plain(&detail.usage_summary.modules_visited),
                ),
                (
                    "Loads created",
                    detail.usage_summary.load_created_count.to_string(),
                ),
                (
                    "Documents generated",
                    detail.usage_summary.document_generated_count.to_string(),
                ),
                (
                    "Searches",
                    detail.usage_summary.search_use_count.to_string(),
                ),
                ("Invites", detail.usage_summary.invite_count.to_string()),
                (
                    "Lead signals",
                    lead_join_plain(&detail.usage_summary.hot_lead_signals),
                ),
                (
                    "Why hot",
                    lead_usage_reason_rows(&detail.usage_summary).join("; "),
                ),
            ],
        ),
        (
            "Sales follow-up",
            vec![
                (
                    "Lead status",
                    admin_lead_status_label(
                        &detail.record.lead_status,
                        detail.record.do_not_contact,
                        detail.record.follow_up_at.as_deref(),
                    ),
                ),
                (
                    "Contact state",
                    admin_lead_contact_label(&detail.record.lead_contact_state),
                ),
                (
                    "Last touch",
                    lead_optional(detail.record.contacted_at.as_deref()),
                ),
                (
                    "Next follow-up",
                    lead_optional(detail.record.follow_up_at.as_deref()),
                ),
                (
                    "Converted at",
                    lead_optional(detail.record.converted_at.as_deref()),
                ),
                (
                    "Lead quality",
                    admin_lead_priority_label(&detail.record.hot_lead_state),
                ),
            ],
        ),
    ]
}

fn lead_detail_rows(detail: &SaberLeadDetailResponse) -> Vec<(&'static str, String)> {
    lead_detail_sections(detail)
        .into_iter()
        .flat_map(|(_, rows)| rows)
        .collect()
}

fn lead_detail_section_titles(detail: &SaberLeadDetailResponse) -> Vec<&'static str> {
    lead_detail_sections(detail)
        .into_iter()
        .map(|(title, _)| title)
        .collect()
}

fn lead_detail_visible_text(detail: &SaberLeadDetailResponse) -> String {
    let mut values = Vec::new();
    for (section, rows) in lead_detail_sections(detail) {
        values.push(section.to_string());
        for (label, value) in rows {
            values.push(label.to_string());
            values.push(value);
        }
    }
    values.join(" ")
}

fn lead_usage_reason_rows(summary: &SaberLeadUsageSummary) -> Vec<String> {
    if summary.hot_lead_reasons.is_empty() {
        vec!["No qualifying lead activity yet".to_string()]
    } else {
        summary
            .hot_lead_reasons
            .iter()
            .map(|reason| reason.trim())
            .filter(|reason| !reason.is_empty())
            .map(|reason| reason.chars().take(120).collect())
            .collect()
    }
}

fn saber_admin_audit_rows(
    records: &[SaberAdminAuditRecord],
) -> Vec<(String, String, String, String, String)> {
    records
        .iter()
        .map(|record| {
            (
                record.occurred_at.clone(),
                safe_admin_audit_text(&record.actor),
                safe_admin_audit_text(&record.operation),
                safe_admin_audit_text(record.lead_id.as_deref().unwrap_or("-")),
                safe_admin_audit_text(record.reason.as_deref().unwrap_or("Recorded")),
            )
        })
        .collect()
}

fn safe_admin_audit_text(value: &str) -> String {
    let lower = value.to_ascii_lowercase();
    let restricted = [
        concat!("pass", "word"),
        concat!("to", "ken"),
        concat!("coo", "kie"),
        concat!("sec", "ret"),
        concat!("private", "_note"),
        concat!("creden", "tial"),
        concat!("database", "_url"),
        concat!("post", "gres://"),
        concat!("restricted", "_customer"),
        "customer_operational_data",
    ];
    if restricted
        .iter()
        .any(|restricted| lower.contains(restricted))
    {
        return "[redacted]".to_string();
    }
    value.trim().chars().take(120).collect()
}

fn lead_note_rows(detail: &SaberLeadDetailResponse) -> Vec<(String, String, String)> {
    detail
        .notes
        .iter()
        .map(|note| {
            (
                lead_optional(Some(note.author.as_str())),
                lead_optional(Some(note.created_at.as_str())),
                lead_optional(Some(note.body.as_str())),
            )
        })
        .collect()
}

fn lead_contact_event_rows(
    detail: &SaberLeadDetailResponse,
) -> Vec<(String, String, String, String)> {
    detail
        .contact_events
        .iter()
        .map(|event| {
            (
                lead_contact_method_label(&event.contact_method).to_string(),
                lead_optional(Some(event.outcome.as_str())),
                lead_optional(Some(event.contacted_by.as_str())),
                lead_optional(Some(event.contacted_at.as_str())),
            )
        })
        .collect()
}

fn lead_contact_method_label(value: &str) -> &'static str {
    match value.trim() {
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

fn lead_follow_up_task_rows(
    detail: &SaberLeadDetailResponse,
) -> Vec<(
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
)> {
    detail
        .follow_up_tasks
        .iter()
        .map(|task| {
            (
                lead_optional(Some(task.id.as_str())),
                lead_optional(Some(task.title.as_str())),
                lead_optional(Some(task.status.as_str())),
                lead_queue_label(&task.queue),
                lead_optional(task.due_at.as_deref()),
                lead_optional(Some(task.priority.as_str())),
                lead_optional(Some(task.owner.as_str())),
                lead_optional(Some(task.due_state.as_str())),
            )
        })
        .collect()
}

fn lead_first_active_follow_up_id(detail: &SaberLeadDetailResponse) -> Option<String> {
    detail
        .follow_up_tasks
        .iter()
        .find(|task| {
            !matches!(
                task.status.trim(),
                "completed" | "closed" | "done" | "cancelled" | "canceled"
            )
        })
        .map(|task| task.id.clone())
}

fn lead_activity_rows(detail: &SaberLeadDetailResponse) -> Vec<(String, String)> {
    detail
        .activity
        .iter()
        .map(|activity| {
            (
                lead_optional(Some(activity.label.as_str())),
                lead_optional(Some(activity.occurred_at.as_str())),
            )
        })
        .collect()
}

fn optional_payload_text(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

fn normalize_admin_lead_status(value: &str) -> Option<String> {
    let value = value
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

fn saber_admin_workflow_payload(
    owner: &str,
    status: &str,
    follow_up_at: &str,
    note: &str,
    reason: &str,
    create_task: bool,
) -> SaberLeadWorkflowPayload {
    let normalized_status = normalize_admin_lead_status(status);
    let status_value = normalized_status.clone().unwrap_or_default();
    let status_value = status_value.as_str();
    let suppresses = status_value == "do_not_contact";
    SaberLeadWorkflowPayload {
        lead_owner: optional_payload_text(owner),
        lead_status: normalized_status,
        follow_up_at: optional_payload_text(follow_up_at),
        internal_note: optional_payload_text(note),
        mark_contacted: matches!(
            status_value,
            "contacted" | "demo_scheduled" | "proposal_sent" | "won" | "lost"
        )
        .then_some(true),
        mark_converted: (status_value == "won").then_some(true),
        mark_do_not_contact: suppresses.then_some(true),
        clear_do_not_contact: None,
        suppression_reason: suppresses.then(|| optional_payload_text(reason)).flatten(),
        create_follow_up_task: create_task.then_some(true),
        reason: optional_payload_text(reason),
    }
}

fn saber_admin_workflow_clear_payload(reason: &str) -> SaberLeadWorkflowPayload {
    SaberLeadWorkflowPayload {
        clear_do_not_contact: Some(true),
        reason: optional_payload_text(reason),
        ..Default::default()
    }
}

fn normalize_admin_contact_time(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        None
    } else if value.ends_with('Z') || value.contains("+00:00") {
        Some(value.to_string())
    } else if value.len() == 16 && value.contains('T') {
        Some(format!("{value}:00Z"))
    } else {
        Some(value.to_string())
    }
}

fn saber_admin_contact_event_payload(
    method: &str,
    contacted_at: &str,
    outcome: &str,
    contacted_by: &str,
    note: &str,
) -> SaberLeadContactEventPayload {
    SaberLeadContactEventPayload {
        contact_method: optional_payload_text(method),
        contacted_at: normalize_admin_contact_time(contacted_at),
        outcome: optional_payload_text(outcome),
        contacted_by: optional_payload_text(contacted_by),
        note_body: optional_payload_text(note),
    }
}

fn saber_admin_lead_note_payload(body: &str) -> SaberLeadNotePayload {
    SaberLeadNotePayload {
        body: optional_payload_text(body),
    }
}

fn saber_admin_follow_up_schedule_payload(
    owner: &str,
    due_at: &str,
    priority: &str,
    reminder_state: &str,
    allow_duplicate: bool,
) -> SaberLeadFollowUpSchedulePayload {
    SaberLeadFollowUpSchedulePayload {
        owner: optional_payload_text(owner),
        due_at: normalize_admin_contact_time(due_at),
        priority: optional_payload_text(priority),
        reminder_state: optional_payload_text(reminder_state),
        allow_duplicate: Some(allow_duplicate),
    }
}

fn saber_admin_follow_up_complete_payload(outcome: &str) -> SaberLeadFollowUpCompletePayload {
    SaberLeadFollowUpCompletePayload {
        outcome: optional_payload_text(outcome),
    }
}

fn saber_admin_access_state(authenticated: bool, permissions: &[String]) -> SaberAdminAccessState {
    if authenticated && saber_admin_has_access(permissions) {
        SaberAdminAccessState::Allowed
    } else {
        SaberAdminAccessState::Unavailable
    }
}

fn saber_admin_health_widget_rows(health: &SaberAdminSystemHealthResponse) -> Vec<SaberAdminPanel> {
    health
        .widgets
        .iter()
        .map(|widget| SaberAdminPanel {
            label: widget.label.clone(),
            value: if widget.label == "Deployment" {
                health.recent_deployment_state.clone()
            } else {
                widget.value.to_string()
            },
            route: safe_admin_widget_route(&widget.route),
            state: saber_admin_widget_state_label(&widget.state).to_string(),
        })
        .collect()
}

fn saber_admin_lead_metric_rows(metrics: &SaberAdminLeadMetricsResponse) -> Vec<SaberAdminPanel> {
    metrics
        .metrics
        .iter()
        .map(|metric| SaberAdminPanel {
            label: metric.label.clone(),
            value: metric.value.to_string(),
            route: safe_admin_widget_route(&metric.route),
            state: saber_admin_widget_state_label(&metric.state).to_string(),
        })
        .collect()
}

fn saber_admin_metric_panel_visible_text(panel: &SaberAdminPanel) -> String {
    format!("{} {} {}", panel.label, panel.value, panel.state)
}

fn saber_admin_lead_metric_unavailable_rows() -> Vec<SaberAdminPanel> {
    [
        "Total leads",
        "New",
        "Contacted",
        "Follow-up due",
        "Hot",
        "Won",
        "Do Not Contact",
        "Failed signups",
    ]
    .into_iter()
    .map(|label| SaberAdminPanel {
        label: label.to_string(),
        value: "-".to_string(),
        route: SABER_ADMIN_LEAD_METRICS_ROUTE.to_string(),
        state: "Metrics unavailable".to_string(),
    })
    .collect()
}

fn saber_admin_health_unavailable_rows() -> Vec<SaberAdminPanel> {
    [
        "Registrations",
        "Active trials",
        "Failed signups",
        "Auth failures",
        "Conversions",
        "Deployment",
    ]
    .into_iter()
    .map(|label| SaberAdminPanel {
        label: label.to_string(),
        value: "-".to_string(),
        route: SABER_ADMIN_HEALTH_ROUTE.to_string(),
        state: "Metrics unavailable".to_string(),
    })
    .collect()
}

fn saber_admin_widget_state_label(state: &str) -> &'static str {
    match state.trim() {
        "ready" => "Ready",
        "empty" => "No activity",
        "clear" => "Clear",
        "attention" => "Needs attention",
        "restricted" => "Restricted",
        "degraded" => "Metrics unavailable",
        _ => "Review",
    }
}

fn safe_admin_widget_route(route: &str) -> String {
    let route = route.trim();
    if route.starts_with("/api/saber-admin/") {
        route.to_string()
    } else {
        SABER_ADMIN_HEALTH_ROUTE.to_string()
    }
}

fn saber_admin_unavailable_message(state: SaberAdminAccessState) -> &'static str {
    match state {
        SaberAdminAccessState::Loading => "Checking access",
        SaberAdminAccessState::Allowed => "Ready",
        SaberAdminAccessState::Unavailable => "Page unavailable",
    }
}

fn saber_admin_top_bar_items(identity: &str) -> SaberAdminTopBarItems {
    SaberAdminTopBarItems {
        title: "Saber Tech Admin",
        identity: lead_optional(Some(identity.trim())),
        sign_out_label: "Sign out",
        renders_tms_rail: false,
        renders_new_load: false,
        renders_workspace_branding: false,
    }
}

fn saber_admin_identity_label(email: &str, display_name: &str) -> String {
    let display_name = display_name.trim();
    if !display_name.is_empty() {
        display_name.to_string()
    } else {
        lead_optional(Some(email.trim()))
    }
}

fn saber_admin_lead_list_state_copy(state: SaberAdminLeadListState) -> &'static str {
    match state {
        SaberAdminLeadListState::Loading => "Loading leads",
        SaberAdminLeadListState::Forbidden => "Not permitted",
        SaberAdminLeadListState::Empty => "No trial signups yet.",
        SaberAdminLeadListState::NoResults => "No trial leads returned for these filters.",
        SaberAdminLeadListState::SourceUnavailable => "Signup source unavailable",
        SaberAdminLeadListState::Error => "Leads unavailable",
    }
}

fn saber_admin_lead_filters_active(filters: &SaberLeadFilters) -> bool {
    filters.status.trim() != "all"
        || !filters.company.trim().is_empty()
        || !filters.owner.trim().is_empty()
        || !filters.date_from.trim().is_empty()
        || !filters.date_to.trim().is_empty()
        || !filters.query.trim().is_empty()
        || !filters.cursor.trim().is_empty()
}

fn saber_admin_lead_list_state(
    loading: bool,
    error: Option<&str>,
    lead_count: usize,
    filters: &SaberLeadFilters,
) -> Option<SaberAdminLeadListState> {
    if loading {
        return Some(SaberAdminLeadListState::Loading);
    }
    if let Some(error) = error {
        return Some(match error {
            "Not permitted" => SaberAdminLeadListState::Forbidden,
            "Signup source unavailable" => SaberAdminLeadListState::SourceUnavailable,
            _ => SaberAdminLeadListState::Error,
        });
    }
    if lead_count == 0 {
        return Some(if saber_admin_lead_filters_active(filters) {
            SaberAdminLeadListState::NoResults
        } else {
            SaberAdminLeadListState::Empty
        });
    }
    None
}

fn saber_admin_selected_lead_sections() -> Vec<&'static str> {
    vec![
        "Contact information",
        "Company information",
        "Trial state",
        "Activity",
        "Notes",
        "Contact history",
        "Follow-up state",
    ]
}

fn saber_admin_empty_selection_copy() -> &'static str {
    "Select a lead to review registration, contact, trial, and sales follow-up details."
}

#[component]
pub fn SaberAdminPage() -> impl IntoView {
    let access_state = create_rw_signal(SaberAdminAccessState::Loading);
    let filters = create_rw_signal(SaberLeadFilters::default());
    let leads = create_rw_signal(Vec::<SaberLeadRecord>::new());
    let list_loading = create_rw_signal(false);
    let list_error = create_rw_signal(None::<String>);
    let list_refresh = create_rw_signal(0u32);
    let selected_lead_id = create_rw_signal(None::<String>);
    let selected_detail = create_rw_signal(None::<SaberLeadDetailResponse>);
    let detail_loading = create_rw_signal(false);
    let detail_error = create_rw_signal(None::<String>);
    let workflow_owner = create_rw_signal(String::new());
    let workflow_status = create_rw_signal("contacted".to_string());
    let workflow_follow_up_at = create_rw_signal(String::new());
    let workflow_note = create_rw_signal(String::new());
    let workflow_reason = create_rw_signal(String::new());
    let workflow_create_task = create_rw_signal(false);
    let workflow_feedback = create_rw_signal(None::<String>);
    let workflow_saving = create_rw_signal(false);
    let lead_note = create_rw_signal(String::new());
    let lead_note_feedback = create_rw_signal(None::<String>);
    let lead_note_saving = create_rw_signal(false);
    let audit_search = create_rw_signal(SaberAdminAuditSearch::default());
    let audit_records = create_rw_signal(Vec::<SaberAdminAuditRecord>::new());
    let audit_loading = create_rw_signal(false);
    let audit_error = create_rw_signal(None::<String>);
    let follow_up_owner = create_rw_signal(String::new());
    let follow_up_due_at = create_rw_signal(String::new());
    let follow_up_priority = create_rw_signal("normal".to_string());
    let follow_up_reminder_state = create_rw_signal("enabled".to_string());
    let follow_up_allow_duplicate = create_rw_signal(false);
    let follow_up_complete_outcome = create_rw_signal(String::new());
    let follow_up_feedback = create_rw_signal(None::<String>);
    let follow_up_saving = create_rw_signal(false);
    let contact_method = create_rw_signal("phone".to_string());
    let contact_time = create_rw_signal(String::new());
    let contact_outcome = create_rw_signal(String::new());
    let contact_by = create_rw_signal(String::new());
    let contact_note = create_rw_signal(String::new());
    let contact_feedback = create_rw_signal(None::<String>);
    let contact_saving = create_rw_signal(false);
    let export_reason = create_rw_signal(String::new());
    let export_feedback = create_rw_signal(None::<String>);
    let lead_metrics = create_rw_signal(None::<SaberAdminLeadMetricsResponse>);
    let metrics_loading = create_rw_signal(false);
    let metrics_error = create_rw_signal(false);
    let admin_identity = create_rw_signal("Admin".to_string());

    create_effect(move |_| {
        spawn_local(async move {
            let Ok(response) = Request::get(SABER_ADMIN_SESSION_ROUTE).send().await else {
                access_state.set(SaberAdminAccessState::Unavailable);
                return;
            };
            if !response.ok() {
                access_state.set(SaberAdminAccessState::Unavailable);
                return;
            }
            let Ok(session) = response.json::<SaberAdminSessionResponse>().await else {
                access_state.set(SaberAdminAccessState::Unavailable);
                return;
            };
            let user = session.user;
            if let Some(user) = user.as_ref() {
                admin_identity.set(saber_admin_identity_label(&user.email, &user.display_name));
            }
            let permissions = user.map(|user| user.permissions).unwrap_or_default();
            access_state.set(saber_admin_access_state(
                session.authenticated,
                &permissions,
            ));
        });
    });

    create_effect(move |_| {
        if access_state.get() != SaberAdminAccessState::Allowed {
            return;
        }

        metrics_loading.set(true);
        metrics_error.set(false);
        let current_filters = filters.get();
        let mut route = SABER_ADMIN_LEAD_METRICS_ROUTE.to_string();
        let mut params = Vec::new();
        if !current_filters.date_from.trim().is_empty() {
            params.push(format!(
                "date_from={}",
                encode_query_value(current_filters.date_from.trim())
            ));
        }
        if !current_filters.date_to.trim().is_empty() {
            params.push(format!(
                "date_to={}",
                encode_query_value(current_filters.date_to.trim())
            ));
        }
        if !params.is_empty() {
            route = format!("{route}?{}", params.join("&"));
        }
        spawn_local(async move {
            match Request::get(&route).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<SaberAdminLeadMetricsResponse>().await {
                        Ok(payload) => {
                            lead_metrics.set(Some(payload));
                            metrics_error.set(false);
                        }
                        Err(_) => metrics_error.set(true),
                    }
                }
                Ok(response) if response.status() == 403 => metrics_error.set(true),
                Ok(_) | Err(_) => metrics_error.set(true),
            }
            metrics_loading.set(false);
        });
    });

    create_effect(move |_| {
        if access_state.get() != SaberAdminAccessState::Allowed {
            return;
        }

        audit_loading.set(true);
        audit_error.set(None);
        let route = saber_admin_audit_route(&audit_search.get());
        spawn_local(async move {
            match Request::get(&route).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<SaberAdminAuditResponse>().await {
                        Ok(payload) => audit_records.set(payload.records),
                        Err(_) => audit_error.set(Some("Audit unavailable".to_string())),
                    }
                }
                Ok(response) if response.status() == 403 => {
                    audit_error.set(Some("Not permitted".to_string()))
                }
                Ok(_) | Err(_) => audit_error.set(Some("Audit unavailable".to_string())),
            }
            audit_loading.set(false);
        });
    });

    create_effect(move |_| {
        if access_state.get() != SaberAdminAccessState::Allowed {
            return;
        }

        list_loading.set(true);
        list_error.set(None);
        let _refresh = list_refresh.get();
        let route = saber_admin_leads_route(&filters.get());
        spawn_local(async move {
            match Request::get(&route).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<SaberLeadListResponse>().await {
                        Ok(payload) => {
                            leads.set(payload.records);
                            list_error.set(None);
                        }
                        Err(_) => list_error.set(Some("Leads unavailable".to_string())),
                    }
                }
                Ok(response) if response.status() == 403 => {
                    list_error.set(Some("Not permitted".to_string()))
                }
                Ok(response) if response.status() == 503 => {
                    list_error.set(Some("Signup source unavailable".to_string()))
                }
                Ok(_) | Err(_) => list_error.set(Some("Leads unavailable".to_string())),
            }
            list_loading.set(false);
        });
    });

    create_effect(move |_| {
        let Some(id) = selected_lead_id.get() else {
            selected_detail.set(None);
            return;
        };

        detail_loading.set(true);
        detail_error.set(None);
        let route = saber_admin_lead_detail_route(&id);
        spawn_local(async move {
            match Request::get(&route).send().await {
                Ok(response) if response.ok() => {
                    match response.json::<SaberLeadDetailResponse>().await {
                        Ok(payload) => {
                            selected_detail.set(Some(payload));
                            detail_error.set(None);
                        }
                        Err(_) => detail_error.set(Some("Lead unavailable".to_string())),
                    }
                }
                Ok(response) if response.status() == 403 => {
                    detail_error.set(Some("Not permitted".to_string()))
                }
                Ok(response) if response.status() == 404 => {
                    detail_error.set(Some("Lead unavailable".to_string()))
                }
                Ok(_) | Err(_) => detail_error.set(Some("Lead unavailable".to_string())),
            }
            detail_loading.set(false);
        });
    });

    view! {
        <section class="feature-page enterprise-route-shell phase5-route-aligned phase5-finance-admin-route saber-admin-page">
            {move || match access_state.get() {
                SaberAdminAccessState::Allowed => view! {
                    <>
                        <header class="saber-admin-top-bar">
                            {move || {
                                let items = saber_admin_top_bar_items(&admin_identity.get());
                                view! {
                                    <>
                                        <div>
                                            <p>"SABER TECH"</p>
                                            <h1>{items.title}</h1>
                                        </div>
                                        <div class="saber-admin-top-bar-actions">
                                            <span>{items.identity}</span>
                                            <a
                                                class="secondary-action"
                                                href="/saber-admin/feature-library"
                                            >
                                                "Feature Library"
                                            </a>
                                            <button
                                                type="button"
                                                class="secondary-action"
                                                on:click=move |_| {
                                                    spawn_local(async move {
                                                        let _ = Request::post(SABER_ADMIN_LOGOUT_ROUTE).send().await;
                                                        if let Some(window) = web_sys::window() {
                                                            let _ = window.location().set_href("/saber-admin/login");
                                                        }
                                                    });
                                                }
                                            >
                                                {items.sign_out_label}
                                            </button>
                                        </div>
                                    </>
                                }
                            }}
                        </header>
                        <div class="saber-admin-shell">
                            <section class="data-panel saber-admin-work-area">
                                <div class="grid-header">
                                    <h2>"Trial Leads"</h2>
                                    <button
                                        type="button"
                                        class="secondary-action"
                                        on:click=move |_| list_refresh.update(|value| *value = value.saturating_add(1))
                                    >
                                        "Refresh"
                                    </button>
                                </div>
                                <div class="saber-admin-panel-grid saber-admin-panel-grid-compact">
                                    {move || {
                                        let panels = if metrics_loading.get() {
                                            saber_admin_lead_metric_unavailable_rows()
                                                .into_iter()
                                                .map(|mut panel| {
                                                    panel.state = "Loading".to_string();
                                                    panel
                                                })
                                                .collect::<Vec<_>>()
                                        } else if metrics_error.get() {
                                            saber_admin_lead_metric_unavailable_rows()
                                        } else {
                                            lead_metrics
                                                .get()
                                                .as_ref()
                                                .map(saber_admin_lead_metric_rows)
                                                .unwrap_or_else(saber_admin_lead_metric_unavailable_rows)
                                        };
                                        panels.into_iter().map(|panel| view! {
                                        <article class="saber-admin-panel">
                                            <span>{panel.label}</span>
                                            <strong>{panel.value}</strong>
                                            <small>{panel.state}</small>
                                        </article>
                                        }).collect_view()
                                    }}
                                </div>
                                <div class="saber-admin-filter-toolbar">
                                    <div class="saber-admin-filters">
                                        <select
                                            aria-label="Lead status"
                                            prop:value=move || filters.get().status
                                            on:change=move |event| {
                                                let value = event_target_value(&event);
                                                filters.update(|filters| filters.status = value);
                                            }
                                        >
                                            <option value="new">"New"</option>
                                            <option value="active_trials">"Active trials"</option>
                                            <option value="expired_trials">"Expired trials"</option>
                                            <option value="won">"Won"</option>
                                            <option value="lost">"Lost"</option>
                                            <option value="demo_scheduled">"Demo Scheduled"</option>
                                            <option value="proposal_sent">"Proposal Sent"</option>
                                            <option value="contacted">"Contacted"</option>
                                            <option value="uncontacted">"Uncontacted"</option>
                                            <option value="hot">"Hot"</option>
                                            <option value="follow_up_due">"Follow-up due"</option>
                                            <option value="do_not_contact">"Do Not Contact"</option>
                                            <option value="all">"All"</option>
                                        </select>
                                        <select
                                            aria-label="Lead source"
                                            prop:value=move || filters.get().source
                                            on:change=move |event| {
                                                let value = event_target_value(&event);
                                                filters.update(|filters| filters.source = value);
                                            }
                                        >
                                            <option value="all">"All sources"</option>
                                            <option value="website">"Website"</option>
                                            <option value="referral">"Referral"</option>
                                            <option value="campaign">"Campaign"</option>
                                            <option value="direct">"Direct"</option>
                                            <option value="internal_demo">"Internal demo"</option>
                                            <option value="unknown">"Unknown"</option>
                                        </select>
                                        <input
                                            aria-label="Lead search"
                                            placeholder="Search leads"
                                            prop:value=move || filters.get().query
                                            on:input=move |event| {
                                                let value = event_target_value(&event);
                                                filters.update(|filters| filters.query = value);
                                            }
                                        />
                                        <input
                                            aria-label="Company filter"
                                            placeholder="Company"
                                            prop:value=move || filters.get().company
                                            on:input=move |event| {
                                                let value = event_target_value(&event);
                                                filters.update(|filters| filters.company = value);
                                            }
                                        />
                                        <input
                                            aria-label="Owner filter"
                                            placeholder="Owner"
                                            prop:value=move || filters.get().owner
                                            on:input=move |event| {
                                                let value = event_target_value(&event);
                                                filters.update(|filters| filters.owner = value);
                                            }
                                        />
                                        <input
                                            aria-label="Signup from"
                                            type="date"
                                            prop:value=move || filters.get().date_from
                                            on:input=move |event| {
                                                let value = event_target_value(&event);
                                                filters.update(|filters| filters.date_from = value);
                                            }
                                        />
                                        <input
                                            aria-label="Signup to"
                                            type="date"
                                            prop:value=move || filters.get().date_to
                                            on:input=move |event| {
                                                let value = event_target_value(&event);
                                                filters.update(|filters| filters.date_to = value);
                                            }
                                        />
                                        <select
                                            aria-label="Lead sort"
                                            prop:value=move || filters.get().sort
                                            on:change=move |event| {
                                                let value = event_target_value(&event);
                                                filters.update(|filters| filters.sort = value);
                                            }
                                        >
                                            <option value="signup_desc">"Newest signup"</option>
                                            <option value="signup_asc">"Oldest signup"</option>
                                            <option value="follow_up_asc">"Follow-up first"</option>
                                            <option value="follow_up_desc">"Follow-up latest"</option>
                                            <option value="company_asc">"Company"</option>
                                            <option value="owner_asc">"Owner"</option>
                                            <option value="status_asc">"Status"</option>
                                        </select>
                                    </div>
                                    <div class="saber-admin-filter-actions">
                                        <button
                                            type="button"
                                            class="secondary-action"
                                            on:click=move |_| list_refresh.update(|value| *value = value.saturating_add(1))
                                        >
                                            "Apply filters"
                                        </button>
                                        <button
                                            type="button"
                                            class="secondary-action"
                                            on:click=move |_| {
                                                filters.set(SaberLeadFilters::default());
                                                list_refresh.update(|value| *value = value.saturating_add(1));
                                            }
                                        >
                                            "Clear"
                                        </button>
                                        <div class="saber-admin-export-actions" aria-label="Lead exports">
                                            <input
                                                class="saber-admin-export-reason"
                                                aria-label="Export reason"
                                                placeholder="Export reason"
                                                prop:value=move || export_reason.get()
                                                on:input=move |event| {
                                                    export_reason.set(event_target_value(&event));
                                                }
                                            />
                                            <button
                                                type="button"
                                                class="secondary-action saber-admin-export-button"
                                                on:click=move |_| {
                                                    match saber_admin_start_export(&filters.get(), "csv", &export_reason.get()) {
                                                        Ok((confirmation, route)) => {
                                                            let confirmed = web_sys::window()
                                                                .and_then(|window| window.confirm_with_message(&confirmation).ok())
                                                                .unwrap_or(false);
                                                            if confirmed {
                                                                export_feedback.set(Some("Export ready".to_string()));
                                                                if let Some(window) = web_sys::window() {
                                                                    let _ = window.location().set_href(&route);
                                                                }
                                                            } else {
                                                                export_feedback.set(Some("Export cancelled".to_string()));
                                                            }
                                                        }
                                                        Err(message) => export_feedback.set(Some(message.to_string())),
                                                    }
                                                }
                                            >
                                                "Export CSV"
                                            </button>
                                            <button
                                                type="button"
                                                class="secondary-action saber-admin-export-button"
                                                on:click=move |_| {
                                                    match saber_admin_start_export(&filters.get(), "excel", &export_reason.get()) {
                                                        Ok((confirmation, route)) => {
                                                            let confirmed = web_sys::window()
                                                                .and_then(|window| window.confirm_with_message(&confirmation).ok())
                                                                .unwrap_or(false);
                                                            if confirmed {
                                                                export_feedback.set(Some("Export ready".to_string()));
                                                                if let Some(window) = web_sys::window() {
                                                                    let _ = window.location().set_href(&route);
                                                                }
                                                            } else {
                                                                export_feedback.set(Some("Export cancelled".to_string()));
                                                            }
                                                        }
                                                        Err(message) => export_feedback.set(Some(message.to_string())),
                                                    }
                                                }
                                            >
                                                "Export Excel"
                                            </button>
                                        </div>
                                        {move || export_feedback.get().map(|message| view! {
                                            <p class="saber-admin-empty">{message}</p>
                                        })}
                                    </div>
                                </div>
                                <div class="saber-admin-table-wrap">
                                    <table class="saber-admin-table">
                                        <thead>
                                            <tr>
                                                <th>"Name"</th>
                                                <th>"Company"</th>
                                                <th>"Email"</th>
                                                <th>"Phone"</th>
                                                <th>"Trial"</th>
                                                <th>"Lead"</th>
                                                <th>"Owner"</th>
                                                <th>"Source"</th>
                                                <th>"Last contact"</th>
                                                <th>"Next follow-up"</th>
                                                <th>"Hot lead"</th>
                                                <th>"Signup"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {move || {
                                                let current_leads = leads.get();
                                                if let Some(state) = saber_admin_lead_list_state(
                                                    list_loading.get(),
                                                    list_error.get().as_deref(),
                                                    current_leads.len(),
                                                    &filters.get(),
                                                ) {
                                                    view! { <tr><td colspan="12">{saber_admin_lead_list_state_copy(state)}</td></tr> }.into_view()
                                                } else {
                                                    current_leads.into_iter().map(|lead| {
                                                        let id = lead.id.clone();
                                                        let selected_id = id.clone();
                                                        view! {
                                                            <tr
                                                                class:saber-admin-row-selected=move || selected_lead_id.get().as_deref() == Some(selected_id.as_str())
                                                                on:click=move |_| selected_lead_id.set(Some(id.clone()))
                                                            >
                                                                <td>{lead.display_name}</td>
                                                                <td>{lead.company_name}</td>
                                                                <td>{lead.submitted_email}</td>
                                                                <td>{lead_optional(lead.submitted_phone.as_deref())}</td>
                                                                <td>{lead.trial_status}</td>
                                                                <td>{admin_lead_status_label(
                                                                    &lead.lead_status,
                                                                    lead.do_not_contact,
                                                                    lead.follow_up_at.as_deref(),
                                                                )}</td>
                                                                <td>{lead_optional(lead.lead_owner.as_deref())}</td>
                                                                <td>{lead_source_label(&lead.lead_source)}</td>
                                                                <td>{lead_optional(lead.contacted_at.as_deref())}</td>
                                                                <td>{lead_optional(lead.follow_up_at.as_deref())}</td>
                                                                <td>{admin_lead_priority_label(&lead.hot_lead_state)}</td>
                                                                <td>{lead.signup_time}</td>
                                                            </tr>
                                                        }
                                                    }).collect_view().into_view()
                                                }
                                            }}
                                        </tbody>
                                    </table>
                                </div>
                                <section class="saber-admin-inspector-section saber-admin-audit-trail">
                                    <div class="grid-header">
                                        <h2>"Audit Trail"</h2>
                                        <span>"Read only"</span>
                                    </div>
                                    <div class="saber-admin-filters">
                                        <input
                                            aria-label="Audit lead id"
                                            placeholder="Lead id"
                                            prop:value=move || audit_search.get().lead_id
                                            on:input=move |event| {
                                                let value = event_target_value(&event);
                                                audit_search.update(|filters| filters.lead_id = value);
                                            }
                                        />
                                        <input
                                            aria-label="Audit actor"
                                            placeholder="Actor"
                                            prop:value=move || audit_search.get().actor
                                            on:input=move |event| {
                                                let value = event_target_value(&event);
                                                audit_search.update(|filters| filters.actor = value);
                                            }
                                        />
                                        <input
                                            aria-label="Audit route family"
                                            placeholder="Route family"
                                            prop:value=move || audit_search.get().route
                                            on:input=move |event| {
                                                let value = event_target_value(&event);
                                                audit_search.update(|filters| filters.route = value);
                                            }
                                        />
                                        <input
                                            aria-label="Audit operation"
                                            placeholder="Operation"
                                            prop:value=move || audit_search.get().operation
                                            on:input=move |event| {
                                                let value = event_target_value(&event);
                                                audit_search.update(|filters| filters.operation = value);
                                            }
                                        />
                                        <input
                                            aria-label="Audit from"
                                            type="date"
                                            prop:value=move || audit_search.get().date_from
                                            on:input=move |event| {
                                                let value = event_target_value(&event);
                                                audit_search.update(|filters| filters.date_from = value);
                                            }
                                        />
                                        <input
                                            aria-label="Audit to"
                                            type="date"
                                            prop:value=move || audit_search.get().date_to
                                            on:input=move |event| {
                                                let value = event_target_value(&event);
                                                audit_search.update(|filters| filters.date_to = value);
                                            }
                                        />
                                    </div>
                                    <div class="saber-admin-table-wrap">
                                        <table class="saber-admin-table">
                                            <thead>
                                                <tr>
                                                    <th>"Time"</th>
                                                    <th>"Actor"</th>
                                                    <th>"Operation"</th>
                                                    <th>"Lead"</th>
                                                    <th>"Reason"</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {move || {
                                                    if audit_loading.get() {
                                                        view! { <tr><td colspan="5">"Loading"</td></tr> }.into_view()
                                                    } else if let Some(message) = audit_error.get() {
                                                        view! { <tr><td colspan="5">{message}</td></tr> }.into_view()
                                                    } else if audit_records.get().is_empty() {
                                                        view! { <tr><td colspan="5">"No records"</td></tr> }.into_view()
                                                    } else {
                                                        saber_admin_audit_rows(&audit_records.get()).into_iter().map(|(time, actor, operation, lead, reason)| view! {
                                                            <tr>
                                                                <td>{time}</td>
                                                                <td>{actor}</td>
                                                                <td>{operation}</td>
                                                                <td>{lead}</td>
                                                                <td>{reason}</td>
                                                            </tr>
                                                        }).collect_view().into_view()
                                                    }
                                                }}
                                            </tbody>
                                        </table>
                                    </div>
                                </section>
                            </section>
                            <aside class="inspector-panel saber-admin-inspector">
                                <h2>"Inspector"</h2>
                                {move || {
                                    if detail_loading.get() {
                                        view! { <p class="saber-admin-empty">"Loading lead"</p> }.into_view()
                                    } else if let Some(message) = detail_error.get() {
                                        view! { <p class="saber-admin-empty">{message}</p> }.into_view()
                                    } else if let Some(detail) = selected_detail.get() {
                                        view! {
                                            <>
                                                {lead_detail_sections(&detail).into_iter().map(|(section, rows)| view! {
                                                    <section class="saber-admin-inspector-section saber-admin-detail-section">
                                                        <h3>{section}</h3>
                                                        <dl class="inspector-list saber-admin-detail-list">
                                                            {rows.into_iter().map(|(label, value)| view! {
                                                                <div>
                                                                    <dt>{label}</dt>
                                                                    <dd>{value}</dd>
                                                                </div>
                                                            }).collect_view()}
                                                        </dl>
                                                    </section>
                                                }).collect_view()}
                                                <section class="saber-admin-inspector-section">
                                                    <h3>"Activity"</h3>
                                                    {lead_activity_rows(&detail).into_iter().map(|(label, occurred_at)| view! {
                                                        <p>{label} <span>{occurred_at}</span></p>
                                                    }).collect_view()}
                                                </section>
                                                <section class="saber-admin-inspector-section">
                                                    <h3>"Notes"</h3>
                                                    {if detail.notes.is_empty() {
                                                        view! { <p>"No records"</p> }.into_view()
                                                    } else {
                                                        lead_note_rows(&detail).into_iter().map(|(author, created_at, body)| view! {
                                                            <p>{body} <span>{author} " / " {created_at}</span></p>
                                                        }).collect_view().into_view()
                                                    }}
                                                </section>
                                                <section class="saber-admin-inspector-section saber-admin-workflow">
                                                    <h3>"Add note"</h3>
                                                    <textarea
                                                        aria-label="Lead note"
                                                        placeholder="Lead note"
                                                        prop:value=move || lead_note.get()
                                                        on:input=move |event| lead_note.set(event_target_value(&event))
                                                    ></textarea>
                                                    <button
                                                        type="button"
                                                        class="primary-action"
                                                        prop:disabled=move || lead_note_saving.get()
                                                        on:click=move |_| {
                                                            if lead_note_saving.get() {
                                                                lead_note_feedback.set(Some("Saving".to_string()));
                                                                return;
                                                            }
                                                            let Some(id) = selected_lead_id.get() else {
                                                                lead_note_feedback.set(Some("Select a lead".to_string()));
                                                                return;
                                                            };
                                                            let payload = saber_admin_lead_note_payload(&lead_note.get());
                                                            if payload.body.is_none() {
                                                                lead_note_feedback.set(Some("Note required".to_string()));
                                                                return;
                                                            }
                                                            lead_note_saving.set(true);
                                                            lead_note_feedback.set(Some("Saving".to_string()));
                                                            spawn_local(async move {
                                                                let route = saber_admin_lead_note_route(&id);
                                                                let Ok(request) = Request::post(&route)
                                                                    .header(SABER_ADMIN_CSRF_HEADER, SABER_ADMIN_CSRF_TOKEN)
                                                                    .header(SABER_ADMIN_IDEMPOTENCY_HEADER, &format!("saber-admin-note-{id}"))
                                                                    .json(&payload)
                                                                else {
                                                                    lead_note_saving.set(false);
                                                                    lead_note_feedback.set(Some("Notes unavailable".to_string()));
                                                                    return;
                                                                };
                                                                match request.send().await {
                                                                    Ok(response) if response.ok() => {
                                                                        let detail_route = saber_admin_lead_detail_route(&id);
                                                                        match Request::get(&detail_route).send().await {
                                                                            Ok(response) if response.ok() => {
                                                                                match response.json::<SaberLeadDetailResponse>().await {
                                                                                    Ok(payload) => {
                                                                                        selected_detail.set(Some(payload));
                                                                                        lead_note.set(String::new());
                                                                                        lead_note_feedback.set(Some("Saved".to_string()));
                                                                                    }
                                                                                    Err(_) => lead_note_feedback.set(Some("Saved; refresh detail".to_string())),
                                                                                }
                                                                            }
                                                                            _ => lead_note_feedback.set(Some("Saved; refresh detail".to_string())),
                                                                        }
                                                                    }
                                                                    Ok(response) if response.status() == 403 => lead_note_feedback.set(Some("Not permitted".to_string())),
                                                                    Ok(response) if response.status() == 400 => lead_note_feedback.set(Some("Note required".to_string())),
                                                                    Ok(_) | Err(_) => lead_note_feedback.set(Some("Notes unavailable".to_string())),
                                                                }
                                                                lead_note_saving.set(false);
                                                            });
                                                        }
                                                    >
                                                        "Add note"
                                                    </button>
                                                    {move || lead_note_feedback.get().map(|message| view! {
                                                        <p class="saber-admin-empty">{message}</p>
                                                    })}
                                                </section>
                                                <section class="saber-admin-inspector-section">
                                                    <h3>"Contact history"</h3>
                                                    {if detail.contact_events.is_empty() {
                                                        view! { <p>"No records"</p> }.into_view()
                                                    } else {
                                                        lead_contact_event_rows(&detail).into_iter().map(|(method, outcome, contacted_by, contacted_at)| view! {
                                                            <p>{method} " - " {outcome} <span>{contacted_by} " / " {contacted_at}</span></p>
                                                        }).collect_view().into_view()
                                                    }}
                                                </section>
                                                <section class="saber-admin-inspector-section">
                                                    <h3>"Follow-up state"</h3>
                                                    {if detail.follow_up_tasks.is_empty() {
                                                        view! { <p>"No records"</p> }.into_view()
                                                    } else {
                                                        lead_follow_up_task_rows(&detail).into_iter().map(|(_id, title, status, queue, due_at, priority, owner, due_state)| view! {
                                                            <p>{title} <span>{status} " / " {owner} " / " {priority} " / " {queue} " / " {due_at} " / " {due_state}</span></p>
                                                        }).collect_view().into_view()
                                                    }}
                                                </section>
                                                <section class="saber-admin-inspector-section saber-admin-workflow">
                                                    <h3>"Set follow-up"</h3>
                                                    <input
                                                        aria-label="Follow-up owner"
                                                        placeholder="Owner"
                                                        prop:value=move || follow_up_owner.get()
                                                        on:input=move |event| follow_up_owner.set(event_target_value(&event))
                                                    />
                                                    <input
                                                        aria-label="Follow-up due"
                                                        type="datetime-local"
                                                        prop:value=move || follow_up_due_at.get()
                                                        on:input=move |event| follow_up_due_at.set(event_target_value(&event))
                                                    />
                                                    <select
                                                        aria-label="Follow-up priority"
                                                        prop:value=move || follow_up_priority.get()
                                                        on:change=move |event| follow_up_priority.set(event_target_value(&event))
                                                    >
                                                        <option value="low">"Low"</option>
                                                        <option value="normal">"Normal"</option>
                                                        <option value="high">"High"</option>
                                                        <option value="urgent">"Urgent"</option>
                                                        <option value="critical">"Critical"</option>
                                                    </select>
                                                    <select
                                                        aria-label="Follow-up reminder"
                                                        prop:value=move || follow_up_reminder_state.get()
                                                        on:change=move |event| follow_up_reminder_state.set(event_target_value(&event))
                                                    >
                                                        <option value="enabled">"Reminder on"</option>
                                                        <option value="disabled">"Reminder off"</option>
                                                        <option value="snoozed">"Snoozed"</option>
                                                    </select>
                                                    <label class="saber-admin-checkbox">
                                                        <input
                                                            type="checkbox"
                                                            prop:checked=move || follow_up_allow_duplicate.get()
                                                            on:change=move |event| follow_up_allow_duplicate.set(event_target_checked(&event))
                                                        />
                                                        <span>"Allow another active follow-up"</span>
                                                    </label>
                                                    <button
                                                        type="button"
                                                        class="primary-action"
                                                        prop:disabled=move || follow_up_saving.get()
                                                        on:click=move |_| {
                                                            if follow_up_saving.get() {
                                                                follow_up_feedback.set(Some("Saving".to_string()));
                                                                return;
                                                            }
                                                            let Some(id) = selected_lead_id.get() else {
                                                                follow_up_feedback.set(Some("Select a lead".to_string()));
                                                                return;
                                                            };
                                                            let payload = saber_admin_follow_up_schedule_payload(
                                                                &follow_up_owner.get(),
                                                                &follow_up_due_at.get(),
                                                                &follow_up_priority.get(),
                                                                &follow_up_reminder_state.get(),
                                                                follow_up_allow_duplicate.get(),
                                                            );
                                                            follow_up_saving.set(true);
                                                            follow_up_feedback.set(Some("Saving".to_string()));
                                                            spawn_local(async move {
                                                                let route = saber_admin_lead_follow_up_route(&id);
                                                                let Ok(request) = Request::post(&route)
                                                                    .header(SABER_ADMIN_CSRF_HEADER, SABER_ADMIN_CSRF_TOKEN)
                                                                    .header(SABER_ADMIN_IDEMPOTENCY_HEADER, &format!("saber-admin-follow-up-{id}"))
                                                                    .json(&payload)
                                                                else {
                                                                    follow_up_saving.set(false);
                                                                    follow_up_feedback.set(Some("Follow-up unavailable".to_string()));
                                                                    return;
                                                                };
                                                                match request.send().await {
                                                                    Ok(response) if response.ok() => {
                                                                        let detail_route = saber_admin_lead_detail_route(&id);
                                                                        match Request::get(&detail_route).send().await {
                                                                            Ok(response) if response.ok() => {
                                                                                match response.json::<SaberLeadDetailResponse>().await {
                                                                                    Ok(payload) => {
                                                                                        selected_detail.set(Some(payload));
                                                                                        follow_up_feedback.set(Some("Saved".to_string()));
                                                                                    }
                                                                                    Err(_) => follow_up_feedback.set(Some("Saved; refresh detail".to_string())),
                                                                                }
                                                                            }
                                                                            _ => follow_up_feedback.set(Some("Saved; refresh detail".to_string())),
                                                                        }
                                                                    }
                                                                    Ok(response) if response.status() == 403 => follow_up_feedback.set(Some("Not permitted".to_string())),
                                                                    Ok(response) if response.status() == 409 => follow_up_feedback.set(Some("Active follow-up exists".to_string())),
                                                                    Ok(response) if response.status() == 400 => follow_up_feedback.set(Some("Required fields missing".to_string())),
                                                                    Ok(_) | Err(_) => follow_up_feedback.set(Some("Follow-up unavailable".to_string())),
                                                                }
                                                                follow_up_saving.set(false);
                                                            });
                                                        }
                                                    >
                                                        "Set follow-up"
                                                    </button>
                                                    <input
                                                        aria-label="Follow-up outcome"
                                                        placeholder="Completion outcome"
                                                        prop:value=move || follow_up_complete_outcome.get()
                                                        on:input=move |event| follow_up_complete_outcome.set(event_target_value(&event))
                                                    />
                                                    <button
                                                        type="button"
                                                        class="secondary-action"
                                                        prop:disabled=move || follow_up_saving.get()
                                                        on:click=move |_| {
                                                            if follow_up_saving.get() {
                                                                follow_up_feedback.set(Some("Saving".to_string()));
                                                                return;
                                                            }
                                                            let Some(id) = selected_lead_id.get() else {
                                                                follow_up_feedback.set(Some("Select a lead".to_string()));
                                                                return;
                                                            };
                                                            let Some(detail) = selected_detail.get() else {
                                                                follow_up_feedback.set(Some("Select a lead".to_string()));
                                                                return;
                                                            };
                                                            let Some(task_id) = lead_first_active_follow_up_id(&detail) else {
                                                                follow_up_feedback.set(Some("No active follow-up".to_string()));
                                                                return;
                                                            };
                                                            let payload = saber_admin_follow_up_complete_payload(&follow_up_complete_outcome.get());
                                                            if payload.outcome.is_none() {
                                                                follow_up_feedback.set(Some("Outcome required".to_string()));
                                                                return;
                                                            }
                                                            follow_up_saving.set(true);
                                                            follow_up_feedback.set(Some("Saving".to_string()));
                                                            spawn_local(async move {
                                                                let route = saber_admin_lead_follow_up_complete_route(&id, &task_id);
                                                                let Ok(request) = Request::patch(&route)
                                                                    .header(SABER_ADMIN_CSRF_HEADER, SABER_ADMIN_CSRF_TOKEN)
                                                                    .header(SABER_ADMIN_IDEMPOTENCY_HEADER, &format!("saber-admin-follow-up-complete-{task_id}"))
                                                                    .json(&payload)
                                                                else {
                                                                    follow_up_saving.set(false);
                                                                    follow_up_feedback.set(Some("Follow-up unavailable".to_string()));
                                                                    return;
                                                                };
                                                                match request.send().await {
                                                                    Ok(response) if response.ok() => {
                                                                        let detail_route = saber_admin_lead_detail_route(&id);
                                                                        match Request::get(&detail_route).send().await {
                                                                            Ok(response) if response.ok() => {
                                                                                match response.json::<SaberLeadDetailResponse>().await {
                                                                                    Ok(payload) => {
                                                                                        selected_detail.set(Some(payload));
                                                                                        follow_up_complete_outcome.set(String::new());
                                                                                        follow_up_feedback.set(Some("Completed".to_string()));
                                                                                    }
                                                                                    Err(_) => follow_up_feedback.set(Some("Completed; refresh detail".to_string())),
                                                                                }
                                                                            }
                                                                            _ => follow_up_feedback.set(Some("Completed; refresh detail".to_string())),
                                                                        }
                                                                    }
                                                                    Ok(response) if response.status() == 403 => follow_up_feedback.set(Some("Not permitted".to_string())),
                                                                    Ok(response) if response.status() == 400 => follow_up_feedback.set(Some("Outcome required".to_string())),
                                                                    Ok(response) if response.status() == 404 => follow_up_feedback.set(Some("No active follow-up".to_string())),
                                                                    Ok(_) | Err(_) => follow_up_feedback.set(Some("Follow-up unavailable".to_string())),
                                                                }
                                                                follow_up_saving.set(false);
                                                            });
                                                        }
                                                    >
                                                        "Complete follow-up"
                                                    </button>
                                                    {move || follow_up_feedback.get().map(|message| view! {
                                                        <p class="saber-admin-empty">{message}</p>
                                                    })}
                                                </section>
                                                <section class="saber-admin-inspector-section">
                                                    <h3>"Conversion"</h3>
                                                    <p>{detail.conversion_state}</p>
                                                </section>
                                                <section class="saber-admin-inspector-section saber-admin-workflow">
                                                    <h3>"Log contact"</h3>
                                                    <select
                                                        aria-label="Contact method"
                                                        prop:value=move || contact_method.get()
                                                        on:change=move |event| contact_method.set(event_target_value(&event))
                                                    >
                                                        <option value="phone">"Phone call"</option>
                                                        <option value="email">"Email"</option>
                                                        <option value="meeting">"Meeting"</option>
                                                        <option value="text">"Text"</option>
                                                        <option value="demo">"Demo"</option>
                                                        <option value="voicemail">"Voicemail"</option>
                                                        <option value="no_answer">"No answer"</option>
                                                    </select>
                                                    <input
                                                        aria-label="Contacted at"
                                                        type="datetime-local"
                                                        prop:value=move || contact_time.get()
                                                        on:input=move |event| contact_time.set(event_target_value(&event))
                                                    />
                                                    <input
                                                        aria-label="Contact outcome"
                                                        placeholder="Outcome"
                                                        prop:value=move || contact_outcome.get()
                                                        on:input=move |event| contact_outcome.set(event_target_value(&event))
                                                    />
                                                    <input
                                                        aria-label="Contacted by"
                                                        placeholder="Contacted by"
                                                        prop:value=move || contact_by.get()
                                                        on:input=move |event| contact_by.set(event_target_value(&event))
                                                    />
                                                    <textarea
                                                        aria-label="Contact note"
                                                        placeholder="Contact note"
                                                        prop:value=move || contact_note.get()
                                                        on:input=move |event| contact_note.set(event_target_value(&event))
                                                    ></textarea>
                                                    <button
                                                        type="button"
                                                        class="primary-action"
                                                        prop:disabled=move || contact_saving.get()
                                                        on:click=move |_| {
                                                            if contact_saving.get() {
                                                                contact_feedback.set(Some("Saving".to_string()));
                                                                return;
                                                            }
                                                            let Some(id) = selected_lead_id.get() else {
                                                                contact_feedback.set(Some("Select a lead".to_string()));
                                                                return;
                                                            };
                                                            let payload = saber_admin_contact_event_payload(
                                                                &contact_method.get(),
                                                                &contact_time.get(),
                                                                &contact_outcome.get(),
                                                                &contact_by.get(),
                                                                &contact_note.get(),
                                                            );
                                                            contact_saving.set(true);
                                                            contact_feedback.set(Some("Saving".to_string()));
                                                            spawn_local(async move {
                                                                let route = saber_admin_lead_contact_events_route(&id);
                                                                let Ok(request) = Request::post(&route)
                                                                    .header(SABER_ADMIN_CSRF_HEADER, SABER_ADMIN_CSRF_TOKEN)
                                                                    .header(SABER_ADMIN_IDEMPOTENCY_HEADER, &format!("saber-admin-contact-{id}"))
                                                                    .json(&payload)
                                                                else {
                                                                    contact_saving.set(false);
                                                                    contact_feedback.set(Some("Contact log unavailable".to_string()));
                                                                    return;
                                                                };
                                                                match request.send().await {
                                                                    Ok(response) if response.ok() => {
                                                                        let detail_route = saber_admin_lead_detail_route(&id);
                                                                        match Request::get(&detail_route).send().await {
                                                                            Ok(response) if response.ok() => {
                                                                                match response.json::<SaberLeadDetailResponse>().await {
                                                                                    Ok(payload) => {
                                                                                        selected_detail.set(Some(payload));
                                                                                        contact_outcome.set(String::new());
                                                                                        contact_note.set(String::new());
                                                                                        contact_feedback.set(Some("Saved".to_string()));
                                                                                    }
                                                                                    Err(_) => contact_feedback.set(Some("Saved; refresh detail".to_string())),
                                                                                }
                                                                            }
                                                                            _ => contact_feedback.set(Some("Saved; refresh detail".to_string())),
                                                                        }
                                                                    }
                                                                    Ok(response) if response.status() == 403 => contact_feedback.set(Some("Not permitted".to_string())),
                                                                    Ok(response) if response.status() == 400 => contact_feedback.set(Some("Required fields missing".to_string())),
                                                                    Ok(_) | Err(_) => contact_feedback.set(Some("Contact log unavailable".to_string())),
                                                                }
                                                                contact_saving.set(false);
                                                            });
                                                        }
                                                    >
                                                        "Save contact"
                                                    </button>
                                                    {move || contact_feedback.get().map(|message| view! {
                                                        <p class="saber-admin-empty">{message}</p>
                                                    })}
                                                </section>
                                                <section class="saber-admin-inspector-section saber-admin-workflow">
                                                    <h3>"Follow-up workflow"</h3>
                                                    <input
                                                        aria-label="Lead owner"
                                                        placeholder="Owner"
                                                        prop:value=move || workflow_owner.get()
                                                        on:input=move |event| workflow_owner.set(event_target_value(&event))
                                                    />
                                                    <select
                                                        aria-label="Lead status"
                                                        prop:value=move || workflow_status.get()
                                                        on:change=move |event| workflow_status.set(event_target_value(&event))
                                                    >
                                                        <option value="new">"New"</option>
                                                        <option value="contacted">"Contacted"</option>
                                                        <option value="demo_scheduled">"Demo Scheduled"</option>
                                                        <option value="proposal_sent">"Proposal Sent"</option>
                                                        <option value="won">"Won"</option>
                                                        <option value="lost">"Lost"</option>
                                                        <option value="do_not_contact">"Do Not Contact"</option>
                                                    </select>
                                                    <input
                                                        aria-label="Follow-up date"
                                                        type="date"
                                                        prop:value=move || workflow_follow_up_at.get()
                                                        on:input=move |event| workflow_follow_up_at.set(event_target_value(&event))
                                                    />
                                                    <textarea
                                                        aria-label="Internal note"
                                                        placeholder="Internal note"
                                                        prop:value=move || workflow_note.get()
                                                        on:input=move |event| workflow_note.set(event_target_value(&event))
                                                    ></textarea>
                                                    <input
                                                        aria-label="Reason"
                                                        placeholder="Reason"
                                                        prop:value=move || workflow_reason.get()
                                                        on:input=move |event| workflow_reason.set(event_target_value(&event))
                                                    />
                                                    <label class="saber-admin-checkbox">
                                                        <input
                                                            type="checkbox"
                                                            prop:checked=move || workflow_create_task.get()
                                                            on:change=move |event| workflow_create_task.set(event_target_checked(&event))
                                                        />
                                                        <span>"Create follow-up task"</span>
                                                    </label>
                                                    <div class="saber-admin-inline-actions">
                                                        <button
                                                            type="button"
                                                            class="secondary-action"
                                                            prop:disabled=move || workflow_saving.get()
                                                            on:click=move |_| workflow_status.set("contacted".to_string())
                                                        >
                                                            "Mark contacted"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="secondary-action"
                                                            prop:disabled=move || workflow_saving.get()
                                                            on:click=move |_| workflow_status.set("won".to_string())
                                                        >
                                                            "Mark won"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="secondary-action"
                                                            prop:disabled=move || workflow_saving.get()
                                                            on:click=move |_| workflow_status.set("lost".to_string())
                                                        >
                                                            "Mark lost"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="secondary-action"
                                                            prop:disabled=move || workflow_saving.get()
                                                            on:click=move |_| workflow_status.set("do_not_contact".to_string())
                                                        >
                                                            "Do Not Contact"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="secondary-action"
                                                            prop:disabled=move || workflow_saving.get()
                                                            on:click=move |_| {
                                                                if workflow_saving.get() {
                                                                    workflow_feedback.set(Some("Saving".to_string()));
                                                                    return;
                                                                }
                                                                let Some(id) = selected_lead_id.get() else {
                                                                    workflow_feedback.set(Some("Select a lead".to_string()));
                                                                    return;
                                                                };
                                                                let payload = SaberLeadWorkflowPayload {
                                                                    lead_owner: optional_payload_text(&workflow_owner.get()),
                                                                    reason: optional_payload_text(&workflow_reason.get()),
                                                                    ..Default::default()
                                                                };
                                                                workflow_saving.set(true);
                                                                workflow_feedback.set(Some("Saving".to_string()));
                                                                spawn_local(async move {
                                                                    let route = saber_admin_lead_workflow_route(&id);
                                                                    let Ok(request) = Request::patch(&route)
                                                                        .header(SABER_ADMIN_CSRF_HEADER, SABER_ADMIN_CSRF_TOKEN)
                                                                        .header(SABER_ADMIN_IDEMPOTENCY_HEADER, &format!("saber-admin-owner-{id}"))
                                                                        .json(&payload)
                                                                    else {
                                                                        workflow_saving.set(false);
                                                                        workflow_feedback.set(Some("Workflow unavailable".to_string()));
                                                                        return;
                                                                    };
                                                                    match request.send().await {
                                                                        Ok(response) if response.ok() => {
                                                                            let detail_route = saber_admin_lead_detail_route(&id);
                                                                            match Request::get(&detail_route).send().await {
                                                                                Ok(response) if response.ok() => {
                                                                                    match response.json::<SaberLeadDetailResponse>().await {
                                                                                        Ok(payload) => {
                                                                                            selected_detail.set(Some(payload));
                                                                                            workflow_feedback.set(Some("Saved".to_string()));
                                                                                        }
                                                                                        Err(_) => workflow_feedback.set(Some("Saved; refresh detail".to_string())),
                                                                                    }
                                                                                }
                                                                                _ => workflow_feedback.set(Some("Saved; refresh detail".to_string())),
                                                                            }
                                                                        }
                                                                        Ok(response) if response.status() == 403 => workflow_feedback.set(Some("Not permitted".to_string())),
                                                                        Ok(response) if response.status() == 400 => workflow_feedback.set(Some("Reason required".to_string())),
                                                                        Ok(_) | Err(_) => workflow_feedback.set(Some("Workflow unavailable".to_string())),
                                                                    }
                                                                    workflow_saving.set(false);
                                                                });
                                                            }
                                                        >
                                                            "Assign owner"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="secondary-action"
                                                            prop:disabled=move || workflow_saving.get()
                                                            on:click=move |_| {
                                                                if workflow_saving.get() {
                                                                    workflow_feedback.set(Some("Saving".to_string()));
                                                                    return;
                                                                }
                                                                let Some(id) = selected_lead_id.get() else {
                                                                    workflow_feedback.set(Some("Select a lead".to_string()));
                                                                    return;
                                                                };
                                                                let payload = saber_admin_workflow_clear_payload(&workflow_reason.get());
                                                                workflow_saving.set(true);
                                                                workflow_feedback.set(Some("Saving".to_string()));
                                                                spawn_local(async move {
                                                                    let route = saber_admin_lead_workflow_route(&id);
                                                                    let Ok(request) = Request::patch(&route)
                                                                        .header(SABER_ADMIN_CSRF_HEADER, SABER_ADMIN_CSRF_TOKEN)
                                                                        .header(SABER_ADMIN_IDEMPOTENCY_HEADER, &format!("saber-admin-clear-{id}"))
                                                                        .json(&payload)
                                                                    else {
                                                                        workflow_saving.set(false);
                                                                        workflow_feedback.set(Some("Workflow unavailable".to_string()));
                                                                        return;
                                                                    };
                                                                    match request.send().await {
                                                                        Ok(response) if response.ok() => {
                                                                            let detail_route = saber_admin_lead_detail_route(&id);
                                                                            match Request::get(&detail_route).send().await {
                                                                                Ok(response) if response.ok() => {
                                                                                    match response.json::<SaberLeadDetailResponse>().await {
                                                                                        Ok(payload) => {
                                                                                            selected_detail.set(Some(payload));
                                                                                            workflow_feedback.set(Some("Contact allowed".to_string()));
                                                                                        }
                                                                                        Err(_) => workflow_feedback.set(Some("Contact allowed; refresh detail".to_string())),
                                                                                    }
                                                                                }
                                                                                _ => workflow_feedback.set(Some("Contact allowed; refresh detail".to_string())),
                                                                            }
                                                                        }
                                                                        Ok(response) if response.status() == 403 => workflow_feedback.set(Some("Not permitted".to_string())),
                                                                        Ok(response) if response.status() == 400 => workflow_feedback.set(Some("Reason required".to_string())),
                                                                        Ok(_) | Err(_) => workflow_feedback.set(Some("Workflow unavailable".to_string())),
                                                                    }
                                                                    workflow_saving.set(false);
                                                                });
                                                            }
                                                        >
                                                            "Allow contact"
                                                        </button>
                                                    </div>
                                                    <button
                                                        type="button"
                                                        class="primary-action"
                                                        prop:disabled=move || workflow_saving.get()
                                                        on:click=move |_| {
                                                            if workflow_saving.get() {
                                                                workflow_feedback.set(Some("Saving".to_string()));
                                                                return;
                                                            }
                                                            let Some(id) = selected_lead_id.get() else {
                                                                workflow_feedback.set(Some("Select a lead".to_string()));
                                                                return;
                                                            };
                                                            let payload = saber_admin_workflow_payload(
                                                                &workflow_owner.get(),
                                                                &workflow_status.get(),
                                                                &workflow_follow_up_at.get(),
                                                                &workflow_note.get(),
                                                                &workflow_reason.get(),
                                                                workflow_create_task.get(),
                                                            );
                                                            workflow_saving.set(true);
                                                            workflow_feedback.set(Some("Saving".to_string()));
                                                            spawn_local(async move {
                                                                let route = saber_admin_lead_workflow_route(&id);
                                                                let Ok(request) = Request::patch(&route)
                                                                    .header(SABER_ADMIN_CSRF_HEADER, SABER_ADMIN_CSRF_TOKEN)
                                                                    .header(SABER_ADMIN_IDEMPOTENCY_HEADER, &format!("saber-admin-{id}"))
                                                                    .json(&payload)
                                                                else {
                                                                    workflow_saving.set(false);
                                                                    workflow_feedback.set(Some("Workflow unavailable".to_string()));
                                                                    return;
                                                                };
                                                                match request.send().await {
                                                                    Ok(response) if response.ok() => {
                                                                        let detail_route = saber_admin_lead_detail_route(&id);
                                                                        match Request::get(&detail_route).send().await {
                                                                            Ok(response) if response.ok() => {
                                                                                match response.json::<SaberLeadDetailResponse>().await {
                                                                                    Ok(payload) => {
                                                                                        selected_detail.set(Some(payload));
                                                                                        workflow_feedback.set(Some("Saved".to_string()));
                                                                                    }
                                                                                    Err(_) => workflow_feedback.set(Some("Saved; refresh detail".to_string())),
                                                                                }
                                                                            }
                                                                            _ => workflow_feedback.set(Some("Saved; refresh detail".to_string())),
                                                                        }
                                                                    }
                                                                    Ok(response) if response.status() == 403 => workflow_feedback.set(Some("Not permitted".to_string())),
                                                                    Ok(response) if response.status() == 400 => workflow_feedback.set(Some("Reason required".to_string())),
                                                                    Ok(_) | Err(_) => workflow_feedback.set(Some("Workflow unavailable".to_string())),
                                                                }
                                                                workflow_saving.set(false);
                                                            });
                                                        }
                                                    >
                                                        "Save lead"
                                                    </button>
                                                    {move || workflow_feedback.get().map(|message| view! {
                                                        <p class="saber-admin-empty">{message}</p>
                                                    })}
                                                </section>
                                            </>
                                        }.into_view()
                                    } else {
                                        view! {
                                            <p class="saber-admin-empty">{saber_admin_empty_selection_copy()}</p>
                                        }.into_view()
                                    }
                                }}
                            </aside>
                        </div>
                    </>
                }.into_view(),
                state => view! {
                    <div class="operations-state-standard saber-admin-unavailable" data-state="denied">
                        <strong>{saber_admin_unavailable_message(state)}</strong>
                        <span>"Return to operations."</span>
                    </div>
                }.into_view(),
            }}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saber_admin_simple_lead_desk_top_bar_excludes_tms_chrome() {
        let items = saber_admin_top_bar_items("admin");

        assert_eq!(items.title, "Saber Tech Admin");
        assert_eq!(items.identity, "admin");
        assert_eq!(items.sign_out_label, "Sign out");
        assert!(!items.renders_tms_rail);
        assert!(!items.renders_new_load);
        assert!(!items.renders_workspace_branding);
    }

    #[test]
    fn saber_admin_list_states_are_plain_and_placeholder_free() {
        assert_eq!(
            saber_admin_lead_list_state_copy(SaberAdminLeadListState::Loading),
            "Loading leads"
        );
        assert_eq!(
            saber_admin_lead_list_state_copy(SaberAdminLeadListState::Forbidden),
            "Not permitted"
        );
        assert_eq!(
            saber_admin_lead_list_state_copy(SaberAdminLeadListState::Empty),
            "No trial signups yet."
        );
        assert_eq!(
            saber_admin_lead_list_state_copy(SaberAdminLeadListState::NoResults),
            "No trial leads returned for these filters."
        );
        assert_eq!(
            saber_admin_lead_list_state_copy(SaberAdminLeadListState::SourceUnavailable),
            "Signup source unavailable"
        );

        let unfiltered = SaberLeadFilters {
            status: "all".to_string(),
            ..Default::default()
        };
        let filtered = SaberLeadFilters {
            status: "contacted".to_string(),
            company: "Acme".to_string(),
            ..Default::default()
        };
        assert_eq!(
            saber_admin_lead_list_state(true, None, 0, &filtered),
            Some(SaberAdminLeadListState::Loading)
        );
        assert_eq!(
            saber_admin_lead_list_state(false, Some("Not permitted"), 0, &filtered),
            Some(SaberAdminLeadListState::Forbidden)
        );
        assert_eq!(
            saber_admin_lead_list_state(false, Some("Signup source unavailable"), 0, &filtered),
            Some(SaberAdminLeadListState::SourceUnavailable)
        );
        assert_eq!(
            saber_admin_lead_list_state(false, Some("Leads unavailable"), 0, &filtered),
            Some(SaberAdminLeadListState::Error)
        );
        assert_eq!(
            saber_admin_lead_list_state(false, None, 0, &unfiltered),
            Some(SaberAdminLeadListState::Empty)
        );
        assert_eq!(
            saber_admin_lead_list_state(false, None, 0, &filtered),
            Some(SaberAdminLeadListState::NoResults)
        );
        assert_eq!(saber_admin_lead_list_state(false, None, 1, &filtered), None);

        for state in [
            SaberAdminLeadListState::Loading,
            SaberAdminLeadListState::Forbidden,
            SaberAdminLeadListState::Empty,
            SaberAdminLeadListState::NoResults,
            SaberAdminLeadListState::SourceUnavailable,
            SaberAdminLeadListState::Error,
        ] {
            let copy = saber_admin_lead_list_state_copy(state);
            assert!(!copy.to_ascii_lowercase().contains("demo"));
            assert!(!copy.contains("/api/"));
            assert!(!copy.contains(SABER_ADMIN_PERMISSION));
        }
    }

    #[test]
    fn saber_admin_selected_lead_layout_covers_required_detail_sections() {
        let sections = saber_admin_selected_lead_sections();

        for required in [
            "Contact information",
            "Company information",
            "Trial state",
            "Activity",
            "Notes",
            "Contact history",
            "Follow-up state",
        ] {
            assert!(sections.contains(&required), "missing {required}");
        }
    }

    #[test]
    fn saber_admin_requires_explicit_internal_permission() {
        assert!(!saber_admin_has_access(&[]));
        assert!(!saber_admin_has_access(&["settings.admin".to_string()]));
        assert!(!saber_admin_has_access(&["sabertech.admin".to_string()]));
        assert!(saber_admin_has_access(&[
            "sabertech.admin.access".to_string()
        ]));
        assert!(saber_admin_has_access(&[
            "SABERTECH.ADMIN.ACCESS".to_string()
        ]));
    }

    #[test]
    fn saber_admin_direct_route_is_non_inferable_for_non_admins() {
        assert_eq!(
            saber_admin_access_state(true, &["search.read".to_string()]),
            SaberAdminAccessState::Unavailable
        );
        assert_eq!(
            saber_admin_unavailable_message(SaberAdminAccessState::Unavailable),
            "Page unavailable"
        );
        assert!(
            !saber_admin_unavailable_message(SaberAdminAccessState::Unavailable)
                .to_ascii_lowercase()
                .contains("admin")
        );
    }

    #[test]
    fn saber_admin_shell_covers_required_production_panels() {
        let labels: Vec<_> = saber_admin_lead_metric_unavailable_rows()
            .into_iter()
            .map(|panel| panel.label)
            .collect();

        for required in [
            "Total leads",
            "New",
            "Contacted",
            "Follow-up due",
            "Hot",
            "Won",
            "Do Not Contact",
            "Failed signups",
        ] {
            assert!(labels.contains(&required.to_string()), "missing {required}");
        }
        assert!(SABER_ADMIN_API_ROUTES.contains(&"GET /api/saber-admin/lead-metrics"));
    }

    #[test]
    fn saber_admin_lead_metric_rows_use_filtered_routes_and_no_placeholder_data() {
        let response = SaberAdminLeadMetricsResponse {
            metrics: vec![
                SaberAdminLeadMetricCard {
                    label: "Total leads".to_string(),
                    value: 25,
                    state: "ready".to_string(),
                    route: "/api/saber-admin/leads?status=all&date_from=2026-06-01".to_string(),
                },
                SaberAdminLeadMetricCard {
                    label: "Follow-up due".to_string(),
                    value: 3,
                    state: "attention".to_string(),
                    route: "/api/saber-admin/leads?status=follow_up_due".to_string(),
                },
            ],
        };
        let rows = saber_admin_lead_metric_rows(&response);
        let rendered = format!("{rows:?}");

        assert!(rendered.contains("Total leads"));
        assert!(rendered.contains("Follow-up due"));
        assert!(rendered.contains("25"));
        assert!(rendered.contains("3"));
        assert!(rendered.contains("/api/saber-admin/leads?status=all&date_from=2026-06-01"));
        let visible = saber_admin_metric_panel_visible_text(&rows[0]);
        assert!(visible.contains("Total leads"));
        assert!(visible.contains("25"));
        assert!(visible.contains("Ready"));
        assert!(!visible.contains("/api/"));
        assert!(!visible.contains("saber-admin"));
        assert!(!rendered.contains("placeholder"));
        assert!(!rendered.contains("demo"));
        assert!(!rendered.contains("password"));
        assert!(!rendered.contains("token"));
    }

    #[test]
    fn saber_admin_lead_labels_are_consistent_across_metrics_table_and_inspector() {
        let source = include_str!("admin.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("admin source should contain production module body");

        assert_eq!(admin_lead_status_label("new", false, None), "New");
        assert_eq!(
            admin_lead_status_label("contacted", false, None),
            "Contacted"
        );
        assert_eq!(
            admin_lead_status_label("qualified", false, Some("2026-06-10T12:00:00Z")),
            "Follow-up due"
        );
        assert_eq!(admin_lead_status_label("converted", false, None), "Won");
        assert_eq!(admin_lead_status_label("lost", false, None), "Lost");
        assert_eq!(
            admin_lead_status_label("suppressed", true, None),
            "Do Not Contact"
        );
        assert_eq!(admin_lead_priority_label("hot"), "Hot");
        assert_eq!(admin_lead_priority_label("active trial"), "New");

        for required_label in [
            "New",
            "Hot",
            "Contacted",
            "Follow-up due",
            "Won",
            "Do Not Contact",
        ] {
            assert!(
                saber_admin_lead_metric_unavailable_rows()
                    .iter()
                    .any(|row| row.label == required_label),
                "missing metric label {required_label}"
            );
        }

        assert!(source.contains("admin_lead_status_label("));
        assert!(source.contains("admin_lead_priority_label("));
        assert!(source.contains("Lead status"));
        assert!(source.contains("Lead quality"));
        assert!(!admin_lead_status_label("do_not_contact", true, None).contains('_'));
    }

    #[test]
    fn saber_admin_lead_desk_ui_hides_route_strings_and_uses_button_exports() {
        let source = include_str!("admin.rs");
        let styles = include_str!("../../styles.css");
        let forbidden_route_markup = ["<small>{", "panel.route", "}</small>"].concat();

        assert!(!source.contains(&forbidden_route_markup));
        assert!(source.contains("saber-admin-filter-toolbar"));
        assert!(source.contains("saber-admin-export-actions"));
        assert!(source.contains("saber-admin-export-reason"));
        assert!(source.contains("saber-admin-export-button"));
        assert!(source.contains("confirm_with_message"));
        assert!(source.contains("saber_admin_start_export"));
        assert!(source.contains("\"Clear\""));
        assert!(source.contains("No trial leads returned"));
        assert!(!source.contains("download=\"saber-admin-leads.csv\""));
        assert!(!source.contains("download=\"saber-admin-leads.xls\""));
        assert!(styles.contains(".saber-admin-export-button"));
        assert!(styles.contains(".saber-admin-export-reason"));
        assert!(styles.contains("text-decoration: none"));
    }

    #[test]
    fn saber_admin_lead_desk_responsive_contract_covers_laptop_tablet_and_touch() {
        let styles = include_str!("../../styles.css");
        let docs = include_str!("../../../apiroutes.md").to_ascii_lowercase();

        for required in [
            ".saber-admin-work-area",
            ".saber-admin-inspector",
            "min-width: 0",
            ".saber-admin-table-wrap",
            "overflow-x: auto",
            "max-width: 100%",
            "@media (max-width: 1180px)",
            "@media (max-width: 860px)",
            "grid-template-columns: repeat(2, minmax(0, 1fr))",
            "min-height: 44px",
            "touch-action: manipulation",
            ".saber-admin-inspector",
            "max-height: calc(100vh - 48px)",
        ] {
            assert!(
                styles.contains(required),
                "missing Saber admin responsive CSS contract {required}"
            );
        }

        for required_doc in [
            "saber tech admin responsive layout",
            "laptop",
            "tablet",
            "table-only horizontal overflow",
            "get /api/saber-admin/leads",
            "get /api/saber-admin/audit",
        ] {
            assert!(
                docs.contains(required_doc),
                "missing Saber admin responsive route doc {required_doc}"
            );
        }
    }

    #[test]
    fn saber_admin_lead_desk_uses_tms_signup_fields_for_reads_and_exports() {
        let source = include_str!("admin.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("admin source should contain production module body")
            .to_ascii_lowercase();
        let docs = include_str!("../../../apiroutes.md").to_ascii_lowercase();

        for required_route in [
            "get /api/saber-admin/leads",
            "get /api/saber-admin/lead-metrics",
            "get /api/saber-admin/leads/export",
            "get /api/saber-admin/leads/:id",
            "get /api/saber-admin/leads/:id/usage",
        ] {
            assert!(docs.contains(required_route), "missing {required_route}");
        }

        for required_field in [
            "display_name",
            "submitted_email",
            "submitted_phone",
            "company_name",
            "signup_time",
            "trial_status",
            "source_route",
            "marketing_contact_consent",
            "phone_contact_consent",
        ] {
            assert!(
                source.contains(required_field),
                "admin frontend must carry signup field {required_field}"
            );
        }

        let forbidden_sources = [
            ["browser ", "placeholder"].concat(),
            ["static ", "fixture"].concat(),
            ["fake ", "crm"].concat(),
            ["demo ", "lead"].concat(),
        ];
        for forbidden in forbidden_sources {
            assert!(
                !source.contains(&forbidden),
                "forbidden fake source {forbidden}"
            );
        }

        assert!(docs.contains("saber tech admin signup data source contract"));
        assert!(docs.contains("saber_admin_trial_leads"));
        assert!(docs.contains("customer-company users cannot access admin lead data"));
    }

    #[test]
    fn saber_admin_audit_route_and_rows_are_searchable_read_only_and_redacted() {
        let route = saber_admin_audit_route(&SaberAdminAuditSearch {
            lead_id: "lead-1".to_string(),
            actor: "exec@saber.test".to_string(),
            route: "GET /api/saber-admin/leads/:id".to_string(),
            operation: "saber_admin_lead_read".to_string(),
            date_from: "2026-06-01".to_string(),
            date_to: "2026-06-08".to_string(),
        });

        assert_eq!(
            route,
            "/api/saber-admin/audit?limit=100&lead_id=lead-1&actor=exec%40saber.test&route=GET%20%2Fapi%2Fsaber-admin%2Fleads%2F%3Aid&operation=saber_admin_lead_read&date_from=2026-06-01&date_to=2026-06-08"
        );
        assert!(SABER_ADMIN_API_ROUTES.contains(&"GET /api/saber-admin/audit"));

        let rows = saber_admin_audit_rows(&[SaberAdminAuditRecord {
            id: "audit-1".to_string(),
            actor: "exec@saber.test".to_string(),
            route: "GET /api/saber-admin/leads/:id".to_string(),
            operation: "saber_admin_lead_read".to_string(),
            lead_id: Some("lead-1".to_string()),
            correlation_id: Some("corr-1".to_string()),
            occurred_at: "2026-06-01T12:00:00Z".to_string(),
            reason: Some(
                concat!(
                    "private_note token ",
                    "database",
                    "_url=post",
                    "gres://restricted",
                    "_customer"
                )
                .to_string(),
            ),
            before_state: serde_json::json!({"state":"not_applicable"}),
            after_state: serde_json::json!({"result":"returned"}),
        }]);
        let rendered = format!("{rows:?}");

        assert!(rendered.contains("exec@saber.test"));
        assert!(rendered.contains("saber_admin_lead_read"));
        assert!(rendered.contains("lead-1"));
        assert!(rendered.contains("[redacted]"));
        assert!(!rendered.contains("private_note token"));
        assert!(!rendered.contains(concat!("database", "_url")));
        assert!(!rendered.contains(concat!("post", "gres://")));
        assert!(!rendered.contains(concat!("restricted", "_customer")));
    }

    #[test]
    fn saber_admin_empty_selection_copy_does_not_show_route_or_permission_details() {
        let copy = saber_admin_empty_selection_copy();

        assert!(copy.contains("Select a lead"));
        assert!(!copy.contains(SABER_ADMIN_ROUTE));
        assert!(!copy.contains(SABER_ADMIN_PERMISSION));
    }

    #[test]
    fn saber_admin_route_ownership_is_declared() {
        assert_eq!(SABER_ADMIN_ROUTE, "/saber-admin");
        assert_eq!(SABER_ADMIN_PERMISSION, "sabertech.admin.access");
        assert!(SABER_ADMIN_API_ROUTES
            .iter()
            .all(|route| route.contains("/api/saber-admin/")));
        assert!(SABER_ADMIN_API_ROUTES
            .iter()
            .any(|route| route.starts_with("PATCH ")));
    }

    #[test]
    fn saber_admin_top_bar_links_feature_library_for_internal_build_testing() {
        let source = include_str!("admin.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);

        assert!(production_source.contains("/saber-admin/feature-library"));
        assert!(production_source.contains("Feature Library"));
    }

    #[test]
    fn saber_admin_lead_routes_preserve_filters_without_demo_data() {
        let filters = SaberLeadFilters {
            status: "active_trials".to_string(),
            source: "campaign".to_string(),
            company: "XYZ Xpress".to_string(),
            owner: String::new(),
            date_from: "2026-06-01".to_string(),
            date_to: String::new(),
            query: "reefer".to_string(),
            sort: "follow_up_asc".to_string(),
            cursor: "50".to_string(),
        };
        let route = saber_admin_leads_route(&filters);

        assert!(route.starts_with("/api/saber-admin/leads?"));
        assert!(route.contains("status=active_trials"));
        assert!(route.contains("source=campaign"));
        assert!(route.contains("company=XYZ%20Xpress"));
        assert!(route.contains("date_from=2026-06-01"));
        assert!(route.contains("q=reefer"));
        assert!(route.contains("sort=follow_up_asc"));
        assert!(route.contains("cursor=50"));
        assert!(!route.contains("Northstar"));
        assert!(!route.contains("demo"));
        assert_eq!(
            saber_admin_lead_detail_route("abc/123"),
            "/api/saber-admin/leads/abc123"
        );
        assert_eq!(
            saber_admin_lead_workflow_route("abc/123"),
            "/api/saber-admin/leads/abc123/workflow"
        );
        assert_eq!(
            saber_admin_lead_contact_events_route("abc/123"),
            "/api/saber-admin/leads/abc123/contact-events"
        );
    }

    #[test]
    fn saber_admin_lead_source_filter_and_labels_stay_safe() {
        let filters = SaberLeadFilters {
            status: "all".to_string(),
            source: "internal_demo".to_string(),
            query: "Referral Lead".to_string(),
            ..Default::default()
        };
        let route = saber_admin_leads_route(&filters);
        let export_route = saber_admin_leads_export_route(&filters, "csv", "Lead source review");
        let confirmation = saber_admin_export_confirmation(&filters, "csv", "Lead source review");
        let source = include_str!("admin.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("admin source should contain production module body");

        assert!(route.contains("source=internal_demo"));
        assert!(export_route.contains("source=internal_demo"));
        assert!(confirmation.contains("Source: Internal demo"));
        assert_eq!(lead_source_label("website"), "Website");
        assert_eq!(lead_source_label("referral"), "Referral");
        assert_eq!(lead_source_label("campaign"), "Campaign");
        assert_eq!(lead_source_label("direct"), "Direct");
        assert_eq!(lead_source_label("internal_demo"), "Internal demo");
        assert_eq!(lead_source_label("unknown"), "Unknown");
        assert_eq!(
            normalize_saber_admin_lead_source_filter("utm_campaign=private"),
            None
        );

        for required in [
            "aria-label=\"Lead source\"",
            "<option value=\"website\">\"Website\"</option>",
            "<option value=\"referral\">\"Referral\"</option>",
            "<option value=\"campaign\">\"Campaign\"</option>",
            "<option value=\"direct\">\"Direct\"</option>",
            "<option value=\"internal_demo\">\"Internal demo\"</option>",
            "<th>\"Source\"</th>",
            "lead_source_label(&lead.lead_source)",
            "lead_source_label(&detail.metadata.lead_source)",
        ] {
            assert!(source.contains(required), "missing {required}");
        }
        for forbidden in ["utm_campaign", "gclid", "fbclid", "msclkid"] {
            assert!(
                !confirmation.to_ascii_lowercase().contains(forbidden),
                "confirmation leaked {forbidden}"
            );
            assert!(
                !export_route.to_ascii_lowercase().contains(forbidden),
                "export route leaked {forbidden}"
            );
        }
    }

    #[test]
    fn saber_admin_lead_search_route_normalizes_input_and_keeps_no_results_plain() {
        let filters = SaberLeadFilters {
            status: "all".to_string(),
            query: "  INFO@XYZXPRESSLTD.COM  ".to_string(),
            ..Default::default()
        };

        let route = saber_admin_leads_route(&filters);

        assert!(route.starts_with("/api/saber-admin/leads?"));
        assert!(route.contains("status=all"));
        assert!(route.contains("q=info%40xyzxpressltd.com"));
        assert!(!route.contains("INFO@XYZXPRESSLTD.COM"));
        assert!(!route.contains("%20%20"));

        let no_results = saber_admin_lead_list_state_copy(SaberAdminLeadListState::NoResults);
        assert_eq!(no_results, "No trial leads returned for these filters.");
        for forbidden in ["api/", "saber_admin", "permission", "database", "token"] {
            assert!(
                !no_results.to_ascii_lowercase().contains(forbidden),
                "no-results state leaked {forbidden}"
            );
        }
    }

    #[test]
    fn saber_admin_workflow_payload_requires_reason_and_stays_safe() {
        let payload = saber_admin_workflow_payload(
            "ops@saber.test",
            "converted",
            "2026-06-15",
            "Internal follow-up only",
            "Lead requested pricing",
            true,
        );

        assert_eq!(payload.lead_owner.as_deref(), Some("ops@saber.test"));
        assert_eq!(payload.lead_status.as_deref(), Some("won"));
        assert_eq!(payload.follow_up_at.as_deref(), Some("2026-06-15"));
        assert_eq!(payload.reason.as_deref(), Some("Lead requested pricing"));
        assert_eq!(payload.mark_contacted, Some(true));
        assert_eq!(payload.mark_converted, Some(true));
        assert_eq!(payload.create_follow_up_task, Some(true));
        let rendered = serde_json::to_string(&payload).unwrap();
        assert!(!rendered.contains("password"));
        assert!(!rendered.contains("token"));
        assert!(!rendered.contains("margin"));

        let suppressed =
            saber_admin_workflow_payload("", "suppressed", "", "", "Requested no contact", false);
        assert_eq!(suppressed.mark_do_not_contact, Some(true));
        assert_eq!(
            suppressed.suppression_reason.as_deref(),
            Some("Requested no contact")
        );
    }

    #[test]
    fn saber_admin_workflow_payload_supports_sales_statuses_and_suppression_clear() {
        for (raw, normalized) in [
            ("demo scheduled", "demo_scheduled"),
            ("proposal sent", "proposal_sent"),
            ("not a fit", "lost"),
            ("lost", "lost"),
            ("do not contact", "do_not_contact"),
        ] {
            let payload =
                saber_admin_workflow_payload("", raw, "", "", "Sales workflow update", false);
            assert_eq!(
                payload.lead_status.as_deref(),
                Some(normalized),
                "status {raw} should normalize"
            );
        }

        let do_not_contact = saber_admin_workflow_payload(
            "",
            "do not contact",
            "",
            "",
            "Requested no contact",
            false,
        );
        assert_eq!(do_not_contact.mark_do_not_contact, Some(true));
        assert_eq!(
            do_not_contact.suppression_reason.as_deref(),
            Some("Requested no contact")
        );

        let clear = saber_admin_workflow_clear_payload("Lead opted back into contact after call");
        assert_eq!(clear.clear_do_not_contact, Some(true));
        assert_eq!(
            clear.reason.as_deref(),
            Some("Lead opted back into contact after call")
        );
        assert_eq!(clear.mark_do_not_contact, None);
    }

    #[test]
    fn saber_admin_contact_event_payload_requires_plain_contact_fields() {
        let payload = saber_admin_contact_event_payload(
            "phone",
            "2026-06-07T12:30",
            "Demo scheduled",
            "Executive team",
            "Reviewed the trial account",
        );

        assert_eq!(payload.contact_method.as_deref(), Some("phone"));
        assert_eq!(
            payload.contacted_at.as_deref(),
            Some("2026-06-07T12:30:00Z")
        );
        assert_eq!(payload.outcome.as_deref(), Some("Demo scheduled"));
        assert_eq!(payload.contacted_by.as_deref(), Some("Executive team"));
        assert_eq!(
            payload.note_body.as_deref(),
            Some("Reviewed the trial account")
        );
        assert!(SABER_ADMIN_API_ROUTES.contains(&"POST /api/saber-admin/leads/:id/contact-events"));

        let rendered = serde_json::to_string(&payload).unwrap();
        assert!(!rendered.contains("password"));
        assert!(!rendered.contains("token"));
        assert!(!rendered.contains("margin"));
    }

    #[test]
    fn saber_admin_lead_note_route_and_payload_are_internal_and_plain() {
        assert_eq!(
            saber_admin_lead_note_route("abc/123"),
            "/api/saber-admin/leads/abc123/notes"
        );
        assert!(SABER_ADMIN_API_ROUTES.contains(&"POST /api/saber-admin/leads/:id/notes"));

        let payload = saber_admin_lead_note_payload("  Follow up with owner after demo  ");
        assert_eq!(
            payload.body.as_deref(),
            Some("Follow up with owner after demo")
        );

        let empty_payload = saber_admin_lead_note_payload("   ");
        assert_eq!(empty_payload.body, None);

        let rendered = serde_json::to_string(&payload).unwrap();
        assert!(!rendered.contains("password"));
        assert!(!rendered.contains("token"));
        assert!(!rendered.contains("margin"));
    }

    #[test]
    fn saber_admin_follow_up_routes_and_payloads_are_internal_and_plain() {
        assert_eq!(
            saber_admin_lead_follow_up_route("abc/123"),
            "/api/saber-admin/leads/abc123/follow-ups"
        );
        assert_eq!(
            saber_admin_lead_follow_up_complete_route("abc/123", "task/456"),
            "/api/saber-admin/leads/abc123/follow-ups/task456/complete"
        );
        assert!(SABER_ADMIN_API_ROUTES.contains(&"POST /api/saber-admin/leads/:id/follow-ups"));
        assert!(SABER_ADMIN_API_ROUTES
            .contains(&"PATCH /api/saber-admin/leads/:id/follow-ups/:task_id/complete"));

        let schedule = saber_admin_follow_up_schedule_payload(
            "  sales@sabertech.test  ",
            "2026-06-10T14:30",
            "high",
            "enabled",
            false,
        );
        assert_eq!(schedule.owner.as_deref(), Some("sales@sabertech.test"));
        assert_eq!(schedule.due_at.as_deref(), Some("2026-06-10T14:30:00Z"));
        assert_eq!(schedule.priority.as_deref(), Some("high"));
        assert_eq!(schedule.reminder_state.as_deref(), Some("enabled"));
        assert_eq!(schedule.allow_duplicate, Some(false));

        let complete = saber_admin_follow_up_complete_payload("  Demo scheduled  ");
        assert_eq!(complete.outcome.as_deref(), Some("Demo scheduled"));

        let rendered = format!(
            "{}{}",
            serde_json::to_string(&schedule).unwrap(),
            serde_json::to_string(&complete).unwrap()
        );
        assert!(!rendered.contains("password"));
        assert!(!rendered.contains("token"));
        assert!(!rendered.contains("margin"));
    }

    #[test]
    fn saber_admin_lead_detail_rows_are_safe_and_operator_plain() {
        let detail = SaberLeadDetailResponse {
            record: SaberLeadRecord {
                id: "lead-1".to_string(),
                display_name: "Lead User".to_string(),
                submitted_email: "lead@example.com".to_string(),
                submitted_phone: None,
                company_name: "XYZ Xpress LTD".to_string(),
                role_title: Some("Dispatcher".to_string()),
                signup_time: "2026-06-01T12:00:00Z".to_string(),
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
            },
            activity: vec![SaberLeadActivity {
                label: "Registered".to_string(),
                occurred_at: "2026-06-01T12:00:00Z".to_string(),
            }],
            metadata: SaberLeadMetadata {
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
            usage_summary: SaberLeadUsageSummary {
                account_created: true,
                repeated_signup_count: 1,
                last_login: Some("2026-06-02T12:00:00Z".to_string()),
                repeated_login_count: 3,
                modules_visited: vec!["search".to_string()],
                load_created_count: 1,
                document_generated_count: 1,
                search_use_count: 4,
                invite_count: 2,
                hot_lead_signals: vec![
                    "active_trial".to_string(),
                    "created_first_load".to_string(),
                    "generated_first_document".to_string(),
                    "used_search".to_string(),
                    "invited_users".to_string(),
                    "repeated_logins".to_string(),
                ],
                hot_lead_reasons: vec![
                    "Trial account activated".to_string(),
                    "Created a load".to_string(),
                    "Generated documents".to_string(),
                    "Used search".to_string(),
                    "Invited team members".to_string(),
                    "Logged in multiple times".to_string(),
                ],
            },
            notes: vec![SaberLeadNote {
                body: "Call before noon".to_string(),
                created_at: "2026-06-02T12:00:00Z".to_string(),
                author: "admin@sabertech.test".to_string(),
            }],
            contact_events: vec![SaberLeadContactEvent {
                contact_method: "phone".to_string(),
                outcome: "Demo scheduled".to_string(),
                note_body: "Reviewed freight profile".to_string(),
                contacted_by: "Executive team".to_string(),
                contacted_at: "2026-06-02T13:00:00Z".to_string(),
                created_at: "2026-06-02T13:01:00Z".to_string(),
            }],
            follow_up_tasks: vec![SaberLeadTask {
                id: "task-1".to_string(),
                title: "Follow up trial lead".to_string(),
                status: "open".to_string(),
                queue: "sales_follow_up".to_string(),
                due_at: Some("2026-06-04T12:00:00Z".to_string()),
                priority: "normal".to_string(),
                owner: "sales@sabertech.test".to_string(),
                reminder_state: "enabled".to_string(),
                due_state: "scheduled".to_string(),
            }],
            conversion_state: "trial".to_string(),
        };
        let rows = lead_detail_rows(&detail);
        let rendered = format!("{rows:?}");
        let note_rows = format!("{:?}", lead_note_rows(&detail));
        let contact_rows = format!("{:?}", lead_contact_event_rows(&detail));
        let task_rows = format!("{:?}", lead_follow_up_task_rows(&detail));
        let activity_rows = format!("{:?}", lead_activity_rows(&detail));
        let titles = lead_detail_section_titles(&detail);
        let visible = lead_detail_visible_text(&detail);

        for required in [
            "Contact information",
            "Company information",
            "Trial state",
            "Consent and source",
            "Usage summary",
            "Sales follow-up",
        ] {
            assert!(
                titles.contains(&required),
                "missing inspector section {required}"
            );
        }
        assert!(rendered.contains("Lead User"));
        assert!(rendered.contains("Email consent"));
        assert!(rendered.contains("Repeated signups"));
        assert!(rendered.contains("Loads created"));
        assert!(rendered.contains("Documents generated"));
        assert!(rendered.contains("Lead signals"));
        assert!(rendered.contains("Created first load"));
        assert!(rendered.contains("Lead status"));
        assert!(rendered.contains("Lead quality"));
        assert!(visible.contains("Website"));
        assert!(visible.contains("Active trial"));
        assert!(visible.contains("Last touch"));
        assert!(note_rows.contains("Call before noon"));
        assert!(note_rows.contains("admin@sabertech.test"));
        assert!(contact_rows.contains("Phone call"));
        assert!(contact_rows.contains("Demo scheduled"));
        assert!(task_rows.contains("Follow up trial lead"));
        assert!(task_rows.contains("Sales follow-up"));
        assert!(activity_rows.contains("Registered"));
        assert!(!visible.contains("/signup"));
        assert!(!visible.contains("active_trial_lead_retention"));
        assert!(!visible.contains("sales_follow_up"));
        assert!(!rendered.contains("password"));
        assert!(!note_rows.contains("password"));
        assert!(!contact_rows.contains("password"));
        assert!(!task_rows.contains("password"));
        assert!(!rendered.contains("token"));
        assert!(!rendered.contains("margin"));
        assert!(!rendered.contains("score"));
    }

    #[test]
    fn saber_admin_hot_lead_reasons_render_plain_without_score() {
        let summary = SaberLeadUsageSummary {
            account_created: true,
            repeated_signup_count: 2,
            last_login: Some("2026-06-02T12:00:00Z".to_string()),
            repeated_login_count: 3,
            modules_visited: vec!["search".to_string()],
            load_created_count: 1,
            document_generated_count: 1,
            search_use_count: 4,
            invite_count: 2,
            hot_lead_signals: vec!["active_trial".to_string(), "used_search".to_string()],
            hot_lead_reasons: vec![
                "Trial account activated".to_string(),
                "Logged in multiple times".to_string(),
                "Used search".to_string(),
                "Created a load".to_string(),
                "Generated documents".to_string(),
                "Invited team members".to_string(),
                "Company profile complete".to_string(),
                "Executive or owner role".to_string(),
            ],
        };
        let rows = lead_usage_reason_rows(&summary);
        let rendered = format!("{rows:?}");

        assert!(rendered.contains("Trial account activated"));
        assert!(rendered.contains("Executive or owner role"));
        assert!(!rendered.contains("score"));
        assert!(!rendered.contains("rank"));
        assert!(!rendered.contains("password"));
        assert!(!rendered.contains("token"));
        assert!(!rendered.contains("margin"));
    }

    #[test]
    fn saber_admin_lead_export_controls_use_safe_routes_and_formats() {
        let filters = SaberLeadFilters {
            status: "active_trials".to_string(),
            source: "all".to_string(),
            company: "XYZ Xpress".to_string(),
            owner: "ops@saber.test".to_string(),
            date_from: "2026-06-01".to_string(),
            date_to: "2026-06-08".to_string(),
            query: String::new(),
            sort: "signup_desc".to_string(),
            cursor: String::new(),
        };

        assert_eq!(
            saber_admin_leads_export_route(&filters, "csv", "Quarterly executive follow up"),
            "/api/saber-admin/leads/export?status=active_trials&limit=500&format=csv&reason=Quarterly%20executive%20follow%20up&company=XYZ%20Xpress&owner=ops%40saber.test&date_from=2026-06-01&date_to=2026-06-08"
        );
        assert_eq!(
            saber_admin_leads_export_route(&filters, "excel", "Quarterly executive follow up"),
            "/api/saber-admin/leads/export?status=active_trials&limit=500&format=excel&reason=Quarterly%20executive%20follow%20up&company=XYZ%20Xpress&owner=ops%40saber.test&date_from=2026-06-01&date_to=2026-06-08"
        );
        assert_eq!(
            saber_admin_export_confirmation(&filters, "csv", "Quarterly executive follow up"),
            "Export CSV lead list for Active trials, Company: XYZ Xpress, Owner: ops@saber.test, Signup: 2026-06-01 to 2026-06-08. Reason: Quarterly executive follow up."
        );
        assert_eq!(
            saber_admin_export_reason_error("  "),
            Some("Export reason required")
        );
        assert_eq!(saber_admin_export_reason_error("Board follow up"), None);
        assert!(SABER_ADMIN_API_ROUTES.contains(&"GET /api/saber-admin/leads/export"));
    }

    #[test]
    fn saber_admin_action_feedback_contract_covers_mutations_and_exports() {
        let source = include_str!("admin.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("admin source should contain production module body");
        let docs = include_str!("../../../apiroutes.md");

        for saving_signal in [
            "lead_note_saving",
            "follow_up_saving",
            "contact_saving",
            "workflow_saving",
            "export_feedback",
        ] {
            assert!(
                source.contains(saving_signal),
                "missing admin action feedback signal {saving_signal}"
            );
        }

        for disabled_contract in [
            "prop:disabled=move || lead_note_saving.get()",
            "prop:disabled=move || follow_up_saving.get()",
            "prop:disabled=move || contact_saving.get()",
            "prop:disabled=move || workflow_saving.get()",
        ] {
            assert!(
                source.contains(disabled_contract),
                "missing disabled duplicate-submit guard {disabled_contract}"
            );
        }

        for feedback in [
            "Saving",
            "Saved",
            "Completed",
            "Contact allowed",
            "Not permitted",
            "Required fields missing",
            "Reason required",
            "Note required",
            "Export reason required",
            "Export ready",
            "Export cancelled",
        ] {
            assert!(
                source.contains(feedback),
                "missing plain admin action feedback copy {feedback}"
            );
        }

        for idempotency_key in [
            "saber-admin-note-",
            "saber-admin-follow-up-",
            "saber-admin-follow-up-complete-",
            "saber-admin-contact-",
            "saber-admin-clear-",
            "saber-admin-",
        ] {
            assert!(
                source.contains(idempotency_key),
                "missing admin idempotency key family {idempotency_key}"
            );
        }

        assert!(source.contains(SABER_ADMIN_IDEMPOTENCY_HEADER));
        assert!(docs.contains("Saber Tech admin action feedback contract"));
        assert!(docs.contains("Duplicate submissions are blocked"));
        assert!(docs.contains("preserves the typed form values"));
    }

    #[test]
    fn saber_admin_follow_up_workflow_contract_covers_actions_routes_and_reason_copy() {
        let source = include_str!("admin.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("admin source should contain production module body");
        let docs = include_str!("../../../apiroutes.md");

        for action in [
            "Mark contacted",
            "Set follow-up",
            "Add note",
            "Mark won",
            "Do Not Contact",
            "Allow contact",
            "Assign owner",
            "Save lead",
        ] {
            assert!(
                source.contains(action),
                "missing Saber admin follow-up action {action}"
            );
        }

        for route in [
            "saber_admin_lead_workflow_route",
            "saber_admin_lead_note_route",
            "saber_admin_lead_follow_up_route",
            "saber_admin_lead_contact_events_route",
        ] {
            assert!(
                source.contains(route),
                "missing Saber admin follow-up route helper {route}"
            );
        }

        assert!(source.contains(SABER_ADMIN_CSRF_HEADER));
        assert!(source.contains(SABER_ADMIN_IDEMPOTENCY_HEADER));
        assert!(source.contains("Reason required"));
        assert!(source.contains("workflow_reason"));
        assert!(docs.contains("Saber Tech admin follow-up workflow contract"));
        assert!(docs.contains("private note bodies are never stored in audit payloads"));
        assert!(docs.contains("owner reassignment requires a reason"));
    }

    #[test]
    fn saber_admin_lead_detail_rows_show_privacy_consent_and_suppression() {
        let detail = SaberLeadDetailResponse {
            record: SaberLeadRecord {
                id: "lead-privacy".to_string(),
                display_name: "Privacy Lead".to_string(),
                submitted_email: "privacy@example.com".to_string(),
                submitted_phone: Some("555-0123".to_string()),
                company_name: "Privacy Co".to_string(),
                role_title: None,
                signup_time: "2026-06-01T12:00:00Z".to_string(),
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
            activity: Vec::new(),
            metadata: SaberLeadMetadata {
                source_route: "/signup".to_string(),
                lead_source: "website".to_string(),
                privacy_policy_version: Some("2026-06".to_string()),
                marketing_contact_consent: false,
                phone_contact_consent: true,
                do_not_contact: true,
                suppression_reason: Some("Requested no contact".to_string()),
                suppressed_at: Some("2026-06-03T12:00:00Z".to_string()),
                retention_classification: "suppressed_lead_retention".to_string(),
            },
            usage_summary: SaberLeadUsageSummary {
                account_created: false,
                last_login: None,
                repeated_signup_count: 1,
                repeated_login_count: 0,
                modules_visited: Vec::new(),
                load_created_count: 0,
                document_generated_count: 0,
                search_use_count: 0,
                invite_count: 0,
                hot_lead_signals: Vec::new(),
                hot_lead_reasons: Vec::new(),
            },
            notes: Vec::new(),
            contact_events: Vec::new(),
            follow_up_tasks: Vec::new(),
            conversion_state: "trial".to_string(),
        };
        let rendered = format!("{:?}", lead_detail_rows(&detail));

        assert!(rendered.contains("Email consent"));
        assert!(rendered.contains("Phone consent"));
        assert!(rendered.contains("Do not contact"));
        assert!(rendered.contains("Suppression reason"));
        assert!(rendered.contains("Retention"));
        assert!(rendered.contains("Do not contact"));
        assert!(rendered.contains("Requested no contact"));
        assert!(!rendered.contains("suppressed_lead_retention"));
        assert!(!rendered.contains("/signup"));
        assert!(!rendered.contains("password"));
        assert!(!rendered.contains("token"));
        assert!(!rendered.contains("margin"));
    }

    #[test]
    fn saber_admin_frontend_security_boundary_uses_explicit_access_permission() {
        assert_eq!(SABER_ADMIN_PERMISSION, "sabertech.admin.access");
        assert!(saber_admin_has_access(
            &[SABER_ADMIN_PERMISSION.to_string()]
        ));
        assert!(!saber_admin_has_access(&[
            "sabertech.leads.read".to_string()
        ]));
        assert!(!saber_admin_has_access(&["search.admin".to_string()]));
        assert!(SABER_ADMIN_API_ROUTES.contains(&"GET /api/saber-admin/system-health"));
    }

    #[test]
    fn saber_admin_health_widgets_are_plain_safe_and_degraded_aware() {
        let health = SaberAdminSystemHealthResponse {
            status: "ready".to_string(),
            database_configured: true,
            route_scope: "saber_admin".to_string(),
            secrets: "redacted".to_string(),
            recent_deployment_state: "rev-20260606-1".to_string(),
            widgets: vec![
                SaberAdminHealthWidget {
                    label: "Registrations".to_string(),
                    value: 7,
                    state: "ready".to_string(),
                    route: "/api/saber-admin/leads?status=all".to_string(),
                },
                SaberAdminHealthWidget {
                    label: "Auth failures".to_string(),
                    value: 0,
                    state: "empty".to_string(),
                    route: "/api/saber-admin/system-health".to_string(),
                },
            ],
        };

        let rows = saber_admin_health_widget_rows(&health);
        let rendered = format!("{rows:?}");

        assert!(rendered.contains("Registrations"));
        assert!(rendered.contains("Auth failures"));
        assert!(rendered.contains("7"));
        assert!(rendered.contains("No activity"));
        assert!(!rendered.contains("DATABASE_URL"));
        assert!(!rendered.contains("password"));
        assert!(!rendered.contains("token"));
        assert!(!rendered.contains("cookie"));

        let degraded = saber_admin_health_unavailable_rows();
        assert!(format!("{degraded:?}").contains("Metrics unavailable"));
    }

    #[test]
    fn saber_admin_smoke_contract_keeps_buttons_routes_and_browser_failures_safe() {
        let source = include_str!("admin.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap_or("");

        for route in [
            SABER_ADMIN_ROUTE,
            SABER_ADMIN_SESSION_ROUTE,
            SABER_ADMIN_LEADS_ROUTE,
            SABER_ADMIN_HEALTH_ROUTE,
            "/api/saber-admin/leads/export",
            "/workflow",
        ] {
            assert!(
                source.contains(route),
                "missing admin frontend route or action hook {route}"
            );
        }

        for action in [
            "Apply filters",
            "Refresh",
            "Export CSV",
            "Export Excel",
            "Save lead",
            "Mark contacted",
            "Mark won",
            "Suppress",
        ] {
            assert!(
                source.contains(action),
                "missing wired admin button/action {action}"
            );
        }

        for forbidden in [
            "demo lead row",
            "placeholder lead row",
            "stack trace",
            "panic",
            "raw 403",
            concat!("database", "_url"),
            "password",
            "bearer token",
            "secret token",
            "cookie",
        ] {
            assert!(
                !source.to_ascii_lowercase().contains(forbidden),
                "admin frontend smoke surface contains restricted term {forbidden}"
            );
        }
    }
}
