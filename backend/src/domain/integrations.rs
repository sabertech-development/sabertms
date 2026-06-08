use serde_json::{json, Value};

pub struct IntegrationDomain;

pub const ADMIN_INTEGRATIONS_READ: &str = "admin.integrations.read";
pub const ADMIN_INTEGRATIONS_WRITE: &str = "admin.integrations.write";
pub const ADMIN_INTEGRATIONS_TEST: &str = "admin.integrations.test";
pub const ADMIN_INTEGRATIONS_ROTATE_SECRET: &str = "admin.integrations.rotate_secret";
pub const ADMIN_INTEGRATIONS_EVENTS: &str = "admin.integrations.events";

pub const ADMIN_INTEGRATION_PROVIDERS: &[&str] = &[
    "stloads",
    "edi",
    "email",
    "document_storage",
    "tracking",
    "accounting",
    "factoring",
];

#[derive(Clone, Debug)]
pub struct AdminIntegrationPatch {
    pub provider: String,
    pub display_name: Option<String>,
    pub enabled: Option<bool>,
    pub health_status: Option<String>,
    pub config: Value,
    pub reason: Option<String>,
}

#[derive(Clone, Debug)]
pub struct AdminIntegrationEvent {
    pub provider: String,
    pub operation: String,
    pub payload: Value,
}

pub fn admin_integrations_contract() -> String {
    [
        "Browser route: /integrations",
        "Route function: admin_integrations_routes",
        "GET /api/admin/integrations",
        "GET /api/admin/integrations/:integration_id",
        "PATCH /api/admin/integrations/:integration_id",
        "POST /api/admin/integrations/:integration_id/test",
        "POST /api/admin/integrations/:integration_id/rotate-secret",
        "GET /api/admin/integrations/:integration_id/events",
        ADMIN_INTEGRATIONS_READ,
        ADMIN_INTEGRATIONS_WRITE,
        ADMIN_INTEGRATIONS_TEST,
        ADMIN_INTEGRATIONS_ROTATE_SECRET,
        ADMIN_INTEGRATIONS_EVENTS,
        "admin.v1",
        "idempotency-key",
        "admin_integration_rotation_reason_required",
        "admin_integration_raw_secret_rejected",
    ]
    .join("\n")
}

pub fn validate_admin_integration_patch(patch: &AdminIntegrationPatch) -> Vec<String> {
    let mut errors = Vec::new();
    if !ADMIN_INTEGRATION_PROVIDERS.contains(&patch.provider.trim()) {
        errors.push("admin_integration_provider_unsupported".to_string());
    }
    if patch
        .display_name
        .as_deref()
        .is_some_and(|value| value.trim().is_empty())
    {
        errors.push("admin_integration_display_name_required".to_string());
    }
    if patch
        .health_status
        .as_deref()
        .is_some_and(|value| !["healthy", "degraded", "offline", "disabled"].contains(&value))
    {
        errors.push("admin_integration_health_status_invalid".to_string());
    }
    if contains_raw_secret(&patch.config) {
        errors.push("admin_integration_raw_secret_rejected".to_string());
    }
    errors.sort();
    errors.dedup();
    errors
}

pub fn validate_rotation_reason(reason: Option<&str>) -> Result<(), &'static str> {
    reason
        .map(str::trim)
        .filter(|value| value.len() >= 8)
        .map(|_| ())
        .ok_or("admin_integration_rotation_reason_required")
}

pub fn redact_integration_value(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, value)| {
                    if sensitive_key(key) {
                        (key.clone(), Value::String("[redacted]".to_string()))
                    } else {
                        (key.clone(), redact_integration_value(value))
                    }
                })
                .collect(),
        ),
        Value::Array(values) => Value::Array(values.iter().map(redact_integration_value).collect()),
        _ => value.clone(),
    }
}

pub fn redact_admin_integration_event(event: &AdminIntegrationEvent) -> Value {
    json!({
        "provider": event.provider,
        "operation": event.operation,
        "payload": redact_integration_value(&event.payload),
        "redaction_state": "admin_integration_safe"
    })
}

fn contains_raw_secret(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.iter().any(|(key, value)| {
            sensitive_key(key)
                && value
                    .as_str()
                    .is_some_and(|secret| !secret.trim().is_empty() && secret != "[redacted]")
                || contains_raw_secret(value)
        }),
        Value::Array(values) => values.iter().any(contains_raw_secret),
        _ => false,
    }
}

fn sensitive_key(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    key.contains("secret")
        || key.contains("token")
        || key.contains("password")
        || key.contains("api_key")
        || key.contains("credential")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_integrations_contract_lists_routes_permissions_and_guards() {
        let contract = admin_integrations_contract();
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "/integrations",
            "GET /api/admin/integrations",
            "GET /api/admin/integrations/:integration_id",
            "PATCH /api/admin/integrations/:integration_id",
            "POST /api/admin/integrations/:integration_id/test",
            "POST /api/admin/integrations/:integration_id/rotate-secret",
            "GET /api/admin/integrations/:integration_id/events",
            "admin.integrations.read",
            "admin.integrations.write",
            "admin.integrations.test",
            "admin.integrations.rotate_secret",
            "admin.integrations.events",
            "admin.v1",
            "idempotency-key",
        ] {
            assert!(
                contract.contains(required),
                "missing integrations contract {required}"
            );
            assert!(
                docs.contains(required),
                "missing integrations docs {required}"
            );
        }
    }

    #[test]
    fn admin_integrations_reject_raw_secret_and_bad_provider() {
        let errors = validate_admin_integration_patch(&AdminIntegrationPatch {
            provider: "demo_crm".to_string(),
            display_name: Some("Demo CRM".to_string()),
            enabled: Some(true),
            health_status: Some("healthy".to_string()),
            config: json!({"api_token": "raw-secret"}),
            reason: Some("Configure provider".to_string()),
        });
        assert!(errors.contains(&"admin_integration_provider_unsupported".to_string()));
        assert!(errors.contains(&"admin_integration_raw_secret_rejected".to_string()));
    }

    #[test]
    fn admin_integration_event_redaction_hides_secret_payloads() {
        let event = AdminIntegrationEvent {
            provider: "stloads".to_string(),
            operation: "admin_integration_secret_rotated".to_string(),
            payload: json!({"endpoint": "https://portal.stloads.com", "client_secret": "secret"}),
        };
        let redacted = redact_admin_integration_event(&event);
        assert_eq!(
            redacted["payload"]["endpoint"],
            "https://portal.stloads.com"
        );
        assert_eq!(redacted["payload"]["client_secret"], "[redacted]");
    }
}
