use serde_json::{json, Value};

pub struct SettingsDomain;

pub const ADMIN_SETTINGS_READ: &str = "admin.settings.read";
pub const ADMIN_SETTINGS_WRITE: &str = "admin.settings.write";

pub const ADMIN_SETTINGS_SECTIONS: &[&str] = &[
    "company_profile",
    "operating_defaults",
    "business_rules",
    "numbering",
    "timezones",
    "document_defaults",
    "notification_preferences",
    "compliance_defaults",
    "finance_defaults",
    "security_access_defaults",
    "integration_defaults",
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
        "GET /api/admin/settings/categories",
        "GET /api/admin/settings/categories/:category",
        "PATCH /api/admin/settings/categories/:category",
        "POST /api/admin/settings/categories/:category/validate",
        "POST /api/admin/settings/categories/:category/rollback",
        "POST /api/admin/settings/drafts",
        "PATCH /api/admin/settings/drafts/:draft_id",
        "DELETE /api/admin/settings/drafts/:draft_id",
        "POST /api/admin/settings/drafts/:draft_id/validate",
        "POST /api/admin/settings/drafts/:draft_id/submit",
        "PATCH /api/admin/settings/drafts/:draft_id/reason",
        "POST /api/admin/settings/drafts/:draft_id/impact-preview",
        "POST /api/admin/settings/drafts/:draft_id/schedule",
        "POST /api/admin/settings/changes/:change_id/apply",
        "POST /api/admin/settings/changes/:change_id/refresh-conflicts",
        "POST /api/admin/settings/changes/:change_id/approve",
        "POST /api/admin/settings/changes/:change_id/reject",
        "GET /api/admin/settings/changes/:change_id/impact",
        "POST /api/admin/settings/changes/:change_id/rollback",
        "GET /api/admin/settings/changes/:change_id/audit",
        "GET /api/admin/settings/approval-policy",
        "PATCH /api/admin/settings/approval-policy",
        "GET /api/admin/settings/reason-requirements",
        "GET /api/admin/settings/conflicts",
        "PATCH /api/admin/settings/conflicts/:conflict_id",
        "POST /api/admin/settings/conflicts/:conflict_id/resolve",
        "GET /api/admin/settings/rollback-preview",
        "GET /api/admin/settings/scheduled-changes",
        "POST /api/admin/settings/scheduled-changes/:scheduled_change_id/cancel",
        "POST /api/admin/settings/bulk-drafts",
        "POST /api/admin/settings/bulk-drafts/:bulk_draft_id/validate",
        "POST /api/admin/settings/bulk-drafts/:bulk_draft_id/submit",
        "GET /api/admin/settings/permissions",
        "POST /api/admin/settings/secrets/:secret_key/replace",
        "POST /api/admin/settings/secrets/:secret_key/rotate",
        "POST /api/admin/settings/secrets/:secret_key/revoke",
        "GET /api/admin/settings/environment",
        "POST /api/admin/settings/environment/validate-change",
        "GET /api/admin/settings/integrations",
        "PATCH /api/admin/settings/integrations/:integration_id",
        "POST /api/admin/settings/integrations/:integration_id/test",
        "POST /api/admin/settings/integrations/:integration_id/pause",
        "POST /api/admin/settings/integrations/:integration_id/resume",
        "PATCH /api/admin/settings/feature-flags/:feature_key",
        "POST /api/admin/settings/feature-flags/:feature_key/rollback",
        "POST /api/admin/settings/feature-flags/:feature_key/kill-switch",
        "PATCH /api/admin/settings/numbering/:sequence_key",
        "POST /api/admin/settings/numbering/:sequence_key/preview",
        "POST /api/admin/settings/numbering/:sequence_key/reserve",
        "PATCH /api/admin/settings/document-defaults",
        "POST /api/admin/settings/document-defaults/validate",
        "PATCH /api/admin/settings/notification-preferences",
        "POST /api/admin/settings/notification-preferences/validate",
        "GET /api/admin/settings/compliance",
        "PATCH /api/admin/settings/compliance",
        "POST /api/admin/settings/compliance/validate",
        "GET /api/admin/settings/finance",
        "PATCH /api/admin/settings/finance",
        "POST /api/admin/settings/finance/validate",
        "GET /api/admin/settings/security",
        "PATCH /api/admin/settings/security",
        "POST /api/admin/settings/security/validate",
        "POST /api/admin/settings/security/revoke-sessions",
        "GET /api/admin/settings/company-profile",
        "GET /api/admin/settings/operating-defaults",
        "GET /api/admin/settings/business-rules",
        "GET /api/admin/settings/numbering",
        "GET /api/admin/settings/timezones",
        "GET /api/admin/settings/document-defaults",
        "GET /api/admin/settings/notification-preferences",
        "GET /api/admin/settings/compliance-defaults",
        "GET /api/admin/settings/finance-defaults",
        "GET /api/admin/settings/security-access-defaults",
        "GET /api/admin/settings/integration-defaults",
        "GET /api/admin/settings/feature-flags",
        ADMIN_SETTINGS_READ,
        ADMIN_SETTINGS_WRITE,
        "admin.v1",
        "idempotency-key",
        "admin_settings_risky_change_reason_required",
        "admin_settings_invalid_timezone",
        "admin_settings_invalid_company_profile",
        "admin_settings_invalid_operating_defaults",
        "admin_settings_invalid_business_rule",
        "admin_settings_invalid_calendar_policy",
        "admin_settings_invalid_document_defaults",
        "admin_settings_invalid_notification_preferences",
        "admin_settings_invalid_compliance_defaults",
        "admin_settings_invalid_finance_defaults",
        "admin_settings_security_write_unsupported",
        "admin_settings_invalid_integration_defaults",
        "admin_settings_invalid_feature_defaults",
        "admin_settings_expected_version_required",
        "admin_settings_version_conflict",
        "admin_settings_unsupported_section",
    ]
    .join("\n")
}

