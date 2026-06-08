use serde_json::{json, Value};

pub struct SettingsDomain;

pub const ADMIN_SETTINGS_READ: &str = "admin.settings.read";
pub const ADMIN_SETTINGS_WRITE: &str = "admin.settings.write";

pub const ADMIN_SETTINGS_SECTIONS: &[&str] = &[
    "company_profile",
    "business_rules",
    "numbering",
    "timezones",
    "document_defaults",
    "notification_preferences",
    "feature_flags",
];

#[derive(Clone, Debug)]
pub struct AdminSettingsPatch {
    pub section: String,
    pub values: Value,
    pub reason: Option<String>,
}

#[derive(Clone, Debug)]
pub struct AdminSettingsAuditEvent {
    pub section: String,
    pub changed_fields: Vec<String>,
    pub before: Value,
    pub after: Value,
}

pub fn admin_settings_contract() -> String {
    [
        "Browser route: /settings",
        "Route function: admin_settings_routes",
        "GET /api/admin/settings",
        "PATCH /api/admin/settings",
        "GET /api/admin/settings/audit",
        "GET /api/admin/settings/company-profile",
        "GET /api/admin/settings/business-rules",
        "GET /api/admin/settings/numbering",
        "GET /api/admin/settings/timezones",
        "GET /api/admin/settings/document-defaults",
        "GET /api/admin/settings/notification-preferences",
        "GET /api/admin/settings/feature-flags",
        ADMIN_SETTINGS_READ,
        ADMIN_SETTINGS_WRITE,
        "admin.v1",
        "idempotency-key",
        "admin_settings_risky_change_reason_required",
        "admin_settings_invalid_timezone",
        "admin_settings_unsupported_section",
    ]
    .join("\n")
}

pub fn default_admin_settings() -> Value {
    json!({
        "company_profile": {
            "legal_name": "",
            "display_name": "",
            "timezone": "America/New_York",
            "support_email": ""
        },
        "business_rules": {
            "dispatch_hold_requires_reason": true,
            "credit_hold_blocks_new_loads": true,
            "require_carrier_compliance_before_assignment": true
        },
        "numbering": {
            "load_prefix": "LD",
            "invoice_prefix": "INV",
            "next_load_number": 1,
            "next_invoice_number": 1
        },
        "timezones": {
            "default_timezone": "America/New_York",
            "display_timezone": "company"
        },
        "document_defaults": {
            "rate_confirmation_template": "",
            "invoice_template": "",
            "default_page_size": "letter"
        },
        "notification_preferences": {
            "reply_to_email": "",
            "assignment_notifications": true,
            "compliance_alerts": true
        },
        "feature_flags": {
            "enable_fuel_workspace": true,
            "enable_ifta_workspace": true,
            "enable_admin_audit": true
        }
    })
}

pub fn validate_admin_settings_patch(patch: &AdminSettingsPatch) -> Vec<String> {
    let mut errors = Vec::new();
    let section = patch.section.trim();
    if !ADMIN_SETTINGS_SECTIONS.contains(&section) {
        errors.push("admin_settings_unsupported_section".to_string());
        return errors;
    }

    let Some(values) = patch.values.as_object() else {
        errors.push("admin_settings_values_required".to_string());
        return errors;
    };

    for key in values.keys() {
        if !supported_fields(section).contains(&key.as_str()) {
            errors.push("unsupported_admin_settings_field".to_string());
        }
    }

    if section == "timezones" {
        for key in ["default_timezone", "display_timezone"] {
            if let Some(value) = values.get(key).and_then(Value::as_str) {
                if key == "default_timezone" && !valid_timezone(value) {
                    errors.push("admin_settings_invalid_timezone".to_string());
                }
                if key == "display_timezone" && !["company", "terminal", "user"].contains(&value) {
                    errors.push("admin_settings_invalid_timezone".to_string());
                }
            }
        }
    }

    if section == "numbering" {
        for key in ["next_load_number", "next_invoice_number"] {
            if values
                .get(key)
                .and_then(Value::as_i64)
                .filter(|value| *value > 0)
                .is_none()
                && values.contains_key(key)
            {
                errors.push("admin_settings_invalid_numbering".to_string());
            }
        }
    }

    if risky_section(section)
        && patch
            .reason
            .as_deref()
            .map(str::trim)
            .is_none_or(str::is_empty)
    {
        errors.push("admin_settings_risky_change_reason_required".to_string());
    }
    errors.sort();
    errors.dedup();
    errors
}

pub fn merge_admin_settings_section(current: &Value, section: &str, patch_values: &Value) -> Value {
    let mut next = current.clone();
    if next.get(section).is_none() {
        next[section] = default_admin_settings()[section].clone();
    }
    if let (Some(target), Some(values)) = (
        next.get_mut(section).and_then(Value::as_object_mut),
        patch_values.as_object(),
    ) {
        for (key, value) in values {
            target.insert(key.clone(), value.clone());
        }
    }
    next
}

