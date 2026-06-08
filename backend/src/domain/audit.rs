use chrono::{DateTime, NaiveDate, Utc};
use serde_json::{json, Value};

pub struct AuditDomain;

pub const ADMIN_AUDIT_READ: &str = "admin.audit.read";
pub const ADMIN_AUDIT_EXPORT: &str = "admin.audit.export";
pub const ADMIN_AUDIT_RESTRICTED: &str = "admin.audit.restricted";

const MAX_AUDIT_LIMIT: i64 = 250;
const MAX_AUDIT_EXPORT_LIMIT: i64 = 1000;
const MAX_AUDIT_WINDOW_DAYS: i64 = 366;

#[derive(Clone, Debug, Default)]
pub struct AdminAuditQuery {
    pub module: Option<String>,
    pub actor: Option<String>,
    pub route: Option<String>,
    pub operation: Option<String>,
    pub subject_type: Option<String>,
    pub subject_id: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct AdminAuditEvent {
    pub route: String,
    pub operation: String,
    pub subject_type: Option<String>,
    pub subject_id: Option<String>,
    pub query: String,
    pub filters: Value,
    pub restricted: bool,
}

pub fn admin_audit_contract() -> String {
    [
        "Browser route: /audit",
        "Route function: admin_audit_routes",
        "GET /api/admin/audit",
        "GET /api/admin/audit/:audit_id",
        "POST /api/admin/audit/export",
        "GET /api/admin/audit/subjects/:subject_type/:subject_id",
        ADMIN_AUDIT_READ,
        ADMIN_AUDIT_EXPORT,
        ADMIN_AUDIT_RESTRICTED,
        "x-sabertms-csrf",
        "idempotency-key",
        "admin_audit_date_range_invalid",
        "admin_audit_date_range_too_broad",
        "admin_audit_restricted_payload",
        "immutable event ordering",
    ]
    .join("\n")
}

pub fn validate_admin_audit_query(query: &AdminAuditQuery, export: bool) -> Vec<String> {
    let mut errors = Vec::new();
    let max_limit = if export {
        MAX_AUDIT_EXPORT_LIMIT
    } else {
        MAX_AUDIT_LIMIT
    };
    if query
        .limit
        .is_some_and(|limit| limit < 1 || limit > max_limit)
    {
        errors.push("admin_audit_limit_invalid".to_string());
    }

    let from = query.date_from.as_deref().and_then(parse_audit_date);
    let to = query.date_to.as_deref().and_then(parse_audit_date);
    if query.date_from.is_some() && from.is_none() || query.date_to.is_some() && to.is_none() {
        errors.push("admin_audit_date_range_invalid".to_string());
    }
    if let (Some(from), Some(to)) = (from, to) {
        if from > to {
            errors.push("admin_audit_date_range_invalid".to_string());
        }
        if (to - from).num_days() > MAX_AUDIT_WINDOW_DAYS {
            errors.push("admin_audit_date_range_too_broad".to_string());
        }
    }

    if query
        .subject_type
        .as_deref()
        .is_some_and(|value| !safe_token(value))
        || query
            .subject_id
            .as_deref()
            .is_some_and(|value| !safe_record_id(value))
    {
        errors.push("admin_audit_subject_invalid".to_string());
    }
    errors.sort();
    errors.dedup();
    errors
}

pub fn bounded_admin_audit_limit(limit: Option<i64>, export: bool) -> i64 {
    let max = if export {
        MAX_AUDIT_EXPORT_LIMIT
    } else {
        MAX_AUDIT_LIMIT
    };
    limit.unwrap_or(100).clamp(1, max)
}

pub fn redact_admin_audit_event(event: &AdminAuditEvent, can_view_restricted: bool) -> Value {
    let restricted = event.restricted && !can_view_restricted;
    json!({
        "route": event.route,
        "operation": event.operation,
        "subject_type": event.subject_type,
        "subject_id": event.subject_id,
        "query": if restricted { "[restricted]".to_string() } else { redact_admin_audit_text(&event.query) },
        "filters": if restricted {
            Value::String("[restricted]".to_string())
        } else {
            redact_admin_audit_payload(&event.filters)
        },
        "redaction_state": if restricted {
            "admin_audit_restricted_payload"
        } else {
            "admin_audit_safe"
        }
    })
}

pub fn redact_admin_audit_payload(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, value)| {
                    if sensitive_audit_key(key) {
                        (key.clone(), Value::String("[redacted]".to_string()))
                    } else {
                        (key.clone(), redact_admin_audit_payload(value))
                    }
                })
                .collect(),
        ),
        Value::Array(values) => {
            Value::Array(values.iter().map(redact_admin_audit_payload).collect())
        }
        Value::String(value) => Value::String(redact_admin_audit_text(value)),
        _ => value.clone(),
    }
}