pub fn default_admin_settings() -> Value {
    json!({
        "company_profile": {
            "legal_name": "",
            "display_name": "",
            "dba_name": "",
            "mc_number": "",
            "dot_number": "",
            "tax_id_redaction_state": "restricted",
            "main_address": {},
            "billing_address": {},
            "operations_email": "",
            "support_email": "",
            "remittance_email": "",
            "main_phone": "",
            "website": "",
            "logo_branding_ref": "",
            "default_company_timezone": "America/New_York",
            "timezone": "America/New_York"
        },
        "business_rules": {
            "require_customer_before_load_creation": true,
            "require_pickup_dropoff_before_rate_selection": true,
            "dispatch_hold_requires_reason": true,
            "credit_hold_blocks_new_loads": true,
            "require_carrier_compliance_before_assignment": true,
            "require_documents_before_load_close": true,
            "prevent_duplicate_load_numbers": true,
            "manual_override_policy": "manager_approval",
            "required_references": ["po", "bol", "pickup_number", "delivery_number"],
            "cancellation_reason_policy": "required",
            "late_pickup_delivery_escalation_rules": {
                "pickup_minutes": 30,
                "delivery_minutes": 30,
                "notify_role": "operations_manager"
            },
            "downstream_route_impact": ["loads", "dispatch", "rates", "documents", "closeout"]
        },
        "operating_defaults": {
            "default_mode": "truckload",
            "default_equipment_type": "dry_van",
            "default_service_level": "standard",
            "default_currency": "USD",
            "default_distance_unit": "mi",
            "default_weight_unit": "lb",
            "default_temperature_unit": "f",
            "default_load_priority": "normal",
            "default_tender_expiration_minutes": 120,
            "default_appointment_tolerance_minutes": 30,
            "detention_free_time_policy_ref": "",
            "accessorial_policy_ref": ""
        },
        "numbering": {
            "load_prefix": "LD",
            "invoice_prefix": "INV",
            "carrier_payment_prefix": "CP",
            "next_load_number": 1,
            "next_invoice_number": 1,
            "next_carrier_payment_number": 1,
            "customer_reference_format": "free_text",
            "document_packet_naming_rule": "load_number",
            "external_identifier_policy": "allow_unique",
            "manual_number_permission_policy": "admin_only",
            "duplicate_stale_number_handling": "block_and_refresh"
        },
        "timezones": {
            "default_timezone": "America/New_York",
            "display_timezone": "company",
            "appointment_timezone_policy": "location",
            "date_format": "YYYY-MM-DD",
            "time_format": "24h",
            "cutoff_times": {
                "dispatch_minutes": 1020,
                "billing_minutes": 1080
            },
            "weekend_calendar": ["saturday", "sunday"],
            "holiday_calendar": [],
            "scheduled_action_timestamp_policy": "company_timezone"
        },
        "document_defaults": {
            "rate_confirmation_template": "",
            "invoice_template": "",
            "bol_template": "",
            "carrier_packet_template": "",
            "customer_packet_template": "",
            "default_page_size": "letter",
            "signature_requirements": "shipper_and_carrier",
            "required_document_checklist_by_load_type": {},
            "auto_generate_packet_policy": "manual",
            "document_retention_class": "standard",
            "restricted_document_visibility_defaults": "redacted"
        },
        "notification_preferences": {
            "reply_to_email": "",
            "assignment_notifications": true,
            "compliance_alerts": true,
            "customer_status_updates": true,
            "late_pickup_delivery_alerts": true,
            "missing_document_alerts": true,
            "invoice_payment_alerts": true,
            "audit_export_alerts": true,
            "security_admin_alerts": true,
            "suppression_windows": {},
            "escalation_owner_defaults": {},
            "digest_frequency": "daily"
        },
        "compliance_defaults": {
            "require_compliant_carrier_before_tender": true,
            "insurance_expiration_warning_days": 30,
            "authority_status_warning_rules": "warn_on_inactive",
            "document_retention_defaults": "standard",
            "legal_hold_default_behavior": "block_purge",
            "purge_blocked_by_default": true,
            "restricted_commodity_policy": "review_required",
            "hazmat_policy": "restricted",
            "audit_retention_policy_ref": "",
            "evidence_retention_class": "compliance"
        },
        "finance_defaults": {
            "default_invoice_terms": "net_30",
            "default_fuel_surcharge_policy_ref": "",
            "default_accessorial_billing_policy": "review_required",
            "margin_visibility_rule": "restricted",
            "cost_visibility_rule": "restricted",
            "credit_hold_policy": "block_new_loads",
            "billing_closeout_requirements": ["documents_complete", "rates_approved"],
            "settlement_payment_approval_defaults": "manager_approval",
            "currency_rounding_policy": "USD:half_up:2",
            "tax_fee_handling_policy_ref": ""
        },
        "security_access_defaults": {
            "session_timeout_policy_ref": "security-admin/session-timeout",
            "mfa_requirement_policy_ref": "security-admin/mfa",
            "password_policy_ref": "security-admin/password",
            "support_access_policy": "restricted",
            "restricted_field_visibility_defaults": "redacted",
            "export_permission_defaults": "explicit_permission",
            "audit_export_permission_defaults": "audit_admin",
            "break_glass_default_state": "disabled",
            "ip_device_policy_ref": "security-admin/ip-device",
            "supported_write_state": "unsupported_security_admin_owned"
        },
        "integration_defaults": {
            "default_provider_routing_policy": "primary_then_fallback",
            "stloads_target_state": "configured",
            "edi_provider_state": "not_configured",
            "email_provider_state": "configured",
            "document_storage_provider_state": "configured",
            "tracking_provider_state": "not_configured",
            "webhook_retry_defaults": {"max_attempts": 3, "backoff_seconds": 60},
            "provider_degraded_mode_behavior": "queue_and_alert",
            "credential_reference_status": "redacted_reference"
        },
        "feature_flags": {
            "enable_fuel_workspace": true,
            "enable_ifta_workspace": true,
            "enable_admin_audit": true,
            "module_availability_state": {},
            "feature_flag_defaults": {},
            "entitlement_display_state": "informational",
            "kill_switch_impact_summary": "manual_review",
            "module_readiness_state": {},
            "module_owner_approval_state": {}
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
        validate_calendar_policy_values(values, &mut errors);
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

    if section == "company_profile" {
        validate_company_profile_values(values, &mut errors);
    }

    if section == "operating_defaults" {
        validate_operating_default_values(values, &mut errors);
    }

    if section == "business_rules" {
        validate_business_rule_values(values, &mut errors);
    }

    if section == "numbering" {
        validate_numbering_values(values, &mut errors);
        for key in [
            "next_load_number",
            "next_invoice_number",
            "next_carrier_payment_number",
        ] {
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

    if section == "document_defaults" {
        validate_document_default_values(values, &mut errors);
    }

    if section == "notification_preferences" {
        validate_notification_preference_values(values, &mut errors);
    }

    if section == "compliance_defaults" {
        validate_compliance_default_values(values, &mut errors);
    }

    if section == "finance_defaults" {
        validate_finance_default_values(values, &mut errors);
    }

    if section == "security_access_defaults" && !values.is_empty() {
        errors.push("admin_settings_security_write_unsupported".to_string());
    }

    if section == "integration_defaults" {
        validate_integration_default_values(values, &mut errors);
    }

    if section == "feature_flags" {
        validate_feature_default_values(values, &mut errors);
    }

    if patch_requires_reason(section, values) && reason_missing(patch.reason.as_deref()) {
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
        "company_profile" => &[
            "legal_name",
            "display_name",
            "dba_name",
            "mc_number",
            "dot_number",
            "tax_id_redaction_state",
            "main_address",
            "billing_address",
            "operations_email",
            "support_email",
            "remittance_email",
            "main_phone",
            "website",
            "logo_branding_ref",
            "default_company_timezone",
            "timezone",
        ],
        "business_rules" => &[
            "require_customer_before_load_creation",
            "require_pickup_dropoff_before_rate_selection",
            "dispatch_hold_requires_reason",
            "credit_hold_blocks_new_loads",
            "require_carrier_compliance_before_assignment",
            "require_documents_before_load_close",
            "prevent_duplicate_load_numbers",
            "manual_override_policy",
            "required_references",
            "cancellation_reason_policy",
            "late_pickup_delivery_escalation_rules",
            "downstream_route_impact",
        ],
        "operating_defaults" => &[
            "default_mode",
            "default_equipment_type",
            "default_service_level",
            "default_currency",
            "default_distance_unit",
            "default_weight_unit",
            "default_temperature_unit",
            "default_load_priority",
            "default_tender_expiration_minutes",
            "default_appointment_tolerance_minutes",
            "detention_free_time_policy_ref",
            "accessorial_policy_ref",
        ],
        "numbering" => &[
            "load_prefix",
            "invoice_prefix",
            "carrier_payment_prefix",
            "next_load_number",
            "next_invoice_number",
            "next_carrier_payment_number",
            "customer_reference_format",
            "document_packet_naming_rule",
            "external_identifier_policy",
            "manual_number_permission_policy",
            "duplicate_stale_number_handling",
        ],
        "timezones" => &[
            "default_timezone",
            "display_timezone",
            "appointment_timezone_policy",
            "date_format",
            "time_format",
            "cutoff_times",
            "weekend_calendar",
            "holiday_calendar",
            "scheduled_action_timestamp_policy",
        ],
        "document_defaults" => &[
            "rate_confirmation_template",
            "invoice_template",
            "bol_template",
            "carrier_packet_template",
            "customer_packet_template",
            "default_page_size",
            "signature_requirements",
            "required_document_checklist_by_load_type",
            "auto_generate_packet_policy",
            "document_retention_class",
            "restricted_document_visibility_defaults",
        ],
        "notification_preferences" => &[
            "reply_to_email",
            "assignment_notifications",
            "compliance_alerts",
            "customer_status_updates",
            "late_pickup_delivery_alerts",
            "missing_document_alerts",
            "invoice_payment_alerts",
            "audit_export_alerts",
            "security_admin_alerts",
            "suppression_windows",
            "escalation_owner_defaults",
            "digest_frequency",
            "webhook_secret",
        ],
        "compliance_defaults" => &[
            "require_compliant_carrier_before_tender",
            "insurance_expiration_warning_days",
            "authority_status_warning_rules",
            "document_retention_defaults",
            "legal_hold_default_behavior",
            "purge_blocked_by_default",
            "restricted_commodity_policy",
            "hazmat_policy",
            "audit_retention_policy_ref",
            "evidence_retention_class",
        ],
        "finance_defaults" => &[
            "default_invoice_terms",
            "default_fuel_surcharge_policy_ref",
            "default_accessorial_billing_policy",
            "margin_visibility_rule",
            "cost_visibility_rule",
            "credit_hold_policy",
            "billing_closeout_requirements",
            "settlement_payment_approval_defaults",
            "currency_rounding_policy",
            "tax_fee_handling_policy_ref",
        ],
        "security_access_defaults" => &[
            "session_timeout_policy_ref",
            "mfa_requirement_policy_ref",
            "password_policy_ref",
            "support_access_policy",
            "restricted_field_visibility_defaults",
            "export_permission_defaults",
            "audit_export_permission_defaults",
            "break_glass_default_state",
            "ip_device_policy_ref",
            "supported_write_state",
        ],
        "integration_defaults" => &[
            "default_provider_routing_policy",
            "stloads_target_state",
            "edi_provider_state",
            "email_provider_state",
            "document_storage_provider_state",
            "tracking_provider_state",
            "webhook_retry_defaults",
            "provider_degraded_mode_behavior",
            "credential_reference_status",
        ],
        "feature_flags" => &[
            "enable_fuel_workspace",
            "enable_ifta_workspace",
            "enable_admin_audit",
            "module_availability_state",
            "feature_flag_defaults",
            "entitlement_display_state",
            "kill_switch_impact_summary",
            "module_readiness_state",
            "module_owner_approval_state",
        ],
        _ => &[],
    }
}

fn risky_section(section: &str) -> bool {
    matches!(
        section,
        "operating_defaults" | "business_rules" | "numbering" | "feature_flags"
    )
}

fn patch_requires_reason(section: &str, values: &serde_json::Map<String, Value>) -> bool {
    risky_section(section)
        || (section == "company_profile"
            && values.keys().any(|key| {
                matches!(
                    key.as_str(),
                    "legal_name"
                        | "dba_name"
                        | "mc_number"
                        | "dot_number"
                        | "tax_id_redaction_state"
                )
            }))
}

fn reason_missing(reason: Option<&str>) -> bool {
    reason.map(str::trim).is_none_or(str::is_empty)
}

fn validate_company_profile_values(
    values: &serde_json::Map<String, Value>,
    errors: &mut Vec<String>,
) {
    for key in ["legal_name", "display_name", "dba_name"] {
        if values
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|value| value.trim().len() > 160)
        {
            errors.push("admin_settings_invalid_company_profile".to_string());
        }
    }

    for key in ["operations_email", "support_email", "remittance_email"] {
        if values
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|value| !value.trim().is_empty() && !valid_email(value))
        {
            errors.push("admin_settings_invalid_company_profile".to_string());
        }
    }

    if values
        .get("main_phone")
        .and_then(Value::as_str)
        .is_some_and(|value| !value.trim().is_empty() && !valid_phone(value))
    {
        errors.push("admin_settings_invalid_company_profile".to_string());
    }

    if values
        .get("website")
        .and_then(Value::as_str)
        .is_some_and(|value| !value.trim().is_empty() && !valid_url(value))
    {
        errors.push("admin_settings_invalid_company_profile".to_string());
    }

    if values
        .get("mc_number")
        .and_then(Value::as_str)
        .is_some_and(|value| !value.trim().is_empty() && !valid_mc_number(value))
    {
        errors.push("admin_settings_invalid_company_profile".to_string());
    }

    if values
        .get("dot_number")
        .and_then(Value::as_str)
        .is_some_and(|value| !value.trim().is_empty() && !valid_dot_number(value))
    {
        errors.push("admin_settings_invalid_company_profile".to_string());
    }

    for key in ["default_company_timezone", "timezone"] {
        if values
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|value| !valid_timezone(value))
        {
            errors.push("admin_settings_invalid_timezone".to_string());
        }
    }

    if values
        .get("tax_id_redaction_state")
        .and_then(Value::as_str)
        .is_some_and(|value| !["restricted", "redacted", "not_configured"].contains(&value))
    {
        errors.push("admin_settings_invalid_company_profile".to_string());
    }

    for key in ["main_address", "billing_address"] {
        if values.get(key).is_some_and(|value| !valid_address_value(value)) {
            errors.push("admin_settings_invalid_company_profile".to_string());
        }
    }
}

fn validate_operating_default_values(
    values: &serde_json::Map<String, Value>,
    errors: &mut Vec<String>,
) {
    let enum_fields: [(&str, &[&str]); 8] = [
        ("default_mode", &["truckload", "ltl", "intermodal", "drayage"][..]),
        (
            "default_equipment_type",
            &["dry_van", "reefer", "flatbed", "container"][..],
        ),
        (
            "default_service_level",
            &["standard", "expedited", "team", "guaranteed"][..],
        ),
        ("default_currency", &["USD", "CAD", "MXN"][..]),
        ("default_distance_unit", &["mi", "km"][..]),
        ("default_weight_unit", &["lb", "kg"][..]),
        ("default_temperature_unit", &["f", "c"][..]),
        ("default_load_priority", &["low", "normal", "high", "urgent"][..]),
    ];

    for (key, allowed) in enum_fields {
        if values
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|value| !allowed.contains(&value))
        {
            errors.push("admin_settings_invalid_operating_defaults".to_string());
        }
    }

    for key in [
        "default_tender_expiration_minutes",
        "default_appointment_tolerance_minutes",
    ] {
        if values
            .get(key)
            .and_then(Value::as_i64)
            .is_some_and(|value| !(1..=10080).contains(&value))
        {
            errors.push("admin_settings_invalid_operating_defaults".to_string());
        }
    }

    for key in ["detention_free_time_policy_ref", "accessorial_policy_ref"] {
        if values
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|value| !value.trim().is_empty() && !valid_policy_ref(value))
        {
            errors.push("admin_settings_invalid_operating_defaults".to_string());
        }
    }
}

