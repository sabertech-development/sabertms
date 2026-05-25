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
    pub last_refreshed_at: Option<DateTime<Utc>>,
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
    pub owner: Option<String>,
    pub status: String,
    pub route_target: String,
    pub updated_at: Option<DateTime<Utc>>,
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

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct DashboardPreferences {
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
}