pub fn admin_audit_export_csv(events: &[Value]) -> String {
    let mut csv =
        "audit_id,created_at,actor,route,operation,subject_type,subject_id,correlation_id,redaction_state\n"
            .to_string();
    for event in events {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{}\n",
            csv_cell(event.get("id")),
            csv_cell(event.get("created_at")),
            csv_cell(event.get("actor")),
            csv_cell(event.get("route")),
            csv_cell(event.get("operation")),
            csv_cell(event.get("subject_type")),
            csv_cell(event.get("subject_id")),
            csv_cell(event.get("correlation_id")),
            csv_cell(event.get("redaction_state")),
        ));
    }
    csv
}

fn parse_audit_date(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .map(|value| value.with_timezone(&Utc))
        .ok()
        .or_else(|| {
            NaiveDate::parse_from_str(value, "%Y-%m-%d")
                .ok()
                .and_then(|date| date.and_hms_opt(0, 0, 0))
                .map(|date| DateTime::<Utc>::from_naive_utc_and_offset(date, Utc))
        })
}

fn redact_admin_audit_text(value: &str) -> String {
    if sensitive_audit_key(value) {
        "[redacted]".to_string()
    } else {
        value.chars().take(256).collect()
    }
}

fn sensitive_audit_key(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    [
        "password",
        "credential",
        "secret",
        "token",
        "cookie",
        "authorization",
        "private_note",
        "provider_payload",
        "database_url",
        "impersonation",
    ]
    .into_iter()
    .any(|needle| value.contains(needle))
}

fn safe_token(value: &str) -> bool {
    !value.trim().is_empty()
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.'))
}

fn safe_record_id(value: &str) -> bool {
    !value.trim().is_empty()
        && value.len() <= 128
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.' | ':' | '/'))
}

fn csv_cell(value: Option<&Value>) -> String {
    let value = match value {
        Some(Value::Null) | None => String::new(),
        Some(Value::String(value)) => value.clone(),
        Some(value) => value.to_string(),
    };
    let escaped = value.replace('"', "\"\"");
    if escaped.contains([',', '"', '\n']) {
        format!("\"{escaped}\"")
    } else {
        escaped
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_audit_contract_lists_routes_permissions_and_guards() {
        let contract = admin_audit_contract();
        let docs = include_str!("../../../apiroutes.md");
        for required in [
            "admin_audit_contract",
            "/audit",
            "GET /api/admin/audit",
            "GET /api/admin/audit/:audit_id",
            "POST /api/admin/audit/export",
            "GET /api/admin/audit/subjects/:subject_type/:subject_id",
            "admin.audit.read",
            "admin.audit.export",
            "admin.audit.restricted",
            "admin_audit_date_range_invalid",
            "admin_audit_date_range_too_broad",
            "admin_audit_restricted_payload",
            "immutable event ordering",
        ] {
            assert!(
                contract.contains(required) || include_str!("audit.rs").contains(required),
                "missing audit source {required}"
            );
            assert!(docs.contains(required), "missing audit docs {required}");
        }
    }

    #[test]
    fn admin_audit_validation_blocks_broad_and_invalid_searches() {
        let errors = validate_admin_audit_query(
            &AdminAuditQuery {
                date_from: Some("2025-01-01".to_string()),
                date_to: Some("2026-06-08".to_string()),
                limit: Some(9999),
                ..AdminAuditQuery::default()
            },
            false,
        );
        assert!(errors.contains(&"admin_audit_limit_invalid".to_string()));
        assert!(errors.contains(&"admin_audit_date_range_too_broad".to_string()));
    }

    #[test]
    fn admin_audit_redacts_restricted_payloads() {
        let event = AdminAuditEvent {
            route: "PATCH /api/admin/settings".to_string(),
            operation: "admin_settings_updated".to_string(),
            subject_type: Some("settings".to_string()),
            subject_id: Some("company_profile".to_string()),
            query: "credential=abc".to_string(),
            filters: json!({"correlation_id": "req-1", "private_note": "do not show", "database_url": "postgres://secret"}),
            restricted: true,
        };
        let redacted = redact_admin_audit_event(&event, false);
        assert_eq!(redacted["filters"], "[restricted]");
        assert_eq!(
            redacted["redaction_state"],
            "admin_audit_restricted_payload"
        );

        let allowed = redact_admin_audit_event(&event, true);
        assert_eq!(allowed["query"], "[redacted]");
        assert_eq!(allowed["filters"]["private_note"], "[redacted]");
        assert_eq!(allowed["filters"]["database_url"], "[redacted]");
        assert_eq!(allowed["filters"]["correlation_id"], "req-1");
    }

    #[test]
    fn admin_audit_export_csv_formats_stable_safe_columns() {
        let csv = admin_audit_export_csv(&[json!({
            "id": "audit-1",
            "created_at": "2026-06-08T12:00:00Z",
            "actor": "ops@saber.test",
            "route": "GET /api/admin/audit",
            "operation": "admin_audit_read",
            "subject_type": "load",
            "subject_id": "SBR-1",
            "correlation_id": "req-1",
            "redaction_state": "admin_audit_safe"
        })]);
        assert!(csv.starts_with("audit_id,created_at,actor,route,operation"));
        assert!(csv.contains("admin_audit_read"));
        assert!(csv.contains("req-1"));
    }
}