fn validate_business_rule_values(values: &serde_json::Map<String, Value>, errors: &mut Vec<String>) {
    for key in [
        "require_customer_before_load_creation",
        "require_pickup_dropoff_before_rate_selection",
        "dispatch_hold_requires_reason",
        "credit_hold_blocks_new_loads",
        "require_carrier_compliance_before_assignment",
        "require_documents_before_load_close",
        "prevent_duplicate_load_numbers",
    ] {
        if values.get(key).is_some_and(|value| !value.is_boolean()) {
            errors.push("admin_settings_invalid_business_rule".to_string());
        }
    }

    if values
        .get("manual_override_policy")
        .and_then(Value::as_str)
        .is_some_and(|value| !["disabled", "manager_approval", "admin_reason"].contains(&value))
    {
        errors.push("admin_settings_invalid_business_rule".to_string());
    }

    if values
        .get("cancellation_reason_policy")
        .and_then(Value::as_str)
        .is_some_and(|value| !["optional", "required", "restricted"].contains(&value))
    {
        errors.push("admin_settings_invalid_business_rule".to_string());
    }

    if values
        .get("required_references")
        .is_some_and(|value| !valid_required_references(value))
    {
        errors.push("admin_settings_invalid_business_rule".to_string());
    }

    if values
        .get("late_pickup_delivery_escalation_rules")
        .is_some_and(|value| !valid_late_escalation_rules(value))
    {
        errors.push("admin_settings_invalid_business_rule".to_string());
    }
}

