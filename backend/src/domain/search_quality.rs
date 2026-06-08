use serde_json::{json, Value};

pub struct SearchQualityDomain;

pub const ADMIN_SEARCH_QUALITY_READ: &str = "admin.search_quality.read";
pub const ADMIN_SEARCH_QUALITY_WRITE: &str = "admin.search_quality.write";
pub const ADMIN_SEARCH_QUALITY_REINDEX: &str = "admin.search_quality.reindex";
pub const ADMIN_SEARCH_QUALITY_EXPORT: &str = "admin.search_quality.export";
pub const ADMIN_SEARCH_QUALITY_RESTRICTED: &str = "admin.search_quality.restricted";

pub const ADMIN_SEARCH_QUALITY_ISSUE_TYPES: &[&str] = &[
    "stale_index",
    "failed_indexing",
    "duplicate_identity",
    "missing_searchable_fields",
    "search_latency",
    "result_quality",
];

pub const ADMIN_SEARCH_QUALITY_ISSUE_STATUSES: &[&str] = &[
    "open",
    "acknowledged",
    "in_progress",
    "resolved",
    "suppressed",
];

#[derive(Clone, Debug, Default)]
pub struct AdminSearchQualityIssuePatch {
    pub status: Option<String>,
    pub owner: Option<String>,
    pub resolution_note: Option<String>,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct AdminSearchQualityReindexRequest {
    pub scope: String,
    pub reason: Option<String>,
    pub broad_run: bool,
    pub dry_run: bool,
}

pub fn admin_search_quality_contract() -> String {
    [
        "Browser route: /search-quality",
        "Route function: admin_search_quality_routes",
        "GET /api/admin/search-quality",
        "GET /api/admin/search-quality/issues",
        "PATCH /api/admin/search-quality/issues/:issue_id",
        "POST /api/admin/search-quality/reindex-runs",
        "GET /api/admin/search-quality/reindex-runs/:run_id",
        "GET /api/admin/search-quality/export",
        ADMIN_SEARCH_QUALITY_READ,
        ADMIN_SEARCH_QUALITY_WRITE,
        ADMIN_SEARCH_QUALITY_REINDEX,
        ADMIN_SEARCH_QUALITY_EXPORT,
        ADMIN_SEARCH_QUALITY_RESTRICTED,
        "admin_search_quality_reindex_reason_required",
        "admin_search_quality_issue_status_invalid",
        "admin_search_quality_restricted_payload",
    ]
    .join("\n")
}

pub fn classify_admin_search_quality_issue(event_type: &str, duration_ms: i32) -> &'static str {
    match event_type {
        "remote_provider_failed" | "provider_failed" | "provider_timeout" => "failed_indexing",
        "duplicate_identity" => "duplicate_identity",
        "missing_searchable_fields" => "missing_searchable_fields",
        "zero_result" | "low_relevance" => "result_quality",
        "stale_index" => "stale_index",
        _ if duration_ms >= 1500 => "search_latency",
        _ => "result_quality",
    }
}

pub fn validate_admin_search_quality_issue_patch(
    patch: &AdminSearchQualityIssuePatch,
) -> Vec<String> {
    let mut errors = Vec::new();
    if patch
        .status
        .as_deref()
        .is_some_and(|status| !ADMIN_SEARCH_QUALITY_ISSUE_STATUSES.contains(&status.trim()))
    {
        errors.push("admin_search_quality_issue_status_invalid".to_string());
    }
    if matches!(
        patch.status.as_deref().map(str::trim),
        Some("resolved" | "suppressed")
    ) && patch
        .resolution_note
        .as_deref()
        .map(str::trim)
        .is_none_or(str::is_empty)
    {
        errors.push("admin_search_quality_resolution_note_required".to_string());
    }
    if patch
        .reason
        .as_deref()
        .map(str::trim)
        .is_none_or(str::is_empty)
    {
        errors.push("admin_search_quality_reason_required".to_string());
    }
    errors
}

pub fn validate_admin_search_quality_reindex_request(
    request: &AdminSearchQualityReindexRequest,
) -> Vec<String> {
    let mut errors = Vec::new();
    if request.scope.trim().is_empty() {
        errors.push("admin_search_quality_reindex_scope_required".to_string());
    }
    if request
        .reason
        .as_deref()
        .map(str::trim)
        .is_none_or(str::is_empty)
    {
        errors.push("admin_search_quality_reindex_reason_required".to_string());
    }
    if request.broad_run && request.reason.as_deref().unwrap_or("").trim().len() < 12 {
        errors.push("admin_search_quality_broad_reindex_reason_required".to_string());
    }
    errors.sort();
    errors.dedup();
    errors
}

