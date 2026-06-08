use serde_json::{json, Value};

pub struct ComplianceDomain;

pub const ADMIN_COMPLIANCE_READ: &str = "admin.compliance.read";
pub const ADMIN_COMPLIANCE_WRITE: &str = "admin.compliance.write";
pub const ADMIN_COMPLIANCE_EXPORT: &str = "admin.compliance.export";
pub const ADMIN_COMPLIANCE_RESTRICTED: &str = "admin.compliance.restricted";

pub const ADMIN_COMPLIANCE_POLICY_TYPES: &[&str] = &[
    "retention",
    "legal_hold",
    "document_policy",
    "safety_policy",
    "exception_tracking",
];

#[derive(Clone, Debug)]
pub struct AdminCompliancePolicyPatch {
    pub policy_type: String,
    pub retention_days: Option<i64>,
    pub legal_hold_enabled: Option<bool>,
    pub values: Value,
    pub reason: Option<String>,
}

#[derive(Clone, Debug)]
pub struct AdminComplianceEvidence {
    pub evidence_type: String,
    pub payload: Value,
    pub restricted: bool,
}

pub fn admin_compliance_contract() -> String {
    [
        "Browser route: /compliance",
        "Route function: admin_compliance_routes",
        "GET /api/admin/compliance",
        "GET /api/admin/compliance/policies",
        "PATCH /api/admin/compliance/policies/:policy_id",
        "GET /api/admin/compliance/evidence",
        "POST /api/admin/compliance/evidence/export",
        "GET /api/admin/compliance/holds",
        ADMIN_COMPLIANCE_READ,
        ADMIN_COMPLIANCE_WRITE,
        ADMIN_COMPLIANCE_EXPORT,
        ADMIN_COMPLIANCE_RESTRICTED,
        "admin.v1",
        "idempotency-key",
        "admin_compliance_legal_hold_reason_required",
        "admin_compliance_retention_days_invalid",
    ]
    .join("\n")
}

pub fn validate_admin_compliance_policy_patch(patch: &AdminCompliancePolicyPatch) -> Vec<String> {
    let mut errors = Vec::new();
    if !ADMIN_COMPLIANCE_POLICY_TYPES.contains(&patch.policy_type.trim()) {
        errors.push("admin_compliance_policy_type_unsupported".to_string());
    }
    if patch
        .retention_days
        .is_some_and(|days| !(30..=3650).contains(&days))
    {
        errors.push("admin_compliance_retention_days_invalid".to_string());
    }
    if patch.legal_hold_enabled == Some(true)
        && patch
            .reason
            .as_deref()
            .map(str::trim)
            .is_none_or(str::is_empty)
    {
        errors.push("admin_compliance_legal_hold_reason_required".to_string());
    }
    if contains_forbidden_payload(&patch.values) {
        errors.push("admin_compliance_restricted_payload_rejected".to_string());
    }
    errors.sort();
    errors.dedup();
    errors
}

pub fn redact_compliance_evidence(
    evidence: &AdminComplianceEvidence,
    can_view_restricted: bool,
) -> Value {
    json!({
        "evidence_type": evidence.evidence_type,
        "payload": if evidence.restricted && !can_view_restricted {
            Value::String("[restricted]".to_string())
        } else {
            redact_sensitive_value(&evidence.payload)
        },
        "redaction_state": if evidence.restricted && !can_view_restricted {
            "admin_compliance_restricted"
        } else {
            "admin_compliance_safe"
        }
    })
}

pub fn redact_sensitive_value(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, value)| {
                    if sensitive_key(key) {
                        (key.clone(), Value::String("[redacted]".to_string()))
                    } else {
                        (key.clone(), redact_sensitive_value(value))
                    }
                })
                .collect(),
        ),
        Value::Array(values) => Value::Array(values.iter().map(redact_sensitive_value).collect()),
        _ => value.clone(),
    }
}

fn contains_forbidden_payload(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.iter().any(|(key, value)| {
            sensitive_key(key)
                && value
                    .as_str()
                    .is_some_and(|secret| !secret.trim().is_empty() && secret != "[redacted]")
                || contains_forbidden_payload(value)
        }),
        Value::Array(values) => values.iter().any(contains_forbidden_payload),
        _ => false,
    }
}

fn sensitive_key(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    key.contains("secret")
        || key.contains("token")
        || key.contains("password")
        || key.contains("credential")
        || key.contains("private_note")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_compliance_contract_lists_routes_permissions_and_guards() {
        let contract = admin_compliance_contract();
        let docs = include_str!("../../../apiroutes.md");
        for required in [
            "/compliance",
            "GET /api/admin/compliance",
            "GET /api/admin/compliance/policies",
            "PATCH /api/admin/compliance/policies/:policy_id",
            "GET /api/admin/compliance/evidence",
            "POST /api/admin/compliance/evidence/export",
            "GET /api/admin/compliance/holds",
            "admin.compliance.read",
            "admin.compliance.write",
            "admin.compliance.export",
            "admin.compliance.restricted",
            "admin.v1",
            "idempotency-key",
        ] {
            assert!(
                contract.contains(required),
                "missing compliance contract {required}"
            );
            assert!(
                docs.contains(required),
                "missing compliance docs {required}"
            );
        }
    }

    #[test]
    fn admin_compliance_policy_validation_blocks_bad_retention_and_hold_reason() {
        let errors = validate_admin_compliance_policy_patch(&AdminCompliancePolicyPatch {
            policy_type: "legal_hold".to_string(),
            retention_days: Some(7),
            legal_hold_enabled: Some(true),
            values: json!({}),
            reason: None,
        });
        assert!(errors.contains(&"admin_compliance_retention_days_invalid".to_string()));
        assert!(errors.contains(&"admin_compliance_legal_hold_reason_required".to_string()));
    }

    #[test]
    fn admin_compliance_evidence_redacts_restricted_payloads() {
        let evidence = AdminComplianceEvidence {
            evidence_type: "legal_hold".to_string(),
            payload: json!({"case_id": "LH-1", "private_note": "privileged"}),
            restricted: true,
        };
        let redacted = redact_compliance_evidence(&evidence, false);
        assert_eq!(redacted["payload"], "[restricted]");
        assert_eq!(redacted["redaction_state"], "admin_compliance_restricted");

        let allowed = redact_compliance_evidence(&evidence, true);
        assert_eq!(allowed["payload"]["case_id"], "LH-1");
        assert_eq!(allowed["payload"]["private_note"], "[redacted]");
    }
}