fn validate_numbering_values(values: &serde_json::Map<String, Value>, errors: &mut Vec<String>) {
    for key in ["load_prefix", "invoice_prefix", "carrier_payment_prefix"] {
        if values
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|value| !valid_number_prefix(value))
        {
            errors.push("admin_settings_invalid_numbering".to_string());
        }
    }

    let enum_fields: [(&str, &[&str]); 4] = [
        (
            "customer_reference_format",
            &["free_text", "required_po", "required_customer_reference"][..],
        ),
        (
            "document_packet_naming_rule",
            &["load_number", "customer_load_number", "date_load_number"][..],
        ),
        (
            "external_identifier_policy",
            &["allow_unique", "require_unique", "restricted"][..],
        ),
        (
            "manual_number_permission_policy",
            &["disabled", "admin_only", "numbering_admin"][..],
        ),
    ];
    for (key, allowed) in enum_fields {
        if values
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|value| !allowed.contains(&value))
        {
            errors.push("admin_settings_invalid_numbering".to_string());
        }
    }

    if values
        .get("duplicate_stale_number_handling")
        .and_then(Value::as_str)
        .is_some_and(|value| !["block_and_refresh", "manager_review"].contains(&value))
    {
        errors.push("admin_settings_invalid_numbering".to_string());
    }
}

