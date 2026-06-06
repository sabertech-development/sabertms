use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

const REDACTED: &str = "[redacted]";
const MAX_AUDIT_TEXT_LEN: usize = 256;

pub(crate) const INSERT_SEARCH_AUDIT_SQL: &str = r#"
insert into search_audit_log (
    id, user_id, company_name, route, operation, result_type, record_id,
    source, success, correlation_id, query, scope, filters, result_count, duration_ms
)
values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13::jsonb, $14, $15)
"#;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchAuditEvent {
    pub user_id: Option<Uuid>,
    pub company_name: Option<String>,
    pub route: String,
    pub operation: String,
    pub result_type: Option<String>,
    pub record_id: Option<String>,
    pub source: String,
    pub success: bool,
    pub correlation_id: Option<String>,
    pub query: String,
    pub scope: String,
    pub filters: Value,
    pub result_count: i32,
    pub duration_ms: i32,
}

impl SearchAuditEvent {
    pub fn new(
        user_id: Option<Uuid>,
        query: Option<&str>,
        scope: &str,
        filters: Value,
        result_count: usize,
        duration_ms: u128,
    ) -> Self {
        Self {
            user_id,
            company_name: None,
            route: String::new(),
            operation: "search".to_string(),
            result_type: None,
            record_id: None,
            source: "saber_tms".to_string(),
            success: true,
            correlation_id: None,
            query: sanitize_audit_text(query.unwrap_or_default()),
            scope: sanitize_audit_text(scope),
            filters: sanitize_audit_value(filters),
            result_count: clamp_i32(result_count as u128),
            duration_ms: clamp_i32(duration_ms),
        }
    }

    pub fn rejected(
        user_id: Option<Uuid>,
        query: Option<&str>,
        scope: &str,
        filters: Value,
        duration_ms: u128,
    ) -> Self {
        let mut event = Self::new(user_id, query, scope, filters, 0, duration_ms);
        event.success = false;
        event
    }

    pub fn for_company(mut self, company_name: Option<&str>) -> Self {
        self.company_name = company_name
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(sanitize_audit_text);
        self
    }

    pub fn with_route(mut self, route: &str) -> Self {
        self.route = sanitize_audit_text(route);
        self
    }

    pub fn with_operation(mut self, operation: &str) -> Self {
        self.operation = sanitize_audit_text(operation);
        self
    }

    pub fn with_record(mut self, result_type: Option<&str>, record_id: Option<&str>) -> Self {
        self.result_type = result_type.map(sanitize_audit_text);
        self.record_id = record_id.map(sanitize_audit_text);
        self
    }

    pub fn with_source(mut self, source: &str) -> Self {
        self.source = sanitize_audit_text(source);
        self
    }

    pub fn with_correlation_id(mut self, correlation_id: Option<&str>) -> Self {
        self.correlation_id = correlation_id
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(sanitize_audit_text);
        self
    }
}

pub async fn write_search_audit(db: &PgPool, event: SearchAuditEvent) -> Result<(), sqlx::Error> {
    sqlx::query(INSERT_SEARCH_AUDIT_SQL)
        .bind(Uuid::new_v4())
        .bind(event.user_id)
        .bind(event.company_name)
        .bind(event.route)
        .bind(event.operation)
        .bind(event.result_type)
        .bind(event.record_id)
        .bind(event.source)
        .bind(event.success)
        .bind(event.correlation_id)
        .bind(event.query)
        .bind(event.scope)
        .bind(event.filters.to_string())
        .bind(event.result_count)
        .bind(event.duration_ms)
        .execute(db)
        .await
        .map(|_| ())
}

pub fn correlation_id_from_headers(headers: &axum::http::HeaderMap) -> Option<String> {
    headers
        .get("x-correlation-id")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(sanitize_audit_text)
}

pub fn correlation_id_for_request(headers: &axum::http::HeaderMap) -> String {
    correlation_id_from_headers(headers).unwrap_or_else(|| Uuid::new_v4().to_string())
}

pub fn audit_filters(pairs: &[(&str, Option<&str>)]) -> Value {
    let mut filters = serde_json::Map::new();

    for (key, value) in pairs {
        if key.eq_ignore_ascii_case("q") || key.eq_ignore_ascii_case("scope") {
            continue;
        }

        if let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) {
            let value = if is_sensitive_text(key) {
                REDACTED.to_string()
            } else {
                sanitize_audit_text(value)
            };
            filters.insert((*key).to_string(), Value::String(value));
        }
    }

    Value::Object(filters)
}