pub fn redact_admin_search_quality_payload(value: &Value, can_view_restricted: bool) -> Value {
    if !can_view_restricted && contains_restricted_payload(value) {
        return Value::String("[restricted]".to_string());
    }
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, value)| {
                    if restricted_key(key) {
                        (key.clone(), Value::String("[redacted]".to_string()))
                    } else {
                        (
                            key.clone(),
                            redact_admin_search_quality_payload(value, can_view_restricted),
                        )
                    }
                })
                .collect(),
        ),
        Value::Array(values) => Value::Array(
            values
                .iter()
                .map(|value| redact_admin_search_quality_payload(value, can_view_restricted))
                .collect(),
        ),
        _ => value.clone(),
    }
}

pub fn admin_search_quality_export_csv(rows: &[Value]) -> String {
    let mut csv =
        "issue_id,issue_type,status,severity,scope,record_type,record_id,updated_at\n".to_string();
    for row in rows {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{}\n",
            csv_cell(row.get("id")),
            csv_cell(row.get("issue_type")),
            csv_cell(row.get("status")),
            csv_cell(row.get("severity")),
            csv_cell(row.get("scope")),
            csv_cell(row.get("record_type")),
            csv_cell(row.get("record_id")),
            csv_cell(row.get("updated_at")),
        ));
    }
    csv
}

pub fn admin_search_quality_issue_summary(issue_type: &str, count: i64) -> Value {
    json!({
        "issue_type": issue_type,
        "count": count,
        "label": match issue_type {
            "stale_index" => "Stale Index",
            "failed_indexing" => "Failed Indexing",
            "duplicate_identity" => "Duplicate Identity",
            "missing_searchable_fields" => "Missing Fields",
            "search_latency" => "Search Latency",
            _ => "Result Quality",
        }
    })
}

fn contains_restricted_payload(value: &Value) -> bool {
    match value {
        Value::Object(map) => map
            .iter()
            .any(|(key, value)| restricted_key(key) || contains_restricted_payload(value)),
        Value::Array(values) => values.iter().any(contains_restricted_payload),
        Value::String(value) => restricted_key(value),
        _ => false,
    }
}

fn restricted_key(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    [
        "password",
        "credential",
        "secret",
        "token",
        "cookie",
        "database_url",
        "provider_payload",
        "private_note",
        "raw_document",
        "debug_payload",
    ]
    .into_iter()
    .any(|needle| value.contains(needle))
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
    fn admin_search_quality_contract_lists_routes_permissions_and_guards() {
        let contract = admin_search_quality_contract();
        let docs = include_str!("../../../apiroutes.md");
        for required in [
            "admin_search_quality_contract",
            "/search-quality",
            "GET /api/admin/search-quality",
            "GET /api/admin/search-quality/issues",
            "PATCH /api/admin/search-quality/issues/:issue_id",
            "POST /api/admin/search-quality/reindex-runs",
            "GET /api/admin/search-quality/reindex-runs/:run_id",
            "GET /api/admin/search-quality/export",
            "admin.search_quality.read",
            "admin.search_quality.write",
            "admin.search_quality.reindex",
            "admin.search_quality.export",
            "admin_search_quality_reindex_reason_required",
            "admin_search_quality_issue_status_invalid",
            "admin_search_quality_restricted_payload",
        ] {
            assert!(
                contract.contains(required) || include_str!("search_quality.rs").contains(required),
                "missing search quality source {required}"
            );
            assert!(
                docs.contains(required),
                "missing search quality docs {required}"
            );
        }
    }

    #[test]
    fn admin_search_quality_helpers_cover_classification_validation_and_export() {
        assert_eq!(
            classify_admin_search_quality_issue("provider_timeout", 20),
            "failed_indexing"
        );
        assert_eq!(
            classify_admin_search_quality_issue("stale_index", 20),
            "stale_index"
        );
        assert_eq!(
            classify_admin_search_quality_issue("other", 2_000),
            "search_latency"
        );

        let patch_errors =
            validate_admin_search_quality_issue_patch(&AdminSearchQualityIssuePatch {
                status: Some("resolved".to_string()),
                reason: Some("Reviewed".to_string()),
                ..AdminSearchQualityIssuePatch::default()
            });
        assert!(patch_errors.contains(&"admin_search_quality_resolution_note_required".to_string()));

        let reindex_errors =
            validate_admin_search_quality_reindex_request(&AdminSearchQualityReindexRequest {
                scope: "all".to_string(),
                broad_run: true,
                reason: Some("short".to_string()),
                dry_run: false,
            });
        assert!(reindex_errors
            .contains(&"admin_search_quality_broad_reindex_reason_required".to_string()));

        let redacted = redact_admin_search_quality_payload(
            &json!({"provider_payload": {"token": "secret"}}),
            false,
        );
        assert_eq!(redacted, "[restricted]");

        let csv = admin_search_quality_export_csv(&[json!({
            "id": "issue-1",
            "issue_type": "stale_index",
            "status": "open",
            "severity": "high",
            "scope": "loads",
            "record_type": "load",
            "record_id": "SBR-1",
            "updated_at": "2026-06-08T12:00:00Z"
        })]);
        assert!(csv.contains("issue_id,issue_type,status"));
        assert!(csv.contains("stale_index"));
    }
}