fn valid_number_prefix(value: &str) -> bool {
    let value = value.trim();
    (1..=12).contains(&value.len())
        && value
            .chars()
            .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '-')
}

fn validate_calendar_policy_values(
    values: &serde_json::Map<String, Value>,
    errors: &mut Vec<String>,
) {
    if values
        .get("appointment_timezone_policy")
        .and_then(Value::as_str)
        .is_some_and(|value| !["company", "location", "terminal", "user"].contains(&value))
    {
        errors.push("admin_settings_invalid_calendar_policy".to_string());
    }
    if values
        .get("date_format")
        .and_then(Value::as_str)
        .is_some_and(|value| !["YYYY-MM-DD", "MM/DD/YYYY", "DD/MM/YYYY"].contains(&value))
    {
        errors.push("admin_settings_invalid_calendar_policy".to_string());
    }
    if values
        .get("time_format")
        .and_then(Value::as_str)
        .is_some_and(|value| !["12h", "24h"].contains(&value))
    {
        errors.push("admin_settings_invalid_calendar_policy".to_string());
    }
    if values
        .get("cutoff_times")
        .is_some_and(|value| !valid_cutoff_times(value))
    {
        errors.push("admin_settings_invalid_calendar_policy".to_string());
    }
    if values
        .get("weekend_calendar")
        .is_some_and(|value| !valid_weekend_calendar(value))
    {
        errors.push("admin_settings_invalid_calendar_policy".to_string());
    }
    if values
        .get("holiday_calendar")
        .is_some_and(|value| !valid_holiday_calendar(value))
    {
        errors.push("admin_settings_invalid_calendar_policy".to_string());
    }
    if values
        .get("scheduled_action_timestamp_policy")
        .and_then(Value::as_str)
        .is_some_and(|value| !["company_timezone", "utc", "source_timezone"].contains(&value))
    {
        errors.push("admin_settings_invalid_calendar_policy".to_string());
    }
}

fn valid_cutoff_times(value: &Value) -> bool {
    let Some(map) = value.as_object() else {
        return false;
    };
    map.values().all(|value| {
        value
            .as_i64()
            .is_some_and(|minutes| (0..=1439).contains(&minutes))
    })
}

fn valid_weekend_calendar(value: &Value) -> bool {
    let Some(values) = value.as_array() else {
        return false;
    };
    values.iter().all(|value| {
        value.as_str().is_some_and(|day| {
            [
                "monday",
                "tuesday",
                "wednesday",
                "thursday",
                "friday",
                "saturday",
                "sunday",
            ]
            .contains(&day)
        })
    })
}