fn sanitize_audit_value(value: Value) -> Value {
    match value {
        Value::String(value) => Value::String(sanitize_audit_text(&value)),
        Value::Array(values) => {
            Value::Array(values.into_iter().map(sanitize_audit_value).collect())
        }
        Value::Object(values) => Value::Object(
            values
                .into_iter()
                .map(|(key, value)| {
                    if is_sensitive_text(&key) {
                        if is_presence_only_audit_value(&value) {
                            (key, sanitize_audit_value(value))
                        } else {
                            (key, Value::String(REDACTED.to_string()))
                        }
                    } else {
                        (key, sanitize_audit_value(value))
                    }
                })
                .collect(),
        ),
        value => value,
    }
}

fn is_presence_only_audit_value(value: &Value) -> bool {
    match value {
        Value::Null | Value::Bool(_) => true,
        Value::String(value) => {
            value == "present" || value.ends_with("_redacted") || value == REDACTED
        }
        Value::Object(values) => values.iter().all(|(key, value)| {
            matches!(key.as_str(), "before" | "after") && is_presence_only_audit_value(value)
        }),
        _ => false,
    }
}

fn sanitize_audit_text(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    if trimmed == REDACTED || trimmed.ends_with("_redacted") {
        return trimmed.chars().take(MAX_AUDIT_TEXT_LEN).collect();
    }

    if is_sensitive_text(trimmed) {
        return REDACTED.to_string();
    }

    trimmed.chars().take(MAX_AUDIT_TEXT_LEN).collect()
}

fn is_sensitive_text(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    if value == "validation_token" {
        return false;
    }

    [
        "password",
        "passwd",
        "credential",
        "secret",
        "token",
        "session",
        "cookie",
        "authorization",
        "bearer ",
        "api_key",
        "apikey",
    ]
    .into_iter()
    .any(|needle| value.contains(needle))
}

fn clamp_i32(value: u128) -> i32 {
    value.min(i32::MAX as u128) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitized_query_redacts_credentials_and_session_material() {
        assert_eq!(
            sanitize_audit_text("password=super-secret sabertms_session=abc123"),
            "[redacted]"
        );
        assert_eq!(sanitize_audit_text("SBR-2042"), "SBR-2042");
    }

    #[test]
    fn audit_filters_exclude_query_scope_and_redact_sensitive_values() {
        let filters = audit_filters(&[
            ("q", Some("SBR")),
            ("scope", Some("loads")),
            ("status", Some("entered")),
            ("token", Some("abc")),
            ("limit", Some("50")),
        ]);

        assert_eq!(filters["status"], "entered");
        assert_eq!(filters["limit"], "50");
        assert_eq!(filters["token"], REDACTED);
        assert!(filters.get("q").is_none());
        assert!(filters.get("scope").is_none());
    }

    #[test]
    fn rejected_audit_events_never_record_result_rows() {
        let event = SearchAuditEvent::rejected(
            None,
            Some("password=abc"),
            "loads",
            serde_json::json!({"status":"entered"}),
            12,
        );

        assert_eq!(event.result_count, 0);
        assert_eq!(event.query, REDACTED);
        assert_eq!(event.duration_ms, 12);
    }

    #[test]
    fn audit_writer_inserts_result_count_and_duration() {
        let sql = INSERT_SEARCH_AUDIT_SQL.to_ascii_lowercase();

        assert!(sql.contains("insert into search_audit_log"));
        assert!(sql.contains("company_name"));
        assert!(sql.contains("operation"));
        assert!(sql.contains("correlation_id"));
        assert!(sql.contains("result_count"));
        assert!(sql.contains("duration_ms"));
    }

    #[test]
    fn audit_events_preserve_sanitized_company_scope() {
        let event = SearchAuditEvent::new(None, Some("SBR"), "loads", Value::Null, 1, 2)
            .for_company(Some(" Saber Logistics "));

        assert_eq!(event.company_name.as_deref(), Some("Saber Logistics"));
    }

    #[test]
    fn standardized_audit_event_captures_route_record_source_success_and_correlation() {
        let event = SearchAuditEvent::new(None, Some("SBR"), "loads", Value::Null, 1, 2)
            .with_route("GET /api/search")
            .with_operation("search")
            .with_record(Some("load"), Some("SBR-1"))
            .with_source("saber_tms")
            .with_correlation_id(Some(" req-123 "));

        assert_eq!(event.route, "GET /api/search");
        assert_eq!(event.operation, "search");
        assert_eq!(event.result_type.as_deref(), Some("load"));
        assert_eq!(event.record_id.as_deref(), Some("SBR-1"));
        assert_eq!(event.source, "saber_tms");
        assert!(event.success);
        assert_eq!(event.correlation_id.as_deref(), Some("req-123"));
    }
}
