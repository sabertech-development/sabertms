use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

const REDACTED: &str = "[redacted]";
const MAX_AUDIT_TEXT_LEN: usize = 256;

pub(crate) const INSERT_SEARCH_AUDIT_SQL: &str = r#"
insert into search_audit_log (id, user_id, query, scope, filters, result_count, duration_ms)
values ($1, $2, $3, $4, $5::jsonb, $6, $7)
"#;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchAuditEvent {
    pub user_id: Option<Uuid>,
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
        Self::new(user_id, query, scope, filters, 0, duration_ms)
    }
}

pub async fn write_search_audit(db: &PgPool, event: SearchAuditEvent) -> Result<(), sqlx::Error> {
    sqlx::query(INSERT_SEARCH_AUDIT_SQL)
        .bind(Uuid::new_v4())
        .bind(event.user_id)
        .bind(event.query)
        .bind(event.scope)
        .bind(event.filters.to_string())
        .bind(event.result_count)
        .bind(event.duration_ms)
        .execute(db)
        .await
        .map(|_| ())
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
                        (key, Value::String(REDACTED.to_string()))
                    } else {
                        (key, sanitize_audit_value(value))
                    }
                })
                .collect(),
        ),
        value => value,
    }
}

fn sanitize_audit_text(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    if is_sensitive_text(trimmed) {
        return REDACTED.to_string();
    }

    trimmed.chars().take(MAX_AUDIT_TEXT_LEN).collect()
}

fn is_sensitive_text(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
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
        assert!(sql.contains("result_count"));
        assert!(sql.contains("duration_ms"));
    }
}