fn valid_holiday_calendar(value: &Value) -> bool {
    let Some(values) = value.as_array() else {
        return false;
    };
    values.iter().all(|value| {
        let Some(row) = value.as_object() else {
            return false;
        };
        row.get("date")
            .and_then(Value::as_str)
            .is_some_and(|date| date.len() == 10)
            && row
                .get("label")
                .and_then(Value::as_str)
                .is_some_and(|label| !label.trim().is_empty() && label.len() <= 80)
    })
}

fn validate_document_default_values(
    values: &serde_json::Map<String, Value>,
    errors: &mut Vec<String>,
) {
    for key in [
        "rate_confirmation_template",
        "invoice_template",
        "bol_template",
        "carrier_packet_template",
        "customer_packet_template",
    ] {
        if values
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|value| !value.trim().is_empty() && !valid_policy_ref(value))
        {
            errors.push("admin_settings_invalid_document_defaults".to_string());
        }
    }
    if values
        .get("default_page_size")
        .and_then(Value::as_str)
        .is_some_and(|value| !["letter", "legal", "a4"].contains(&value))
    {
        errors.push("admin_settings_invalid_document_defaults".to_string());
    }
    if values
        .get("signature_requirements")
        .and_then(Value::as_str)
        .is_some_and(|value| {
            !["none", "shipper", "carrier", "shipper_and_carrier"].contains(&value)
        })
    {
        errors.push("admin_settings_invalid_document_defaults".to_string());
    }
    if values
        .get("auto_generate_packet_policy")
        .and_then(Value::as_str)
        .is_some_and(|value| !["manual", "on_load_create", "on_dispatch"].contains(&value))
    {
        errors.push("admin_settings_invalid_document_defaults".to_string());
    }
    if values
        .get("document_retention_class")
        .and_then(Value::as_str)
        .is_some_and(|value| !["standard", "finance", "compliance", "legal_hold"].contains(&value))
    {
        errors.push("admin_settings_invalid_document_defaults".to_string());
    }
    if values
        .get("restricted_document_visibility_defaults")
        .and_then(Value::as_str)
        .is_some_and(|value| !["redacted", "restricted", "hidden"].contains(&value))
    {
        errors.push("admin_settings_invalid_document_defaults".to_string());
    }
    if values
        .get("required_document_checklist_by_load_type")
        .is_some_and(|value| !valid_document_checklist(value))
    {
        errors.push("admin_settings_invalid_document_defaults".to_string());
    }
}

fn valid_document_checklist(value: &Value) -> bool {
    let Some(map) = value.as_object() else {
        return false;
    };
    map.values().all(|value| {
        value.as_array().is_some_and(|items| {
            items.iter().all(|item| {
                item.as_str()
                    .is_some_and(|item| !item.trim().is_empty() && item.len() <= 80)
            })
        })
    })
}

fn validate_notification_preference_values(
    values: &serde_json::Map<String, Value>,
    errors: &mut Vec<String>,
) {
    if values
        .get("reply_to_email")
        .and_then(Value::as_str)
        .is_some_and(|value| !value.trim().is_empty() && !valid_email(value))
    {
        errors.push("admin_settings_invalid_notification_preferences".to_string());
    }
    for key in [
        "assignment_notifications",
        "compliance_alerts",
        "customer_status_updates",
        "late_pickup_delivery_alerts",
        "missing_document_alerts",
        "invoice_payment_alerts",
        "audit_export_alerts",
        "security_admin_alerts",
    ] {
        if values.get(key).is_some_and(|value| !value.is_boolean()) {
            errors.push("admin_settings_invalid_notification_preferences".to_string());
        }
    }
    if values
        .get("suppression_windows")
        .is_some_and(|value| !valid_suppression_windows(value))
    {
        errors.push("admin_settings_invalid_notification_preferences".to_string());
    }
    if values
        .get("escalation_owner_defaults")
        .is_some_and(|value| !valid_escalation_owner_defaults(value))
    {
        errors.push("admin_settings_invalid_notification_preferences".to_string());
    }
    if values
        .get("digest_frequency")
        .and_then(Value::as_str)
        .is_some_and(|value| !["off", "hourly", "daily", "weekly"].contains(&value))
    {
        errors.push("admin_settings_invalid_notification_preferences".to_string());
    }
}

fn valid_suppression_windows(value: &Value) -> bool {
    let Some(map) = value.as_object() else {
        return false;
    };
    map.values().all(|value| {
        let Some(window) = value.as_object() else {
            return false;
        };
        ["start_minutes", "end_minutes"].iter().all(|key| {
            window
                .get(*key)
                .and_then(Value::as_i64)
                .is_some_and(|minutes| (0..=1439).contains(&minutes))
        })
    })
}

fn valid_escalation_owner_defaults(value: &Value) -> bool {
    let Some(map) = value.as_object() else {
        return false;
    };
    map.values().all(|value| {
        value.as_str().is_some_and(|owner| {
            ["dispatcher", "operations_manager", "finance", "compliance", "admin"].contains(&owner)
        })
    })
}

