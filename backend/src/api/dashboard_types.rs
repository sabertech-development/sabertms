use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const DASHBOARD_CONTRACT_VERSION: &str = "dashboard.v1";

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DashboardResponse {
    pub contract_version: String,
    #[serde(default)]
    pub summary: DashboardSummary,
    #[serde(default)]
    pub loads: Vec<DashboardLoad>,
    #[serde(default)]
    pub exceptions: Vec<DashboardException>,
    #[serde(default)]
    pub tasks: Vec<DashboardTask>,
    #[serde(default)]
    pub health: Vec<DashboardHealth>,
    #[serde(default)]
    pub activity: Vec<DashboardActivity>,
    #[serde(default)]
    pub alert_rules: Vec<DashboardAlertRule>,
    #[serde(default)]
    pub forecast: Vec<DashboardForecastPanel>,
    #[serde(default)]
    pub panel_freshness: Vec<DashboardPanelFreshness>,
    #[serde(default)]
    pub latest_action_outcomes: Vec<DashboardActionOutcome>,
    #[serde(default)]
    pub pinned_critical_work: Vec<DashboardPinnedCriticalWork>,
    #[serde(default)]
    pub manager_notes: Vec<DashboardManagerNote>,
    #[serde(default)]
    pub preferences: DashboardPreferences,
    #[serde(default)]
    pub bulk: Option<DashboardBulkResponse>,
    #[serde(default)]
    pub next_cursor: Option<String>,
    #[serde(default)]
    pub warnings: Vec<DashboardWarning>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardSummary {
    #[serde(default)]
    pub active_loads: i64,
    #[serde(default)]
    pub uncovered_loads: i64,
    #[serde(default)]
    pub late_pickups: i64,
    #[serde(default)]
    pub late_deliveries: i64,
    #[serde(default)]
    pub open_exceptions: i64,
    #[serde(default)]
    pub overdue_tasks: i64,
    #[serde(default)]
    pub forecast_risk_count: i64,
    #[serde(default)]
    pub forecast_risk_state: Option<String>,
    #[serde(default)]
    pub last_refreshed_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardForecastPanel {
    #[serde(default)]
    pub operating_window: Option<String>,
    #[serde(default)]
    pub window_start_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub window_end_at: Option<DateTime<Utc>>,
    pub window_hours: i64,
    pub pickup_count: i64,
    pub delivery_count: i64,
    pub billing_packets: i64,
    pub tenders: i64,
    pub document_deadlines: i64,
    pub tracking_checkins: i64,
    pub customer_escalations: i64,
    #[serde(default)]
    pub overnight_handoffs: i64,
    pub risk_state: String,
    #[serde(default)]
    pub stale_source: bool,
    #[serde(default)]
    pub restricted: bool,
    pub route_target: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardPanelFreshness {
    pub section: String,
    pub state: String,
    #[serde(default)]
    pub as_of: Option<DateTime<Utc>>,
    #[serde(default)]
    pub age_seconds: Option<i64>,
    #[serde(default)]
    pub route_target: Option<String>,
    #[serde(default)]
    pub message: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardLoad {
    pub id: String,
    pub load_number: String,
    pub status: String,
    #[serde(default)]
    pub customer_id: Option<String>,
    pub customer: String,
    pub origin: String,
    pub destination: String,
    pub pickup_at: Option<DateTime<Utc>>,
    pub delivery_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub carrier_id: Option<String>,
    pub carrier: Option<String>,
    #[serde(default)]
    pub customer_priority_tier: Option<String>,
    #[serde(default)]
    pub customer_sla_minutes: Option<i64>,
    #[serde(default)]
    pub customer_priority_score: Option<i64>,
    #[serde(default)]
    pub customer_priority_rationale: Option<String>,
    #[serde(default)]
    pub revenue_priority: Option<String>,
    #[serde(default)]
    pub margin_priority: Option<String>,
    #[serde(default)]
    pub contract_priority: Option<String>,
    pub owner: Option<String>,
    pub updated_at: DateTime<Utc>,
    pub route_target: String,
    pub loadboard_source_id: Option<String>,
    pub push_status: Option<String>,
    #[serde(default)]
    pub loadboard_last_sync_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub loadboard_sync_error: Option<String>,
    #[serde(default)]
    pub loadboard_route_target: Option<String>,
    #[serde(default)]
    pub document_readiness: Vec<DashboardDocumentReadiness>,
    #[serde(default)]
    pub accounting_readiness: Vec<DashboardAccountingReadiness>,
    #[serde(default)]
    pub tracking_readiness: Vec<DashboardTrackingReadiness>,
    #[serde(default)]
    pub message_indicators: Vec<DashboardMessageIndicator>,
    #[serde(default)]
    pub escalation: Option<DashboardEscalation>,
    #[serde(default)]
    pub shift_handoff: Option<DashboardShiftHandoff>,
    #[serde(default)]
    pub latest_action_outcome: Option<DashboardActionOutcome>,
    #[serde(default)]
    pub pinned_critical_work: Option<DashboardPinnedCriticalWork>,
    #[serde(default)]
    pub manager_notes: Vec<DashboardManagerNote>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardEscalation {
    pub escalation_type: String,
    pub severity: String,
    pub target_manager_email: String,
    pub due_at: DateTime<Utc>,
    pub reason: String,
    pub audit_reference: String,
    pub state: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardManagerNote {
    pub note_id: String,
    pub source_record_kind: String,
    pub source_record_id: String,
    pub body: String,
    pub author_email: String,
    pub visibility: String,
    pub redacted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub audit_reference: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardShiftHandoff {
    pub handoff_id: String,
    pub next_shift_owner_email: String,
    pub handoff_at: DateTime<Utc>,
    pub notes: String,
    pub unresolved_risk_acceptance: bool,
    pub manager_signoff: bool,
    #[serde(default)]
    pub blockers: Vec<String>,
    #[serde(default)]
    pub stale_work: Vec<String>,
    #[serde(default)]
    pub owner_changes: Vec<String>,
    #[serde(default)]
    pub open_exceptions: Vec<String>,
    #[serde(default)]
    pub failed_integrations: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardAlertRule {
    pub id: String,
    pub name: String,
    pub rule_type: String,
    pub owner_email: String,
    pub scope: String,
    pub threshold: i64,
    pub schedule: String,
    pub notification_target: String,
    #[serde(default)]
    pub last_run_at: Option<DateTime<Utc>>,
    pub next_run_at: DateTime<Utc>,
    #[serde(default)]
    pub result_count: Option<i64>,
    pub result_state: String,
    pub route_target: String,
    #[serde(default)]
    pub restricted: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardDocumentReadiness {
    pub kind: String,
    pub label: String,
    pub state: String,
    #[serde(default)]
    pub route_target: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardAccountingReadiness {
    pub kind: String,
    pub label: String,
    pub state: String,
    #[serde(default)]
    pub route_target: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardTrackingReadiness {
    pub kind: String,
    pub label: String,
    pub state: String,
    #[serde(default)]
    pub route_target: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardMessageIndicator {
    pub kind: String,
    pub label: String,
    pub unread_count: i64,
    #[serde(default)]
    pub route_target: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardException {
    pub id: String,
    pub exception_type: String,
    pub severity: String,
    pub source_record_id: String,
    pub source_record_kind: String,
    #[serde(default)]
    pub root_cause: Option<String>,
    pub owner: Option<String>,
    pub status: String,
    pub route_target: String,
    pub updated_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub escalation: Option<DashboardEscalation>,
    #[serde(default)]
    pub shift_handoff: Option<DashboardShiftHandoff>,
    #[serde(default)]
    pub latest_action_outcome: Option<DashboardActionOutcome>,
    #[serde(default)]
    pub pinned_critical_work: Option<DashboardPinnedCriticalWork>,
    #[serde(default)]
    pub manager_notes: Vec<DashboardManagerNote>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardTask {
    pub id: String,
    pub title: String,
    pub status: String,
    #[serde(default)]
    pub task_type: Option<String>,
    #[serde(default)]
    pub priority: Option<String>,
    pub owner: Option<String>,
    #[serde(default)]
    pub queue: Option<String>,
    pub due_at: Option<DateTime<Utc>>,
    pub source_record_id: Option<String>,
    pub source_record_kind: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub created_by: Option<String>,
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub sla_state: Option<String>,
    #[serde(default)]
    pub escalation: Option<DashboardEscalation>,
    #[serde(default)]
    pub shift_handoff: Option<DashboardShiftHandoff>,
    #[serde(default)]
    pub latest_action_outcome: Option<DashboardActionOutcome>,
    #[serde(default)]
    pub pinned_critical_work: Option<DashboardPinnedCriticalWork>,
    #[serde(default)]
    pub manager_notes: Vec<DashboardManagerNote>,
    pub route_target: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardHealth {
    pub provider: String,
    pub state: String,
    pub latency_ms: Option<i64>,
    pub last_checked_at: Option<DateTime<Utc>>,
    pub failure_reason: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardActivity {
    pub id: String,
    pub activity_type: String,
    pub actor: Option<String>,
    pub source_record_id: Option<String>,
    pub source_record_kind: Option<String>,
    pub message: String,
    pub occurred_at: DateTime<Utc>,
    pub route_target: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardActionOutcome {
    pub action: String,
    #[serde(default)]
    pub actor: Option<String>,
    pub occurred_at: DateTime<Utc>,
    pub result: String,
    pub affected_count: i64,
    pub skipped_count: i64,
    pub failed_count: i64,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub correlation_id: Option<String>,
    #[serde(default)]
    pub audit_reference: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardPinnedCriticalWork {
    pub pin_id: String,
    pub source_record_kind: String,
    pub source_record_id: String,
    pub reason: String,
    pub owner: String,
    #[serde(default)]
    pub expires_at: Option<DateTime<Utc>>,
    pub audit_reference: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardPreferences {
    #[serde(default)]
    pub selected_mode: Option<String>,
    #[serde(default)]
    pub layout: Vec<String>,
    #[serde(default)]
    pub density: Option<String>,
    #[serde(default)]
    pub columns: Vec<String>,
    #[serde(default)]
    pub open_sections: Vec<String>,
    #[serde(default)]
    pub inspector_width_px: Option<u16>,
    #[serde(default)]
    pub inspector_pinned: Option<bool>,
    #[serde(default)]
    pub inspector_collapsed: Option<bool>,
    #[serde(default)]
    pub active_layout_id: Option<String>,
    #[serde(default)]
    pub saved_layouts: Vec<DashboardSavedLayoutContract>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardSavedLayoutContract {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub sections: Vec<String>,
    #[serde(default)]
    pub immutable: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardBulkResponse {
    pub succeeded: usize,
    pub failed: usize,
    pub skipped: usize,
    pub changed: usize,
    pub message: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardWarning {
    pub code: String,
    pub section: Option<String>,
    pub message: String,
    #[serde(default)]
    pub route_family: Option<String>,
    #[serde(default)]
    pub source_count: Option<i64>,
    #[serde(default)]
    pub dashboard_count: Option<i64>,
    #[serde(default)]
    pub tolerance: Option<i64>,
    #[serde(default)]
    pub correlation_id: Option<String>,
}

impl DashboardResponse {
    pub fn empty() -> Self {
        Self {
            contract_version: DASHBOARD_CONTRACT_VERSION.to_string(),
            summary: DashboardSummary::default(),
            loads: Vec::new(),
            exceptions: Vec::new(),
            tasks: Vec::new(),
            health: Vec::new(),
            activity: Vec::new(),
            alert_rules: Vec::new(),
            forecast: Vec::new(),
            panel_freshness: Vec::new(),
            latest_action_outcomes: Vec::new(),
            pinned_critical_work: Vec::new(),
            manager_notes: Vec::new(),
            preferences: DashboardPreferences::default(),
            bulk: None,
            next_cursor: None,
            warnings: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn dashboard_response_contract_envelope_is_versioned() {
        let response = DashboardResponse::empty();
        let value = serde_json::to_value(response).unwrap();

        assert_eq!(value["contract_version"], "dashboard.v1");
        assert!(value["summary"].is_object());
        assert!(value["loads"].is_array());
        assert!(value["exceptions"].is_array());
        assert!(value["tasks"].is_array());
        assert!(value["health"].is_array());
        assert!(value["activity"].is_array());
        assert!(value["preferences"].is_object());
    }

    #[test]
    fn dashboard_contract_deserializes_empty_response() {
        let value = json!({
            "contract_version": "dashboard.v1",
            "summary": {},
            "loads": [],
            "exceptions": [],
            "tasks": [],
            "health": [],
            "activity": [],
            "preferences": {},
            "bulk": null,
            "next_cursor": null,
            "warnings": []
        });

        let response: DashboardResponse = serde_json::from_value(value).unwrap();

        assert_eq!(response.contract_version, DASHBOARD_CONTRACT_VERSION);
        assert!(response.loads.is_empty());
        assert!(response.bulk.is_none());
    }

    #[test]
    fn dashboard_contract_deserializes_populated_response_with_explicit_nulls() {
        let value = json!({
            "contract_version": "dashboard.v1",
            "summary": {
                "active_loads": 7,
                "uncovered_loads": 2,
                "late_pickups": 1,
                "late_deliveries": 0,
                "open_exceptions": 3,
                "overdue_tasks": 4,
                "last_refreshed_at": null
            },
            "loads": [{
                "id": "load-1",
                "load_number": "SBR-1001",
                "status": "covered",
                "customer": "Saber Retail",
                "origin": "Los Angeles, CA",
                "destination": "Phoenix, AZ",
                "pickup_at": null,
                "delivery_at": null,
                "carrier": null,
                "owner": "ops@saber.example",
                "updated_at": "2026-05-23T14:30:00Z",
                "route_target": "/loads/load-1",
                "loadboard_source_id": null,
                "push_status": null
            }],
            "exceptions": [{
                "id": "ex-1",
                "exception_type": "missing_document",
                "severity": "high",
                "source_record_id": "load-1",
                "source_record_kind": "load",
                "owner": null,
                "status": "open",
                "route_target": "/loads/load-1",
                "updated_at": null
            }],
            "tasks": [{
                "id": "task-1",
                "title": "Call carrier",
                "status": "open",
                "priority": "normal",
                "owner": null,
                "queue": "dispatch",
                "due_at": null,
                "source_record_id": "load-1",
                "source_record_kind": "load",
                "source": "manual",
                "created_by": "ops@saber.example",
                "updated_at": "2026-05-23T14:30:00Z",
                "sla_state": "open",
                "route_target": "/tasks/task-1"
            }],
            "health": [{
                "provider": "database",
                "state": "online",
                "latency_ms": null,
                "last_checked_at": null,
                "failure_reason": null
            }],
            "activity": [{
                "id": "act-1",
                "activity_type": "load_update",
                "actor": null,
                "source_record_id": "load-1",
                "source_record_kind": "load",
                "message": "Status updated",
                "occurred_at": "2026-05-23T14:30:00Z",
                "route_target": "/loads/load-1"
            }],
            "preferences": {
                "layout": ["summary", "load-console"],
                "density": "compact",
                "columns": ["load", "status"],
                "open_sections": ["summary"],
                "inspector_width_px": 360,
                "inspector_pinned": true,
                "inspector_collapsed": false,
                "active_layout_id": null,
                "saved_layouts": []
            },
            "bulk": {
                "succeeded": 2,
                "failed": 1,
                "skipped": 0,
                "changed": 2,
                "message": null
            },
            "next_cursor": null,
            "warnings": []
        });

        let response: DashboardResponse = serde_json::from_value(value).unwrap();

        assert_eq!(response.summary.active_loads, 7);
        assert_eq!(response.loads[0].carrier, None);
        assert_eq!(response.exceptions[0].owner, None);
        assert_eq!(response.tasks[0].due_at, None);
        assert_eq!(response.tasks[0].priority.as_deref(), Some("normal"));
        assert_eq!(response.tasks[0].queue.as_deref(), Some("dispatch"));
        assert_eq!(response.tasks[0].source.as_deref(), Some("manual"));
        assert_eq!(
            response.tasks[0].created_by.as_deref(),
            Some("ops@saber.example")
        );
        assert_eq!(response.tasks[0].sla_state.as_deref(), Some("open"));
        assert_eq!(response.health[0].latency_ms, None);
        assert_eq!(response.activity[0].actor, None);
        assert_eq!(response.preferences.active_layout_id, None);
        assert_eq!(response.bulk.unwrap().failed, 1);
    }

    #[test]
    fn dashboard_contract_deserializes_backwards_compatible_response() {
        let value = json!({
            "contract_version": "dashboard.v1",
            "summary": {},
            "loads": [],
            "exceptions": [],
            "tasks": [],
            "health": [],
            "activity": [],
            "preferences": {}
        });

        let response: DashboardResponse = serde_json::from_value(value).unwrap();

        assert_eq!(response.next_cursor, None);
        assert!(response.warnings.is_empty());
        assert!(response.bulk.is_none());
        assert!(response.preferences.saved_layouts.is_empty());
    }

    #[test]
    fn dashboard_preferences_contract_includes_selected_role_mode() {
        let preferences = DashboardPreferences {
            selected_mode: Some("tracking".to_string()),
            layout: vec!["summary".to_string(), "load-console".to_string()],
            columns: vec!["load".to_string(), "tracking".to_string()],
            ..DashboardPreferences::default()
        };

        let value = serde_json::to_value(preferences).unwrap();

        assert_eq!(value["selected_mode"], "tracking");
        assert_eq!(value["layout"], json!(["summary", "load-console"]));
        assert_eq!(value["columns"], json!(["load", "tracking"]));
    }

    #[test]
    fn dashboard_contract_docs_frontend_and_backend_fields_stay_aligned() {
        let frontend =
            include_str!("../../../frontend/src/pages/dashboard.rs").to_ascii_lowercase();
        let apiroutes = include_str!("../../../apiroutes.md").to_ascii_lowercase();

        for route in [
            "get /api/dashboard",
            "get /api/dashboard/loads",
            "get /api/dashboard/exceptions",
            "get /api/dashboard/tasks",
            "get /api/dashboard/health",
            "get /api/dashboard/activity",
            "post /api/dashboard/refresh",
            "get /api/dashboard/records/:record_kind/:record_id",
        ] {
            assert!(
                apiroutes.contains(route),
                "missing documented route {route}"
            );
        }

        for field in [
            "contract_version",
            "summary",
            "loads",
            "exceptions",
            "tasks",
            "health",
            "activity",
            "preferences",
            "bulk",
            "next_cursor",
            "warnings",
            "document_readiness",
            "accounting_readiness",
            "tracking_readiness",
            "message_indicators",
            "loadboard_route_target",
            "route_target",
        ] {
            assert!(
                apiroutes.contains(field),
                "missing documented field {field}"
            );
        }

        for frontend_field in [
            "dashboarddataresponse",
            "dashboardloadcontract",
            "dashboardsummarycontract",
            "dashboardexceptioncontract",
            "dashboardtaskcontract",
            "dashboardhealthcontract",
            "dashboardactivitycontract",
            "dashboardpreferencescontract",
            "dashboardbulkoutcome",
            "dashboardwarningcontract",
            "document_readiness",
            "accounting_readiness",
            "tracking_readiness",
            "message_indicators",
            "next_cursor",
            "warnings",
        ] {
            assert!(
                frontend.contains(frontend_field),
                "missing frontend contract field {frontend_field}"
            );
        }
    }

    #[test]
    fn dashboard_action_outcome_history_contract_is_safe_and_documented() {
        let value = json!({
            "contract_version": "dashboard.v1",
            "summary": {},
            "loads": [{
                "id": "load-1",
                "load_number": "SBR-1001",
                "status": "covered",
                "customer": "Saber Retail",
                "origin": "Los Angeles, CA",
                "destination": "Phoenix, AZ",
                "pickup_at": null,
                "delivery_at": null,
                "carrier": null,
                "owner": "ops@saber.example",
                "updated_at": "2026-05-23T14:30:00Z",
                "route_target": "/loads/load-1",
                "loadboard_source_id": null,
                "push_status": null,
                "latest_action_outcome": {
                    "action": "assign",
                    "actor": "manager@saber.example",
                    "occurred_at": "2026-05-23T14:31:00Z",
                    "result": "success",
                    "affected_count": 1,
                    "skipped_count": 0,
                    "failed_count": 0,
                    "reason": "Assignment updated",
                    "correlation_id": "corr-123",
                    "audit_reference": "search_audit_log"
                }
            }],
            "exceptions": [],
            "tasks": [],
            "health": [],
            "activity": [],
            "preferences": {}
        });

        let response: DashboardResponse = serde_json::from_value(value).unwrap();
        let outcome = response.loads[0].latest_action_outcome.as_ref().unwrap();

        assert_eq!(outcome.action, "assign");
        assert_eq!(outcome.result, "success");
        assert_eq!(outcome.affected_count, 1);
        assert_eq!(outcome.skipped_count, 0);
        assert_eq!(outcome.failed_count, 0);
        assert_eq!(outcome.reason.as_deref(), Some("Assignment updated"));
        assert_eq!(outcome.correlation_id.as_deref(), Some("corr-123"));
        assert_eq!(outcome.audit_reference.as_deref(), Some("search_audit_log"));

        let serialized = serde_json::to_string(&response).unwrap();
        for forbidden in [
            "postgres://",
            "sqlstate",
            "stack trace",
            "bearer ",
            "password",
        ] {
            assert!(!serialized.to_ascii_lowercase().contains(forbidden));
        }
        assert!(include_str!("../../../apiroutes.md").contains("latest_action_outcome"));
    }

    #[test]
    fn dashboard_pinned_critical_work_contract_is_safe_and_documented() {
        let value = json!({
            "contract_version": "dashboard.v1",
            "summary": {},
            "loads": [{
                "id": "load-1",
                "load_number": "SBR-1001",
                "status": "covered",
                "customer": "Saber Retail",
                "origin": "Los Angeles, CA",
                "destination": "Phoenix, AZ",
                "pickup_at": null,
                "delivery_at": null,
                "carrier": null,
                "owner": "ops@saber.example",
                "updated_at": "2026-05-23T14:30:00Z",
                "route_target": "/loads/load-1",
                "loadboard_source_id": null,
                "push_status": null,
                "pinned_critical_work": {
                    "pin_id": "pin-1",
                    "source_record_kind": "load",
                    "source_record_id": "load-1",
                    "reason": "Customer escalation must stay visible",
                    "owner": "manager@saber.example",
                    "expires_at": "2026-05-24T14:30:00Z",
                    "audit_reference": "search_audit_log",
                    "created_at": "2026-05-23T14:30:00Z"
                }
            }],
            "exceptions": [],
            "tasks": [],
            "health": [],
            "activity": [],
            "preferences": {}
        });

        let response: DashboardResponse = serde_json::from_value(value).unwrap();
        let pin = response.loads[0].pinned_critical_work.as_ref().unwrap();

        assert_eq!(pin.source_record_kind, "load");
        assert_eq!(pin.reason, "Customer escalation must stay visible");
        assert_eq!(pin.owner, "manager@saber.example");
        assert_eq!(pin.audit_reference, "search_audit_log");
        assert!(pin.expires_at.is_some());
        assert!(include_str!("../../../apiroutes.md").contains("pinned_critical_work"));
    }
}