pub fn changed_admin_settings_fields(before: &Value, after: &Value, section: &str) -> Vec<String> {
    let mut changed = Vec::new();
    let before = before.get(section).and_then(Value::as_object);
    let after = after.get(section).and_then(Value::as_object);
    if let Some(after) = after {
        for (key, value) in after {
            if before.and_then(|before| before.get(key)) != Some(value) {
                changed.push(key.clone());
            }
        }
    }
    changed.sort();
    changed
}

pub fn redact_admin_settings_audit_event(event: &AdminSettingsAuditEvent) -> Value {
    json!({
        "section": event.section,
        "changed_fields": event.changed_fields,
        "before": redact_settings_value(&event.before),
        "after": redact_settings_value(&event.after),
        "redaction_state": "admin_settings_safe"
    })
}

pub fn redact_settings_value(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, value)| {
                    if sensitive_settings_field(key) {
                        (key.clone(), Value::String("[redacted]".to_string()))
                    } else {
                        (key.clone(), redact_settings_value(value))
                    }
                })
                .collect(),
        ),
        Value::Array(values) => Value::Array(values.iter().map(redact_settings_value).collect()),
        _ => value.clone(),
    }
}

fn supported_fields(section: &str) -> &'static [&'static str] {
    match section {
        "company_profile" => &["legal_name", "display_name", "timezone", "support_email"],
        "business_rules" => &[
            "dispatch_hold_requires_reason",
            "credit_hold_blocks_new_loads",
            "require_carrier_compliance_before_assignment",
        ],
        "numbering" => &[
            "load_prefix",
            "invoice_prefix",
            "next_load_number",
            "next_invoice_number",
        ],
        "timezones" => &["default_timezone", "display_timezone"],
        "document_defaults" => &[
            "rate_confirmation_template",
            "invoice_template",
            "default_page_size",
        ],
        "notification_preferences" => &[
            "reply_to_email",
            "assignment_notifications",
            "compliance_alerts",
            "webhook_secret",
        ],
        "feature_flags" => &[
            "enable_fuel_workspace",
            "enable_ifta_workspace",
            "enable_admin_audit",
        ],
        _ => &[],
    }
}

fn risky_section(section: &str) -> bool {
    matches!(section, "business_rules" | "numbering" | "feature_flags")
}

fn valid_timezone(value: &str) -> bool {
    matches!(
        value,
        "America/New_York" | "America/Chicago" | "America/Denver" | "America/Los_Angeles" | "UTC"
    )
}

fn sensitive_settings_field(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    key.contains("secret")
        || key.contains("token")
        || key.contains("password")
        || key.contains("credential")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn admin_settings_contract_lists_routes_permissions_and_audit_guards() {
        let contract = admin_settings_contract();
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "/settings",
            "GET /api/admin/settings",
            "PATCH /api/admin/settings",
            "GET /api/admin/settings/audit",
            "GET /api/admin/settings/company-profile",
            "GET /api/admin/settings/business-rules",
            "GET /api/admin/settings/numbering",
            "GET /api/admin/settings/timezones",
            "GET /api/admin/settings/document-defaults",
            "GET /api/admin/settings/notification-preferences",
            "GET /api/admin/settings/feature-flags",
            "admin.settings.read",
            "admin.settings.write",
            "admin.v1",
            "idempotency-key",
            "admin_settings_risky_change_reason_required",
            "admin_settings_invalid_timezone",
        ] {
            assert!(
                contract.contains(required),
                "missing settings contract {required}"
            );
            assert!(
                docs.contains(required),
                "missing settings route docs {required}"
            );
        }
    }

    #[test]
    fn admin_settings_validation_rejects_unsupported_fields_and_risky_reason_gaps() {
        let patch = AdminSettingsPatch {
            section: "business_rules".to_string(),
            values: json!({
                "dispatch_hold_requires_reason": true,
                "unsupported_control": true
            }),
            reason: None,
        };

        let errors = validate_admin_settings_patch(&patch);
        assert!(errors.contains(&"unsupported_admin_settings_field".to_string()));
        assert!(errors.contains(&"admin_settings_risky_change_reason_required".to_string()));
    }

    #[test]
    fn admin_settings_audit_redacts_sensitive_before_after_values() {
        let event = AdminSettingsAuditEvent {
            section: "notification_preferences".to_string(),
            changed_fields: vec!["reply_to_email".to_string(), "webhook_secret".to_string()],
            before: json!({
                "reply_to_email": "ops@saber.test",
                "webhook_secret": "secret-before"
            }),
            after: json!({
                "reply_to_email": "dispatch@saber.test",
                "webhook_secret": "secret-after"
            }),
        };

        let redacted = redact_admin_settings_audit_event(&event);
        assert_eq!(redacted["before"]["reply_to_email"], "ops@saber.test");
        assert_eq!(redacted["after"]["reply_to_email"], "dispatch@saber.test");
        assert_eq!(redacted["before"]["webhook_secret"], "[redacted]");
        assert_eq!(redacted["after"]["webhook_secret"], "[redacted]");
    }
}