fn validate_compliance_default_values(
    values: &serde_json::Map<String, Value>,
    errors: &mut Vec<String>,
) {
    for key in [
        "require_compliant_carrier_before_tender",
        "purge_blocked_by_default",
    ] {
        if values.get(key).is_some_and(|value| !value.is_boolean()) {
            errors.push("admin_settings_invalid_compliance_defaults".to_string());
        }
    }
    if values
        .get("insurance_expiration_warning_days")
        .and_then(Value::as_i64)
        .is_some_and(|value| !(1..=365).contains(&value))
    {
        errors.push("admin_settings_invalid_compliance_defaults".to_string());
    }
    let enum_fields: [(&str, &[&str]); 6] = [
        (
            "authority_status_warning_rules",
            &["warn_on_inactive", "block_on_inactive", "manual_review"][..],
        ),
        (
            "document_retention_defaults",
            &["standard", "compliance", "legal_hold"][..],
        ),
        (
            "legal_hold_default_behavior",
            &["block_purge", "review_required"][..],
        ),
        (
            "restricted_commodity_policy",
            &["review_required", "blocked", "allowed_with_reason"][..],
        ),
        ("hazmat_policy", &["restricted", "blocked", "allowed_with_permit"][..]),
        (
            "evidence_retention_class",
            &["standard", "compliance", "legal_hold"][..],
        ),
    ];
    for (key, allowed) in enum_fields {
        if values
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|value| !allowed.contains(&value))
        {
            errors.push("admin_settings_invalid_compliance_defaults".to_string());
        }
    }
    if values
        .get("audit_retention_policy_ref")
        .and_then(Value::as_str)
        .is_some_and(|value| !value.trim().is_empty() && !valid_policy_ref(value))
    {
        errors.push("admin_settings_invalid_compliance_defaults".to_string());
    }
}

fn validate_finance_default_values(
    values: &serde_json::Map<String, Value>,
    errors: &mut Vec<String>,
) {
    let enum_fields: [(&str, &[&str]); 6] = [
        ("default_invoice_terms", &["due_on_receipt", "net_15", "net_30", "net_45", "net_60"][..]),
        (
            "default_accessorial_billing_policy",
            &["review_required", "auto_bill_allowed", "disabled"][..],
        ),
        ("margin_visibility_rule", &["restricted", "finance_only", "admin_only"][..]),
        ("cost_visibility_rule", &["restricted", "finance_only", "admin_only"][..]),
        ("credit_hold_policy", &["warn", "block_new_loads", "manager_review"][..]),
        (
            "settlement_payment_approval_defaults",
            &["manager_approval", "finance_approval", "dual_approval"][..],
        ),
    ];
    for (key, allowed) in enum_fields {
        if values
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|value| !allowed.contains(&value))
        {
            errors.push("admin_settings_invalid_finance_defaults".to_string());
        }
    }
    for key in ["default_fuel_surcharge_policy_ref", "tax_fee_handling_policy_ref"] {
        if values
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|value| !value.trim().is_empty() && !valid_policy_ref(value))
        {
            errors.push("admin_settings_invalid_finance_defaults".to_string());
        }
    }
    if values
        .get("billing_closeout_requirements")
        .is_some_and(|value| !valid_billing_closeout_requirements(value))
    {
        errors.push("admin_settings_invalid_finance_defaults".to_string());
    }
    if values
        .get("currency_rounding_policy")
        .and_then(Value::as_str)
        .is_some_and(|value| !valid_currency_rounding_policy(value))
    {
        errors.push("admin_settings_invalid_finance_defaults".to_string());
    }
}

fn valid_billing_closeout_requirements(value: &Value) -> bool {
    let Some(values) = value.as_array() else {
        return false;
    };
    values.iter().all(|value| {
        value.as_str().is_some_and(|item| {
            ["documents_complete", "rates_approved", "carrier_payment_ready", "invoice_ready"]
                .contains(&item)
        })
    })
}

fn valid_currency_rounding_policy(value: &str) -> bool {
    let parts: Vec<&str> = value.split(':').collect();
    parts.len() == 3
        && ["USD", "CAD", "MXN"].contains(&parts[0])
        && ["half_up", "half_even", "floor"].contains(&parts[1])
        && matches!(parts[2], "0" | "2")
}

fn validate_integration_default_values(
    values: &serde_json::Map<String, Value>,
    errors: &mut Vec<String>,
) {
    if contains_raw_secret_value(values) {
        errors.push("admin_settings_invalid_integration_defaults".to_string());
    }
    let enum_fields: [(&str, &[&str]); 7] = [
        ("default_provider_routing_policy", &["primary_then_fallback", "primary_only", "manual_review"][..]),
        ("stloads_target_state", &["configured", "not_configured", "disabled"][..]),
        ("edi_provider_state", &["configured", "not_configured", "disabled"][..]),
        ("email_provider_state", &["configured", "not_configured", "disabled"][..]),
        ("document_storage_provider_state", &["configured", "not_configured", "disabled"][..]),
        ("tracking_provider_state", &["configured", "not_configured", "disabled"][..]),
        ("provider_degraded_mode_behavior", &["queue_and_alert", "fail_closed", "manual_review"][..]),
    ];
    for (key, allowed) in enum_fields {
        if values
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|value| !allowed.contains(&value))
        {
            errors.push("admin_settings_invalid_integration_defaults".to_string());
        }
    }
    if values
        .get("credential_reference_status")
        .and_then(Value::as_str)
        .is_some_and(|value| !["redacted_reference", "missing", "rotation_required"].contains(&value))
    {
        errors.push("admin_settings_invalid_integration_defaults".to_string());
    }
    if values
        .get("webhook_retry_defaults")
        .is_some_and(|value| !valid_webhook_retry_defaults(value))
    {
        errors.push("admin_settings_invalid_integration_defaults".to_string());
    }
}

fn contains_raw_secret_value(values: &serde_json::Map<String, Value>) -> bool {
    values.keys().any(|key| {
        let key = key.to_ascii_lowercase();
        key.contains("secret")
            || key.contains("token")
            || key.contains("password")
            || key.contains("credential_value")
    })
}

fn valid_webhook_retry_defaults(value: &Value) -> bool {
    let Some(map) = value.as_object() else {
        return false;
    };
    map.get("max_attempts")
        .and_then(Value::as_i64)
        .is_some_and(|value| (0..=10).contains(&value))
        && map
            .get("backoff_seconds")
            .and_then(Value::as_i64)
            .is_some_and(|value| (1..=86400).contains(&value))
}

fn validate_feature_default_values(
    values: &serde_json::Map<String, Value>,
    errors: &mut Vec<String>,
) {
    for key in ["enable_fuel_workspace", "enable_ifta_workspace", "enable_admin_audit"] {
        if values.get(key).is_some_and(|value| !value.is_boolean()) {
            errors.push("admin_settings_invalid_feature_defaults".to_string());
        }
    }
    if values
        .get("entitlement_display_state")
        .and_then(Value::as_str)
        .is_some_and(|value| !["informational", "hidden", "restricted"].contains(&value))
    {
        errors.push("admin_settings_invalid_feature_defaults".to_string());
    }
    if values
        .get("kill_switch_impact_summary")
        .and_then(Value::as_str)
        .is_some_and(|value| !["manual_review", "owner_approval", "emergency_only"].contains(&value))
    {
        errors.push("admin_settings_invalid_feature_defaults".to_string());
    }
    for key in [
        "module_availability_state",
        "feature_flag_defaults",
        "module_readiness_state",
        "module_owner_approval_state",
    ] {
        if values.get(key).is_some_and(|value| !value.is_object()) {
            errors.push("admin_settings_invalid_feature_defaults".to_string());
        }
    }
}

fn valid_required_references(value: &Value) -> bool {
    let Some(values) = value.as_array() else {
        return false;
    };
    values.iter().all(|value| {
        value
            .as_str()
            .is_some_and(|value| ["po", "bol", "pickup_number", "delivery_number"].contains(&value))
    })
}

fn valid_late_escalation_rules(value: &Value) -> bool {
    let Some(map) = value.as_object() else {
        return false;
    };
    for key in ["pickup_minutes", "delivery_minutes"] {
        if map
            .get(key)
            .and_then(Value::as_i64)
            .is_some_and(|value| !(1..=10080).contains(&value))
        {
            return false;
        }
    }
    map.get("notify_role")
        .and_then(Value::as_str)
        .is_none_or(|value| ["dispatcher", "operations_manager", "admin"].contains(&value))
}

fn valid_policy_ref(value: &str) -> bool {
    let value = value.trim();
    value.len() <= 128
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '/'))
}

fn valid_email(value: &str) -> bool {
    let value = value.trim();
    value.len() <= 254 && value.contains('@') && value.rsplit('.').next().is_some_and(|tld| tld.len() >= 2)
}

fn valid_phone(value: &str) -> bool {
    let digits = value.chars().filter(|ch| ch.is_ascii_digit()).count();
    (7..=15).contains(&digits)
}

fn valid_url(value: &str) -> bool {
    let value = value.trim();
    value.len() <= 2048 && (value.starts_with("https://") || value.starts_with("http://"))
}

fn valid_mc_number(value: &str) -> bool {
    let value = value.trim();
    value.len() <= 16
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
}

fn valid_dot_number(value: &str) -> bool {
    let value = value.trim();
    value.len() <= 12 && value.chars().all(|ch| ch.is_ascii_digit())
}

fn valid_address_value(value: &Value) -> bool {
    let Some(address) = value.as_object() else {
        return false;
    };
    for key in ["line1", "line2", "city", "region", "postal_code", "country"] {
        if address
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|value| value.trim().len() > 120)
        {
            return false;
        }
    }
    true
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
        || key.contains("tax_id")
        || key.contains("ein")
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
            "GET /api/admin/settings/operating-defaults",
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
            "admin_settings_invalid_operating_defaults",
            "admin_settings_invalid_business_rule",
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
    fn admin_settings_validation_rejects_invalid_business_rules() {
        let patch = AdminSettingsPatch {
            section: "business_rules".to_string(),
            values: json!({
                "require_customer_before_load_creation": "yes",
                "manual_override_policy": "anyone",
                "required_references": ["po", "raw_sql"]
            }),
            reason: None,
        };

        let errors = validate_admin_settings_patch(&patch);
        assert!(errors.contains(&"admin_settings_invalid_business_rule".to_string()));
        assert!(errors.contains(&"admin_settings_risky_change_reason_required".to_string()));
    }

    #[test]
    fn admin_settings_validation_rejects_invalid_numbering_policy() {
        let patch = AdminSettingsPatch {
            section: "numbering".to_string(),
            values: json!({
                "load_prefix": "bad prefix",
                "next_carrier_payment_number": 0,
                "external_identifier_policy": "duplicate_everything"
            }),
            reason: None,
        };

        let errors = validate_admin_settings_patch(&patch);
        assert!(errors.contains(&"admin_settings_invalid_numbering".to_string()));
        assert!(errors.contains(&"admin_settings_risky_change_reason_required".to_string()));
    }

    #[test]
    fn admin_settings_validation_accepts_operating_defaults_only_from_allowlists() {
        let patch = AdminSettingsPatch {
            section: "operating_defaults".to_string(),
            values: json!({
                "default_mode": "spaceship",
                "default_equipment_type": "dry_van",
                "default_currency": "BTC",
                "default_tender_expiration_minutes": -1
            }),
            reason: None,
        };

        let errors = validate_admin_settings_patch(&patch);
        assert!(errors.contains(&"admin_settings_invalid_operating_defaults".to_string()));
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
