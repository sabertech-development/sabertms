use leptos::*;
use leptos_router::{use_navigate, use_query_map};

const SETTINGS_READ_ROUTE: &str = "/api/admin/settings";
const SETTINGS_AUDIT_ROUTE: &str = "/api/admin/settings/audit";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct SettingsSummaryMetric {
    label: &'static str,
    value: &'static str,
    state: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct SettingsSection {
    key: &'static str,
    label: &'static str,
    status: &'static str,
    owner: &'static str,
    source: &'static str,
    permission: &'static str,
    validation: &'static str,
    updated: &'static str,
    actor: &'static str,
    audit: &'static str,
    approval: &'static str,
    impact: &'static str,
    next_action: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct SettingsStateCopy {
    state: &'static str,
    title: &'static str,
    detail: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CompanyProfileField {
    label: &'static str,
    key: &'static str,
    value: &'static str,
    validation: &'static str,
    permission: &'static str,
    audit_preview: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct OperatingDefaultField {
    label: &'static str,
    key: &'static str,
    value: &'static str,
    validation: &'static str,
    downstream_use: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LoadDispatchRuleField {
    label: &'static str,
    key: &'static str,
    enforcement: &'static str,
    affected_modules: &'static str,
    override_policy: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct NumberingField {
    label: &'static str,
    key: &'static str,
    current: &'static str,
    preview: &'static str,
    risk: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CalendarPolicyField {
    label: &'static str,
    key: &'static str,
    value: &'static str,
    example: &'static str,
    affected_workflows: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DocumentDefaultField {
    label: &'static str,
    key: &'static str,
    value: &'static str,
    validation: &'static str,
    downstream_use: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct NotificationPreferenceField {
    label: &'static str,
    key: &'static str,
    channel: &'static str,
    recipient: &'static str,
    preview_state: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ComplianceDefaultField {
    label: &'static str,
    key: &'static str,
    policy: &'static str,
    blocker: &'static str,
    safe_action: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct FinanceDefaultField {
    label: &'static str,
    key: &'static str,
    policy: &'static str,
    visibility: &'static str,
    downstream_impact: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct SecurityAccessDefaultField {
    label: &'static str,
    key: &'static str,
    policy_ref: &'static str,
    write_state: &'static str,
    denied_behavior: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct IntegrationDefaultField {
    label: &'static str,
    key: &'static str,
    state: &'static str,
    credential_state: &'static str,
    degraded_behavior: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct FeatureModuleDefaultField {
    label: &'static str,
    key: &'static str,
    state: &'static str,
    owner: &'static str,
    approval: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct SettingsReadinessState {
    section_key: &'static str,
    state: &'static str,
    save_enabled: bool,
    disabled_reason: &'static str,
    footer_copy: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct SettingsChangePreview {
    section_key: &'static str,
    field: &'static str,
    old_value: &'static str,
    new_value: &'static str,
    downstream_impact: &'static str,
    permission: &'static str,
    approval: &'static str,
    reason_state: &'static str,
    audit_summary: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct SettingsRiskPolicy {
    section_key: &'static str,
    risky_scope: &'static str,
    reason_requirement: &'static str,
    approval_owner: &'static str,
    safe_next_action: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct SettingsConflictPolicy {
    section_key: &'static str,
    expected_version: &'static str,
    stale_action: &'static str,
    conflict_action: &'static str,
    redaction_rule: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct SettingsVisibleState {
    state: &'static str,
    scope: &'static str,
    operator_copy: &'static str,
    action: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct SettingsBadgeDetail {
    status: &'static str,
    source_family: &'static str,
    owner: &'static str,
    blocker: &'static str,
    safe_next_action: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct SettingsAuditTimelineState {
    state: &'static str,
    actor: &'static str,
    timestamp: &'static str,
    section: &'static str,
    changed_fields: &'static str,
    reason_state: &'static str,
    approval_state: &'static str,
    audit_reference: &'static str,
    rollback_eligibility: &'static str,
}

const SUMMARY_METRICS: &[SettingsSummaryMetric] = &[
    SettingsSummaryMetric { label: "Settings health", value: "Degraded", state: "degraded" },
    SettingsSummaryMetric { label: "Unsaved changes", value: "0", state: "ready" },
    SettingsSummaryMetric { label: "Pending approvals", value: "3", state: "attention" },
    SettingsSummaryMetric { label: "Invalid settings", value: "0", state: "ready" },
    SettingsSummaryMetric { label: "Stale settings", value: "2", state: "attention" },
    SettingsSummaryMetric { label: "Restricted values", value: "Redacted", state: "restricted" },
    SettingsSummaryMetric { label: "Audit status", value: "Ready", state: "ready" },
];

const SETTINGS_SECTIONS: &[SettingsSection] = &[
    SettingsSection {
        key: "company",
        label: "Company",
        status: "Route-backed",
        owner: "Tenant administrator",
        source: "Company profile",
        permission: "Readable",
        validation: "Ready",
        updated: "Current version",
        actor: "Last admin actor",
        audit: "Tracked",
        approval: "Not required",
        impact: "Name, contact, and identity values used across documents and operator context.",
        next_action: "Review company identity fields.",
    },
    SettingsSection {
        key: "operations",
        label: "Operations",
        status: "Route-backed",
        owner: "Operations lead",
        source: "Operating defaults",
        permission: "Writable with reason",
        validation: "Ready",
        updated: "Current version",
        actor: "Last admin actor",
        audit: "Tracked",
        approval: "Reason required",
        impact: "Load creation, tendering, dispatch planning, and rating defaults use these policy values.",
        next_action: "Review defaults before enabling workflow changes.",
    },
    SettingsSection {
        key: "loads",
        label: "Loads",
        status: "Route-backed",
        owner: "Load operations",
        source: "Business rules",
        permission: "Writable with reason",
        validation: "Ready",
        updated: "Current version",
        actor: "Last admin actor",
        audit: "Tracked",
        approval: "Required",
        impact: "Load creation, dispatch, rate selection, documents, and closeout guardrails use these rules.",
        next_action: "Review enforcement and override behavior.",
    },
    SettingsSection {
        key: "numbering",
        label: "Numbering",
        status: "Route-backed",
        owner: "Finance operations",
        source: "Numbering policy",
        permission: "Writable with reason",
        validation: "Ready",
        updated: "Current version",
        actor: "Last admin actor",
        audit: "Tracked",
        approval: "Reason required",
        impact: "Reference formats affect loads, documents, invoices, and audit search.",
        next_action: "Require review before changing active prefixes.",
    },
    SettingsSection {
        key: "timezones",
        label: "Timezones",
        status: "Route-backed",
        owner: "Operations lead",
        source: "Timezone policy",
        permission: "Writable",
        validation: "Ready",
        updated: "Current version",
        actor: "Last admin actor",
        audit: "Tracked",
        approval: "Not required",
        impact: "Scheduling, cutoffs, appointment windows, and audit display depend on this policy.",
        next_action: "Confirm operating timezone and cutoff display.",
    },
    SettingsSection {
        key: "documents",
        label: "Documents",
        status: "Route-backed",
        owner: "Document owner",
        source: "Document defaults",
        permission: "Writable",
        validation: "Ready",
        updated: "Current version",
        actor: "Last admin actor",
        audit: "Tracked",
        approval: "Not required",
        impact: "Packet defaults, retention prompts, and document handling use these values.",
        next_action: "Review default packet behavior.",
    },
    SettingsSection {
        key: "notifications",
        label: "Notifications",
        status: "Route-backed",
        owner: "Customer success",
        source: "Notification preferences",
        permission: "Writable",
        validation: "Ready",
        updated: "Current version",
        actor: "Last admin actor",
        audit: "Tracked",
        approval: "Not required",
        impact: "Email and workflow notification defaults use these toggles.",
        next_action: "Confirm delivery preferences.",
    },
    SettingsSection {
        key: "compliance",
        label: "Compliance",
        status: "Unsupported",
        owner: "Compliance owner",
        source: "Not writable yet",
        permission: "Restricted fallback",
        validation: "Blocked",
        updated: "Awaiting route",
        actor: "None",
        audit: "Pending",
        approval: "Required",
        impact: "Legal hold, retention, safety, and restricted evidence defaults need dedicated policy routes.",
        next_action: "Add compliance settings schema and approvals.",
    },
    SettingsSection {
        key: "finance",
        label: "Finance",
        status: "Route-backed",
        owner: "Finance owner",
        source: "Finance defaults",
        permission: "Restricted fallback",
        validation: "Ready",
        updated: "Current version",
        actor: "Last admin actor",
        audit: "Tracked",
        approval: "Required",
        impact: "Rates, accounting, carrier payments, invoices, credit holds, and settlement defaults use these policies.",
        next_action: "Review restricted cost and margin visibility.",
    },
    SettingsSection {
        key: "security",
        label: "Security",
        status: "Read-only",
        owner: "Security owner",
        source: "Security Admin policy references",
        permission: "Restricted fallback",
        validation: "Unsupported writes fail closed",
        updated: "Current version",
        actor: "Security Admin",
        audit: "Tracked",
        approval: "Required",
        impact: "Session, MFA, password, support access, export, restricted field, break-glass, and IP/device policy are owned by Security Admin.",
        next_action: "Open Security Admin for mutations.",
    },
    SettingsSection {
        key: "integrations",
        label: "Integrations",
        status: "Route-backed",
        owner: "Integration owner",
        source: "Integration defaults",
        permission: "Restricted fallback",
        validation: "Ready",
        updated: "Current version",
        actor: "Last admin actor",
        audit: "Tracked",
        approval: "Required",
        impact: "Provider routing, retry, degraded-mode, and credential reference status are visible without raw secrets.",
        next_action: "Review degraded-mode and credential reference status.",
    },
    SettingsSection {
        key: "features",
        label: "Features",
        status: "Route-backed",
        owner: "Product operations",
        source: "Feature flags",
        permission: "Writable with reason",
        validation: "Ready",
        updated: "Current version",
        actor: "Last admin actor",
        audit: "Tracked",
        approval: "Reason required",
        impact: "Feature availability and route exposure can change active operator workflows.",
        next_action: "Require reason and audit before enabling changes.",
    },
    SettingsSection {
        key: "governance",
        label: "Governance",
        status: "Unsupported",
        owner: "Governance owner",
        source: "Audit policy",
        permission: "Restricted fallback",
        validation: "Blocked",
        updated: "Awaiting route",
        actor: "None",
        audit: "Pending",
        approval: "Required",
        impact: "Evidence export, owner signoff, retention, and change approval need durable policy support.",
        next_action: "Add governance and audit settings contract.",
    },
];

const SETTINGS_STATES: &[SettingsStateCopy] = &[
    SettingsStateCopy {
        state: "loading",
        title: "Loading settings",
        detail: "The workspace keeps actions unavailable until the company-scoped settings response is ready.",
    },
    SettingsStateCopy {
        state: "empty",
        title: "No settings returned",
        detail: "The console shows an empty state without inventing rows when no durable settings exist.",
    },
    SettingsStateCopy {
        state: "denied",
        title: "Permission required",
        detail: "Users without settings permission see a stable denied state and no restricted values.",
    },
    SettingsStateCopy {
        state: "degraded",
        title: "Partial settings available",
        detail: "Unsupported sections stay visible with safe blocked copy while route support is added.",
    },
    SettingsStateCopy {
        state: "stale",
        title: "Stale version",
        detail: "Edits must refresh before save when the server version changes.",
    },
    SettingsStateCopy {
        state: "validation-failed",
        title: "Validation failed",
        detail: "Field errors are shown by section without raw server payloads.",
    },
    SettingsStateCopy {
        state: "conflict",
        title: "Save conflict",
        detail: "Duplicate or conflicting writes stay blocked until the operator reviews the latest version.",
    },
    SettingsStateCopy {
        state: "unavailable",
        title: "Settings unavailable",
        detail: "Database or service failures use support-safe copy and preserve the current workspace.",
    },
];

const COMPANY_PROFILE_FIELDS: &[CompanyProfileField] = &[
    CompanyProfileField {
        label: "Legal company name",
        key: "legal_name",
        value: "",
        validation: "Required before identity changes",
        permission: "Editable with reason",
        audit_preview: "Legal identity change",
    },
    CompanyProfileField {
        label: "Display name",
        key: "display_name",
        value: "",
        validation: "160 characters or fewer",
        permission: "Editable",
        audit_preview: "Display name change",
    },
    CompanyProfileField {
        label: "DBA name",
        key: "dba_name",
        value: "",
        validation: "160 characters or fewer",
        permission: "Editable with reason",
        audit_preview: "Identity alias change",
    },
    CompanyProfileField {
        label: "MC number",
        key: "mc_number",
        value: "",
        validation: "Letters, numbers, or dashes",
        permission: "Editable with reason",
        audit_preview: "Authority identifier change",
    },
    CompanyProfileField {
        label: "DOT number",
        key: "dot_number",
        value: "",
        validation: "Digits only",
        permission: "Editable with reason",
        audit_preview: "Authority identifier change",
    },
    CompanyProfileField {
        label: "Tax ID redaction state",
        key: "tax_id_redaction_state",
        value: "Restricted",
        validation: "Raw tax identifiers are never displayed",
        permission: "Restricted",
        audit_preview: "Redaction state only",
    },
    CompanyProfileField {
        label: "Main address",
        key: "main_address",
        value: "",
        validation: "Structured address",
        permission: "Editable",
        audit_preview: "Main address change",
    },
    CompanyProfileField {
        label: "Billing address",
        key: "billing_address",
        value: "",
        validation: "Structured address",
        permission: "Editable",
        audit_preview: "Billing address change",
    },
    CompanyProfileField {
        label: "Operations email",
        key: "operations_email",
        value: "",
        validation: "Email format",
        permission: "Editable",
        audit_preview: "Operations contact change",
    },
    CompanyProfileField {
        label: "Support email",
        key: "support_email",
        value: "",
        validation: "Email format",
        permission: "Editable",
        audit_preview: "Support contact change",
    },
    CompanyProfileField {
        label: "Remittance email",
        key: "remittance_email",
        value: "",
        validation: "Email format",
        permission: "Editable",
        audit_preview: "Finance contact change",
    },
    CompanyProfileField {
        label: "Main phone",
        key: "main_phone",
        value: "",
        validation: "7 to 15 digits",
        permission: "Editable",
        audit_preview: "Phone change",
    },
    CompanyProfileField {
        label: "Website",
        key: "website",
        value: "",
        validation: "HTTP or HTTPS URL",
        permission: "Editable",
        audit_preview: "Website change",
    },
    CompanyProfileField {
        label: "Logo/branding reference",
        key: "logo_branding_ref",
        value: "",
        validation: "Reference only",
        permission: "Editable",
        audit_preview: "Branding reference change",
    },
    CompanyProfileField {
        label: "Default company timezone",
        key: "default_company_timezone",
        value: "America/New_York",
        validation: "Supported timezone",
        permission: "Editable",
        audit_preview: "Timezone change",
    },
];

const OPERATING_DEFAULT_FIELDS: &[OperatingDefaultField] = &[
    OperatingDefaultField {
        label: "Default mode",
        key: "default_mode",
        value: "Truckload",
        validation: "Allowed mode",
        downstream_use: "New load creation",
    },
    OperatingDefaultField {
        label: "Default equipment type",
        key: "default_equipment_type",
        value: "Dry van",
        validation: "Allowed equipment",
        downstream_use: "Load intake and rating",
    },
    OperatingDefaultField {
        label: "Default service level",
        key: "default_service_level",
        value: "Standard",
        validation: "Allowed service level",
        downstream_use: "Tender planning",
    },
    OperatingDefaultField {
        label: "Default currency",
        key: "default_currency",
        value: "USD",
        validation: "Allowed currency",
        downstream_use: "Rates and accounting",
    },
    OperatingDefaultField {
        label: "Default distance unit",
        key: "default_distance_unit",
        value: "Miles",
        validation: "Allowed distance unit",
        downstream_use: "Mileage and reporting",
    },
    OperatingDefaultField {
        label: "Default weight unit",
        key: "default_weight_unit",
        value: "Pounds",
        validation: "Allowed weight unit",
        downstream_use: "Freight and documents",
    },
    OperatingDefaultField {
        label: "Default temperature unit",
        key: "default_temperature_unit",
        value: "Fahrenheit",
        validation: "Allowed temperature unit",
        downstream_use: "Reefer freight",
    },
    OperatingDefaultField {
        label: "Default load priority",
        key: "default_load_priority",
        value: "Normal",
        validation: "Allowed priority",
        downstream_use: "Command center queues",
    },
    OperatingDefaultField {
        label: "Default tender expiration window",
        key: "default_tender_expiration_minutes",
        value: "120 minutes",
        validation: "1 to 10080 minutes",
        downstream_use: "Carrier tenders",
    },
    OperatingDefaultField {
        label: "Default appointment tolerance",
        key: "default_appointment_tolerance_minutes",
        value: "30 minutes",
        validation: "1 to 10080 minutes",
        downstream_use: "Pickup and delivery scheduling",
    },
    OperatingDefaultField {
        label: "Default detention/free-time policy reference",
        key: "detention_free_time_policy_ref",
        value: "",
        validation: "Policy reference",
        downstream_use: "Detention review",
    },
    OperatingDefaultField {
        label: "Default accessorial policy reference",
        key: "accessorial_policy_ref",
        value: "",
        validation: "Policy reference",
        downstream_use: "Accessorial review",
    },
];

const LOAD_DISPATCH_RULE_FIELDS: &[LoadDispatchRuleField] = &[
    LoadDispatchRuleField {
        label: "Require customer before load creation",
        key: "require_customer_before_load_creation",
        enforcement: "Required",
        affected_modules: "New Load, Loads",
        override_policy: "Manager approval",
    },
    LoadDispatchRuleField {
        label: "Require pickup/dropoff before rate selection",
        key: "require_pickup_dropoff_before_rate_selection",
        enforcement: "Required",
        affected_modules: "New Load, Rates",
        override_policy: "Manager approval",
    },
    LoadDispatchRuleField {
        label: "Require carrier compliance before assignment",
        key: "require_carrier_compliance_before_assignment",
        enforcement: "Required",
        affected_modules: "Dispatch, Carriers, Compliance",
        override_policy: "Admin reason",
    },
    LoadDispatchRuleField {
        label: "Require documents before load close",
        key: "require_documents_before_load_close",
        enforcement: "Required",
        affected_modules: "Loads, Documents, Closeout",
        override_policy: "Manager approval",
    },
    LoadDispatchRuleField {
        label: "Require reason for dispatch hold",
        key: "dispatch_hold_requires_reason",
        enforcement: "Required",
        affected_modules: "Dispatch, Audit",
        override_policy: "No silent override",
    },
    LoadDispatchRuleField {
        label: "Credit hold blocks new loads",
        key: "credit_hold_blocks_new_loads",
        enforcement: "Blocking",
        affected_modules: "Customers, New Load, Accounting",
        override_policy: "Admin reason",
    },
    LoadDispatchRuleField {
        label: "Prevent duplicate load numbers",
        key: "prevent_duplicate_load_numbers",
        enforcement: "Blocking",
        affected_modules: "Loads, Numbering, Search",
        override_policy: "No silent override",
    },
    LoadDispatchRuleField {
        label: "Manual override policy",
        key: "manual_override_policy",
        enforcement: "Manager approval",
        affected_modules: "All load workflows",
        override_policy: "Reason and audit",
    },
    LoadDispatchRuleField {
        label: "Required references: PO, BOL, pickup number, delivery number",
        key: "required_references",
        enforcement: "Required when configured",
        affected_modules: "New Load, Documents, Billing",
        override_policy: "Manager approval",
    },
    LoadDispatchRuleField {
        label: "Cancellation reason policy",
        key: "cancellation_reason_policy",
        enforcement: "Required",
        affected_modules: "Loads, Audit",
        override_policy: "No silent override",
    },
    LoadDispatchRuleField {
        label: "Late pickup/delivery escalation rules",
        key: "late_pickup_delivery_escalation_rules",
        enforcement: "Escalate",
        affected_modules: "Tracking, Tasks, Operations",
        override_policy: "Operations manager",
    },
];

const NUMBERING_FIELDS: &[NumberingField] = &[
    NumberingField {
        label: "Load prefix and sequence",
        key: "load_prefix",
        current: "LD / 1",
        preview: "LD-000001",
        risk: "Sequence changes require reason",
    },
    NumberingField {
        label: "Invoice prefix and sequence",
        key: "invoice_prefix",
        current: "INV / 1",
        preview: "INV-000001",
        risk: "Accounting impact",
    },
    NumberingField {
        label: "Carrier payment prefix and sequence",
        key: "carrier_payment_prefix",
        current: "CP / 1",
        preview: "CP-000001",
        risk: "Carrier payment impact",
    },
    NumberingField {
        label: "Customer reference format",
        key: "customer_reference_format",
        current: "Free text",
        preview: "Customer reference",
        risk: "Customer workflow impact",
    },
    NumberingField {
        label: "Document packet naming rule",
        key: "document_packet_naming_rule",
        current: "Load number",
        preview: "LD-000001-packet",
        risk: "Document export impact",
    },
    NumberingField {
        label: "External identifier policy",
        key: "external_identifier_policy",
        current: "Allow unique",
        preview: "Unique external ids",
        risk: "Search and integration impact",
    },
    NumberingField {
        label: "Manual number permission policy",
        key: "manual_number_permission_policy",
        current: "Admin only",
        preview: "Permission required",
        risk: "Manual numbering requires explicit permission",
    },
    NumberingField {
        label: "Duplicate/stale number handling",
        key: "duplicate_stale_number_handling",
        current: "Block and refresh",
        preview: "Conflict prompts refresh",
        risk: "Prevents silent duplicates",
    },
];

const CALENDAR_POLICY_FIELDS: &[CalendarPolicyField] = &[
    CalendarPolicyField {
        label: "Default timezone",
        key: "default_timezone",
        value: "America/New_York",
        example: "Pickup 09:00 America/New_York",
        affected_workflows: "Loads, appointments, audit",
    },
    CalendarPolicyField {
        label: "Display timezone mode",
        key: "display_timezone",
        value: "Company",
        example: "Company, terminal, or user",
        affected_workflows: "All timestamp displays",
    },
    CalendarPolicyField {
        label: "Appointment timezone policy",
        key: "appointment_timezone_policy",
        value: "Location",
        example: "Appointment uses stop location timezone",
        affected_workflows: "Appointments and tracking",
    },
    CalendarPolicyField {
        label: "Date format",
        key: "date_format",
        value: "YYYY-MM-DD",
        example: "2026-06-24",
        affected_workflows: "Documents and exports",
    },
    CalendarPolicyField {
        label: "Time format",
        key: "time_format",
        value: "24h",
        example: "17:30",
        affected_workflows: "Dispatch and notifications",
    },
    CalendarPolicyField {
        label: "Cutoff times",
        key: "cutoff_times",
        value: "Dispatch 17:00 / Billing 18:00",
        example: "Minute-of-day validation",
        affected_workflows: "Dispatch, billing, closeout",
    },
    CalendarPolicyField {
        label: "Weekend calendar",
        key: "weekend_calendar",
        value: "Saturday, Sunday",
        example: "Weekend schedule exclusions",
        affected_workflows: "Appointments and scheduled actions",
    },
    CalendarPolicyField {
        label: "Holiday calendar",
        key: "holiday_calendar",
        value: "No holidays configured",
        example: "YYYY-MM-DD named rows",
        affected_workflows: "Scheduling and SLAs",
    },
    CalendarPolicyField {
        label: "Scheduled action timestamp policy",
        key: "scheduled_action_timestamp_policy",
        value: "Company timezone",
        example: "Scheduled actions resolve deterministically",
        affected_workflows: "Tasks, notifications, audit",
    },
];

const DOCUMENT_DEFAULT_FIELDS: &[DocumentDefaultField] = &[
    DocumentDefaultField {
        label: "Rate confirmation template",
        key: "rate_confirmation_template",
        value: "Not selected",
        validation: "Template reference",
        downstream_use: "Rate confirmations",
    },
    DocumentDefaultField {
        label: "Invoice template",
        key: "invoice_template",
        value: "Not selected",
        validation: "Template reference",
        downstream_use: "Invoices",
    },
    DocumentDefaultField {
        label: "BOL template",
        key: "bol_template",
        value: "Not selected",
        validation: "Template reference",
        downstream_use: "Bills of lading",
    },
    DocumentDefaultField {
        label: "Carrier packet template",
        key: "carrier_packet_template",
        value: "Not selected",
        validation: "Template reference",
        downstream_use: "Carrier packets",
    },
    DocumentDefaultField {
        label: "Customer packet template",
        key: "customer_packet_template",
        value: "Not selected",
        validation: "Template reference",
        downstream_use: "Customer packets",
    },
    DocumentDefaultField {
        label: "Default page size",
        key: "default_page_size",
        value: "Letter",
        validation: "Allowed page size",
        downstream_use: "Generated documents",
    },
    DocumentDefaultField {
        label: "Signature requirements",
        key: "signature_requirements",
        value: "Shipper and carrier",
        validation: "Allowed signature policy",
        downstream_use: "Packets and closeout",
    },
    DocumentDefaultField {
        label: "Required document checklist by load type",
        key: "required_document_checklist_by_load_type",
        value: "Configured by load type",
        validation: "Checklist shape",
        downstream_use: "Load closeout",
    },
    DocumentDefaultField {
        label: "Auto-generate packet policy",
        key: "auto_generate_packet_policy",
        value: "Manual",
        validation: "Allowed generation policy",
        downstream_use: "Packet generation",
    },
    DocumentDefaultField {
        label: "Document retention class",
        key: "document_retention_class",
        value: "Standard",
        validation: "Allowed retention class",
        downstream_use: "Retention and export",
    },
    DocumentDefaultField {
        label: "Restricted document visibility defaults",
        key: "restricted_document_visibility_defaults",
        value: "Redacted",
        validation: "Restricted visibility policy",
        downstream_use: "Documents and compliance",
    },
];

const NOTIFICATION_PREFERENCE_FIELDS: &[NotificationPreferenceField] = &[
    NotificationPreferenceField {
        label: "Reply-to email",
        key: "reply_to_email",
        channel: "Email",
        recipient: "Configured address",
        preview_state: "Validated only",
    },
    NotificationPreferenceField {
        label: "Load assignment notifications",
        key: "assignment_notifications",
        channel: "Email and in-app",
        recipient: "Assigned team",
        preview_state: "Preview only",
    },
    NotificationPreferenceField {
        label: "Carrier compliance alerts",
        key: "compliance_alerts",
        channel: "Email and in-app",
        recipient: "Compliance owner",
        preview_state: "Preview only",
    },
    NotificationPreferenceField {
        label: "Customer status updates",
        key: "customer_status_updates",
        channel: "Email",
        recipient: "Customer contacts",
        preview_state: "Preview only",
    },
    NotificationPreferenceField {
        label: "Late pickup/delivery alerts",
        key: "late_pickup_delivery_alerts",
        channel: "Email and in-app",
        recipient: "Operations owner",
        preview_state: "Preview only",
    },
    NotificationPreferenceField {
        label: "Missing document alerts",
        key: "missing_document_alerts",
        channel: "Email and in-app",
        recipient: "Document owner",
        preview_state: "Preview only",
    },
    NotificationPreferenceField {
        label: "Invoice/payment alerts",
        key: "invoice_payment_alerts",
        channel: "Email",
        recipient: "Finance owner",
        preview_state: "Preview only",
    },
    NotificationPreferenceField {
        label: "Audit/export alerts",
        key: "audit_export_alerts",
        channel: "Email and in-app",
        recipient: "Audit owner",
        preview_state: "Preview only",
    },
    NotificationPreferenceField {
        label: "Security/admin alerts",
        key: "security_admin_alerts",
        channel: "Email and in-app",
        recipient: "Admin owner",
        preview_state: "Preview only",
    },
    NotificationPreferenceField {
        label: "Suppression windows",
        key: "suppression_windows",
        channel: "Quiet hours",
        recipient: "All notification owners",
        preview_state: "Validated only",
    },
    NotificationPreferenceField {
        label: "Escalation owner defaults",
        key: "escalation_owner_defaults",
        channel: "Escalation",
        recipient: "Role defaults",
        preview_state: "Validated only",
    },
    NotificationPreferenceField {
        label: "Digest frequency",
        key: "digest_frequency",
        channel: "Digest",
        recipient: "Configured owners",
        preview_state: "Preview only",
    },
];

const COMPLIANCE_DEFAULT_FIELDS: &[ComplianceDefaultField] = &[
    ComplianceDefaultField {
        label: "Require compliant carrier before tender",
        key: "require_compliant_carrier_before_tender",
        policy: "Required",
        blocker: "Blocks tender",
        safe_action: "Review carrier compliance",
    },
    ComplianceDefaultField {
        label: "Insurance expiration warning window",
        key: "insurance_expiration_warning_days",
        policy: "30 days",
        blocker: "Warning",
        safe_action: "Notify compliance owner",
    },
    ComplianceDefaultField {
        label: "Authority status warning rules",
        key: "authority_status_warning_rules",
        policy: "Warn on inactive",
        blocker: "Review",
        safe_action: "Check authority status",
    },
    ComplianceDefaultField {
        label: "Document retention defaults",
        key: "document_retention_defaults",
        policy: "Standard",
        blocker: "Retention policy",
        safe_action: "Confirm retention class",
    },
    ComplianceDefaultField {
        label: "Legal hold default behavior",
        key: "legal_hold_default_behavior",
        policy: "Block purge",
        blocker: "Purge blocked",
        safe_action: "Review legal hold",
    },
    ComplianceDefaultField {
        label: "Purge blocked by default",
        key: "purge_blocked_by_default",
        policy: "Enabled",
        blocker: "Purge blocked",
        safe_action: "Require approval",
    },
    ComplianceDefaultField {
        label: "Restricted commodity policy",
        key: "restricted_commodity_policy",
        policy: "Review required",
        blocker: "Restricted",
        safe_action: "Compliance review",
    },
    ComplianceDefaultField {
        label: "Hazmat policy",
        key: "hazmat_policy",
        policy: "Restricted",
        blocker: "Restricted",
        safe_action: "Permit review",
    },
    ComplianceDefaultField {
        label: "Audit retention policy reference",
        key: "audit_retention_policy_ref",
        policy: "Not selected",
        blocker: "Policy reference",
        safe_action: "Select audit policy",
    },
    ComplianceDefaultField {
        label: "Evidence retention class",
        key: "evidence_retention_class",
        policy: "Compliance",
        blocker: "Retention policy",
        safe_action: "Confirm evidence class",
    },
];

const FINANCE_DEFAULT_FIELDS: &[FinanceDefaultField] = &[
    FinanceDefaultField { label: "Default invoice terms", key: "default_invoice_terms", policy: "Net 30", visibility: "Finance visible", downstream_impact: "Invoices and accounting" },
    FinanceDefaultField { label: "Default fuel surcharge policy reference", key: "default_fuel_surcharge_policy_ref", policy: "Not selected", visibility: "Finance visible", downstream_impact: "Rates and invoices" },
    FinanceDefaultField { label: "Default accessorial billing policy", key: "default_accessorial_billing_policy", policy: "Review required", visibility: "Finance visible", downstream_impact: "Invoices and closeout" },
    FinanceDefaultField { label: "Margin visibility rule", key: "margin_visibility_rule", policy: "Restricted", visibility: "Redacted without finance permission", downstream_impact: "Rates and reporting" },
    FinanceDefaultField { label: "Cost visibility rule", key: "cost_visibility_rule", policy: "Restricted", visibility: "Redacted without finance permission", downstream_impact: "Carrier payments and rates" },
    FinanceDefaultField { label: "Credit hold policy", key: "credit_hold_policy", policy: "Block new loads", visibility: "Finance visible", downstream_impact: "Customers and load creation" },
    FinanceDefaultField { label: "Billing closeout requirements", key: "billing_closeout_requirements", policy: "Documents complete and rates approved", visibility: "Finance visible", downstream_impact: "Closeout and invoices" },
    FinanceDefaultField { label: "Settlement/payment approval defaults", key: "settlement_payment_approval_defaults", policy: "Manager approval", visibility: "Finance visible", downstream_impact: "Carrier payments" },
    FinanceDefaultField { label: "Currency and rounding policy", key: "currency_rounding_policy", policy: "USD half-up 2 decimals", visibility: "Finance visible", downstream_impact: "Rates, invoices, and payments" },
    FinanceDefaultField { label: "Tax/fee handling policy reference", key: "tax_fee_handling_policy_ref", policy: "Not selected", visibility: "Restricted policy reference", downstream_impact: "Invoices and finance exports" },
];

const SECURITY_ACCESS_DEFAULT_FIELDS: &[SecurityAccessDefaultField] = &[
    SecurityAccessDefaultField { label: "Session timeout policy reference", key: "session_timeout_policy_ref", policy_ref: "security-admin/session-timeout", write_state: "Read-only", denied_behavior: "Use Security Admin" },
    SecurityAccessDefaultField { label: "MFA requirement policy reference", key: "mfa_requirement_policy_ref", policy_ref: "security-admin/mfa", write_state: "Read-only", denied_behavior: "Use Security Admin" },
    SecurityAccessDefaultField { label: "Password policy reference", key: "password_policy_ref", policy_ref: "security-admin/password", write_state: "Read-only", denied_behavior: "Use Security Admin" },
    SecurityAccessDefaultField { label: "Support access policy", key: "support_access_policy", policy_ref: "restricted", write_state: "Read-only", denied_behavior: "Security approval required" },
    SecurityAccessDefaultField { label: "Restricted field visibility defaults", key: "restricted_field_visibility_defaults", policy_ref: "redacted", write_state: "Read-only", denied_behavior: "Stable denied state" },
    SecurityAccessDefaultField { label: "Export permission defaults", key: "export_permission_defaults", policy_ref: "explicit_permission", write_state: "Read-only", denied_behavior: "Stable denied state" },
    SecurityAccessDefaultField { label: "Audit export permission defaults", key: "audit_export_permission_defaults", policy_ref: "audit_admin", write_state: "Read-only", denied_behavior: "Stable denied state" },
    SecurityAccessDefaultField { label: "Break-glass default state", key: "break_glass_default_state", policy_ref: "disabled", write_state: "Read-only", denied_behavior: "Approval required" },
    SecurityAccessDefaultField { label: "IP/device policy reference", key: "ip_device_policy_ref", policy_ref: "security-admin/ip-device", write_state: "Read-only", denied_behavior: "Use Security Admin" },
];

const INTEGRATION_DEFAULT_FIELDS: &[IntegrationDefaultField] = &[
    IntegrationDefaultField { label: "Default provider routing policy", key: "default_provider_routing_policy", state: "Primary then fallback", credential_state: "No credential value", degraded_behavior: "Manual review if unavailable" },
    IntegrationDefaultField { label: "STLoads target state", key: "stloads_target_state", state: "Configured", credential_state: "Redacted reference", degraded_behavior: "Queue and alert" },
    IntegrationDefaultField { label: "EDI provider state", key: "edi_provider_state", state: "Not configured", credential_state: "Missing", degraded_behavior: "Fail closed" },
    IntegrationDefaultField { label: "Email provider state", key: "email_provider_state", state: "Configured", credential_state: "Redacted reference", degraded_behavior: "Queue and alert" },
    IntegrationDefaultField { label: "Document storage provider state", key: "document_storage_provider_state", state: "Configured", credential_state: "Redacted reference", degraded_behavior: "Queue and alert" },
    IntegrationDefaultField { label: "Tracking provider state", key: "tracking_provider_state", state: "Not configured", credential_state: "Missing", degraded_behavior: "Manual review" },
    IntegrationDefaultField { label: "Webhook retry defaults", key: "webhook_retry_defaults", state: "3 attempts / 60 seconds", credential_state: "No credential value", degraded_behavior: "Retry then alert" },
    IntegrationDefaultField { label: "Provider degraded-mode behavior", key: "provider_degraded_mode_behavior", state: "Queue and alert", credential_state: "No credential value", degraded_behavior: "Queue and alert" },
    IntegrationDefaultField { label: "Credential reference status", key: "credential_reference_status", state: "Redacted reference", credential_state: "Redacted reference", degraded_behavior: "Rotation required when stale" },
];

const FEATURE_MODULE_DEFAULT_FIELDS: &[FeatureModuleDefaultField] = &[
    FeatureModuleDefaultField { label: "Module availability state", key: "module_availability_state", state: "Explicit per module", owner: "Product operations", approval: "Owner required" },
    FeatureModuleDefaultField { label: "Feature flag defaults", key: "feature_flag_defaults", state: "Explicit per flag", owner: "Product operations", approval: "Reason required" },
    FeatureModuleDefaultField { label: "Entitlement display state", key: "entitlement_display_state", state: "Informational", owner: "Product operations", approval: "No hidden gate" },
    FeatureModuleDefaultField { label: "Kill-switch impact summary", key: "kill_switch_impact_summary", state: "Manual review", owner: "Product operations", approval: "Approval required" },
    FeatureModuleDefaultField { label: "Production-ready/blocked/unavailable state per module", key: "module_readiness_state", state: "Explicit per module", owner: "Module owner", approval: "Owner required" },
    FeatureModuleDefaultField { label: "Owner and approval state", key: "module_owner_approval_state", state: "Tracked", owner: "Module owner", approval: "Required before enablement" },
];

const SETTINGS_READINESS_STATES: &[SettingsReadinessState] = &[
    SettingsReadinessState { section_key: "company", state: "unchanged", save_enabled: false, disabled_reason: "No company profile changes are ready to save.", footer_copy: "Company profile is unchanged." },
    SettingsReadinessState { section_key: "operations", state: "changed", save_enabled: true, disabled_reason: "", footer_copy: "Operating defaults have valid route-backed changes ready for review." },
    SettingsReadinessState { section_key: "loads", state: "approval-required", save_enabled: false, disabled_reason: "Load rule changes require approval before save.", footer_copy: "Load guardrail changes are waiting on approval." },
    SettingsReadinessState { section_key: "numbering", state: "stale", save_enabled: false, disabled_reason: "Refresh numbering before saving because the expected version is stale.", footer_copy: "Numbering is blocked by stale version state." },
    SettingsReadinessState { section_key: "timezones", state: "saved", save_enabled: false, disabled_reason: "Timezone policy is already saved.", footer_copy: "Timezone policy is current." },
    SettingsReadinessState { section_key: "documents", state: "invalid", save_enabled: false, disabled_reason: "Document defaults require a valid retention class.", footer_copy: "Document defaults need validation before save." },
    SettingsReadinessState { section_key: "notifications", state: "saving", save_enabled: false, disabled_reason: "Notification preferences are saving.", footer_copy: "Notification preference save is in progress." },
    SettingsReadinessState { section_key: "compliance", state: "unsupported", save_enabled: false, disabled_reason: "Compliance defaults require a dedicated policy route.", footer_copy: "Compliance settings remain blocked until route support exists." },
    SettingsReadinessState { section_key: "finance", state: "denied", save_enabled: false, disabled_reason: "Finance permission is required for restricted values.", footer_copy: "Finance settings are restricted for this user." },
    SettingsReadinessState { section_key: "security", state: "unsupported", save_enabled: false, disabled_reason: "Security Admin owns this policy.", footer_copy: "Security settings are read-only from Settings." },
    SettingsReadinessState { section_key: "integrations", state: "failed", save_enabled: false, disabled_reason: "Integration defaults could not be saved; retry after provider health recovers.", footer_copy: "Integration defaults are in failed save state." },
    SettingsReadinessState { section_key: "features", state: "approval-required", save_enabled: false, disabled_reason: "Feature enablement requires owner approval.", footer_copy: "Feature changes require owner approval." },
    SettingsReadinessState { section_key: "governance", state: "unsupported", save_enabled: false, disabled_reason: "Governance writes require durable policy routes.", footer_copy: "Governance settings remain blocked." },
];

const SETTINGS_CHANGE_PREVIEWS: &[SettingsChangePreview] = &[
    SettingsChangePreview { section_key: "company", field: "legal_name", old_value: "Safe current legal name", new_value: "Pending legal name", downstream_impact: "Documents and operator identity", permission: "settings.write", approval: "Reason required", reason_state: "missing until entered", audit_summary: "company_profile legal identity safe before/after redacted where restricted" },
    SettingsChangePreview { section_key: "operations", field: "default_mode", old_value: "Truckload", new_value: "Intermodal review", downstream_impact: "New load creation and dispatch planning", permission: "settings.write", approval: "Reason required", reason_state: "provided", audit_summary: "operating_defaults default_mode changed with expected_version" },
    SettingsChangePreview { section_key: "loads", field: "manual_override_policy", old_value: "Manager approval", new_value: "Admin reason", downstream_impact: "Dispatch hold and closeout guardrails", permission: "settings.write", approval: "Approval required", reason_state: "required", audit_summary: "business_rules override policy guarded by reason and approval" },
    SettingsChangePreview { section_key: "numbering", field: "load_prefix", old_value: "LD", new_value: "SBR", downstream_impact: "Loads, documents, invoices, and audit search", permission: "settings.write", approval: "Reason required", reason_state: "required", audit_summary: "numbering prefix change conflict-safe" },
    SettingsChangePreview { section_key: "timezones", field: "default_timezone", old_value: "America/New_York", new_value: "America/Chicago", downstream_impact: "Appointments, cutoffs, and audit display", permission: "settings.write", approval: "Not required", reason_state: "optional", audit_summary: "timezone change records expected_version" },
    SettingsChangePreview { section_key: "documents", field: "document_retention_class", old_value: "Standard", new_value: "Regulated", downstream_impact: "Retention, closeout, exports, and restricted documents", permission: "settings.write", approval: "Not required", reason_state: "optional", audit_summary: "document default retention change" },
    SettingsChangePreview { section_key: "notifications", field: "audit_export_alerts", old_value: "Enabled", new_value: "Enabled", downstream_impact: "Audit notifications", permission: "settings.write", approval: "Not required", reason_state: "no changes", audit_summary: "empty preview cannot submit" },
    SettingsChangePreview { section_key: "compliance", field: "legal_hold_default_behavior", old_value: "Blocked", new_value: "Blocked", downstream_impact: "Compliance route unavailable", permission: "restricted", approval: "Required", reason_state: "blocked", audit_summary: "unsupported compliance write fails closed" },
    SettingsChangePreview { section_key: "finance", field: "default_accessorial_billing_policy", old_value: "[redacted]", new_value: "[redacted]", downstream_impact: "Invoices, margin, and settlement", permission: "finance.admin", approval: "Required", reason_state: "required", audit_summary: "finance restricted values redacted" },
    SettingsChangePreview { section_key: "security", field: "support_access_policy", old_value: "Security Admin", new_value: "Security Admin", downstream_impact: "Externally owned security policy", permission: "security.admin", approval: "Required", reason_state: "blocked", audit_summary: "security writes unsupported from Settings" },
    SettingsChangePreview { section_key: "integrations", field: "credential_reference_status", old_value: "[redacted]", new_value: "[redacted]", downstream_impact: "Provider routing and degraded mode", permission: "integration.admin", approval: "Required", reason_state: "required", audit_summary: "raw credential values never shown" },
    SettingsChangePreview { section_key: "features", field: "feature_flag_defaults", old_value: "Explicit per flag", new_value: "Pending owner review", downstream_impact: "Module availability and route exposure", permission: "settings.write", approval: "Owner required", reason_state: "required", audit_summary: "feature flag changes require reason and owner" },
    SettingsChangePreview { section_key: "governance", field: "owner_signoff_policy", old_value: "Blocked", new_value: "Blocked", downstream_impact: "Final readiness and audit policy", permission: "governance.admin", approval: "Required", reason_state: "blocked", audit_summary: "governance route required before mutation" },
];

const SETTINGS_RISK_POLICIES: &[SettingsRiskPolicy] = &[
    SettingsRiskPolicy { section_key: "company", risky_scope: "Legal identity and authority identifiers", reason_requirement: "Non-empty reason before save", approval_owner: "Tenant administrator", safe_next_action: "Collect legal identity reason." },
    SettingsRiskPolicy { section_key: "operations", risky_scope: "Defaults that change load creation and dispatch", reason_requirement: "Reason required for downstream-impacting defaults", approval_owner: "Operations lead", safe_next_action: "Review affected workflows." },
    SettingsRiskPolicy { section_key: "loads", risky_scope: "Dispatch guardrails and override policy", reason_requirement: "Reason and approval required", approval_owner: "Load operations", safe_next_action: "Request owner approval." },
    SettingsRiskPolicy { section_key: "numbering", risky_scope: "Identifier prefixes and sequence policy", reason_requirement: "Reason required", approval_owner: "Finance operations", safe_next_action: "Refresh version and review collision risk." },
    SettingsRiskPolicy { section_key: "timezones", risky_scope: "Cutoffs, calendars, and timestamp display", reason_requirement: "Reason optional unless cutoff changes", approval_owner: "Operations lead", safe_next_action: "Verify appointment impact." },
    SettingsRiskPolicy { section_key: "documents", risky_scope: "Templates, packets, and retention", reason_requirement: "Reason required for retention class changes", approval_owner: "Document owner", safe_next_action: "Review restricted document visibility." },
    SettingsRiskPolicy { section_key: "notifications", risky_scope: "Escalations and audit export alerts", reason_requirement: "Reason required for audit alert suppression", approval_owner: "Customer success", safe_next_action: "Preview recipients." },
    SettingsRiskPolicy { section_key: "compliance", risky_scope: "Legal hold, purge, hazmat, and restricted commodities", reason_requirement: "Reason and compliance approval required", approval_owner: "Compliance owner", safe_next_action: "Add compliance route contract." },
    SettingsRiskPolicy { section_key: "finance", risky_scope: "Billing, settlement, margin, credit, currency, and tax", reason_requirement: "Reason and finance/admin permission required", approval_owner: "Finance owner", safe_next_action: "Request finance approval." },
    SettingsRiskPolicy { section_key: "security", risky_scope: "Session, MFA, support access, and break-glass policy", reason_requirement: "Security Admin mutation only", approval_owner: "Security owner", safe_next_action: "Open Security Admin." },
    SettingsRiskPolicy { section_key: "integrations", risky_scope: "Provider routing, retry, degraded mode, and credential references", reason_requirement: "Reason and integration owner approval required", approval_owner: "Integration owner", safe_next_action: "Review provider health." },
    SettingsRiskPolicy { section_key: "features", risky_scope: "Feature flags, entitlements, and module availability", reason_requirement: "Reason and owner approval required", approval_owner: "Product operations", safe_next_action: "Request owner approval." },
    SettingsRiskPolicy { section_key: "governance", risky_scope: "Owner signoff, evidence export, and audit retention", reason_requirement: "Governance route and approval required", approval_owner: "Governance owner", safe_next_action: "Add durable governance contract." },
];

const SETTINGS_CONFLICT_POLICIES: &[SettingsConflictPolicy] = &[
    SettingsConflictPolicy { section_key: "company", expected_version: "required", stale_action: "Refresh company profile", conflict_action: "Compare identity fields", redaction_rule: "Tax and authority values stay redacted where restricted" },
    SettingsConflictPolicy { section_key: "operations", expected_version: "required", stale_action: "Refresh defaults", conflict_action: "Compare downstream defaults", redaction_rule: "No restricted values shown" },
    SettingsConflictPolicy { section_key: "loads", expected_version: "required", stale_action: "Refresh guardrails", conflict_action: "Compare override policy", redaction_rule: "Restricted guardrail notes redacted" },
    SettingsConflictPolicy { section_key: "numbering", expected_version: "required", stale_action: "Refresh sequence version", conflict_action: "Compare prefixes and next values", redaction_rule: "Collision details stay safe" },
    SettingsConflictPolicy { section_key: "timezones", expected_version: "required", stale_action: "Refresh calendar policy", conflict_action: "Compare timezone and cutoff fields", redaction_rule: "No restricted values shown" },
    SettingsConflictPolicy { section_key: "documents", expected_version: "required", stale_action: "Refresh document defaults", conflict_action: "Compare template and retention fields", redaction_rule: "Restricted document visibility redacted" },
    SettingsConflictPolicy { section_key: "notifications", expected_version: "required", stale_action: "Refresh notification preferences", conflict_action: "Compare recipient and channel fields", redaction_rule: "Recipient lists summarized" },
    SettingsConflictPolicy { section_key: "compliance", expected_version: "required", stale_action: "Route unavailable", conflict_action: "Blocked until route exists", redaction_rule: "Compliance evidence redacted" },
    SettingsConflictPolicy { section_key: "finance", expected_version: "required", stale_action: "Refresh finance policy", conflict_action: "Compare safe finance summaries", redaction_rule: "Cost, margin, tax, and credit values redacted" },
    SettingsConflictPolicy { section_key: "security", expected_version: "required", stale_action: "Open Security Admin", conflict_action: "Security writes unsupported", redaction_rule: "Security policy details redacted" },
    SettingsConflictPolicy { section_key: "integrations", expected_version: "required", stale_action: "Refresh provider policy", conflict_action: "Compare health and credential references", redaction_rule: "Raw secrets never shown" },
    SettingsConflictPolicy { section_key: "features", expected_version: "required", stale_action: "Refresh feature policy", conflict_action: "Compare module availability", redaction_rule: "Entitlement internals redacted" },
    SettingsConflictPolicy { section_key: "governance", expected_version: "required", stale_action: "Route unavailable", conflict_action: "Blocked until route exists", redaction_rule: "Audit evidence safe summaries only" },
];

const SETTINGS_VISIBLE_STATES: &[SettingsVisibleState] = &[
    SettingsVisibleState { state: "loading", scope: "Workspace", operator_copy: "Loading company settings.", action: "Keep actions unavailable" },
    SettingsVisibleState { state: "empty", scope: "Workspace", operator_copy: "No durable settings were returned.", action: "Show setup-safe empty state" },
    SettingsVisibleState { state: "denied", scope: "Selected section", operator_copy: "Permission is required for this section.", action: "Hide restricted values" },
    SettingsVisibleState { state: "degraded", scope: "Selected section", operator_copy: "Partial settings are available.", action: "Show supported fields and blockers" },
    SettingsVisibleState { state: "validation-failed", scope: "Selected section", operator_copy: "Fix invalid fields before save.", action: "Focus invalid control" },
    SettingsVisibleState { state: "stale", scope: "Selected section", operator_copy: "Refresh before saving newer settings.", action: "Refresh, discard, or compare" },
    SettingsVisibleState { state: "conflict", scope: "Selected section", operator_copy: "A conflicting save was detected.", action: "Compare safe field differences" },
    SettingsVisibleState { state: "unavailable", scope: "Workspace", operator_copy: "Settings are temporarily unavailable.", action: "Retry when service recovers" },
    SettingsVisibleState { state: "unsupported", scope: "Selected section", operator_copy: "This section is intentionally blocked.", action: "Show owner and remediation" },
];

const SETTINGS_BADGE_DETAILS: &[SettingsBadgeDetail] = &[
    SettingsBadgeDetail { status: "Route-backed", source_family: "admin_settings_routes", owner: "Section owner", blocker: "No route blocker", safe_next_action: "Review and save through guarded mutation" },
    SettingsBadgeDetail { status: "Unsupported", source_family: "No mutation route", owner: "Owning module", blocker: "Dedicated route contract required", safe_next_action: "Add schema, permission, audit, and approval support" },
    SettingsBadgeDetail { status: "Read-only", source_family: "Externally owned route", owner: "Security Admin", blocker: "Settings cannot mutate this policy", safe_next_action: "Open owner module" },
    SettingsBadgeDetail { status: "Approval required", source_family: "PATCH /api/admin/settings", owner: "Approver", blocker: "Approval missing", safe_next_action: "Request owner approval" },
    SettingsBadgeDetail { status: "Degraded", source_family: "GET /api/admin/settings", owner: "Support", blocker: "Partial route response", safe_next_action: "Retry or inspect diagnostics" },
    SettingsBadgeDetail { status: "Stale", source_family: "PATCH /api/admin/settings", owner: "Current editor", blocker: "Expected version mismatch", safe_next_action: "Refresh, discard, or compare" },
    SettingsBadgeDetail { status: "Restricted", source_family: "admin_settings redaction", owner: "Restricted data owner", blocker: "Permission required", safe_next_action: "Request restricted permission" },
];

const SETTINGS_AUDIT_TIMELINE_STATES: &[SettingsAuditTimelineState] = &[
    SettingsAuditTimelineState { state: "loading", actor: "Pending route response", timestamp: "Pending", section: "Selected section", changed_fields: "Pending", reason_state: "Pending", approval_state: "Pending", audit_reference: "GET audit", rollback_eligibility: "Unknown until loaded" },
    SettingsAuditTimelineState { state: "empty", actor: "None", timestamp: "No records", section: "Selected section", changed_fields: "None", reason_state: "Not applicable", approval_state: "Not applicable", audit_reference: "No audit rows returned", rollback_eligibility: "Not eligible" },
    SettingsAuditTimelineState { state: "denied", actor: "Redacted", timestamp: "Hidden", section: "Selected section", changed_fields: "Hidden", reason_state: "Hidden", approval_state: "Hidden", audit_reference: "Permission required", rollback_eligibility: "Hidden" },
    SettingsAuditTimelineState { state: "degraded", actor: "Available actor", timestamp: "Available timestamp", section: "Available section", changed_fields: "Safe summary", reason_state: "Reason presence only", approval_state: "Approval summary", audit_reference: "Correlation id when available", rollback_eligibility: "Manual review" },
    SettingsAuditTimelineState { state: "unavailable", actor: "Unavailable", timestamp: "Unavailable", section: "Selected section", changed_fields: "Unavailable", reason_state: "Unavailable", approval_state: "Unavailable", audit_reference: "Audit route unavailable", rollback_eligibility: "Unavailable" },
];

fn selected_settings_section(key: &str) -> SettingsSection {
    SETTINGS_SECTIONS
        .iter()
        .copied()
        .find(|section| section.key == key)
        .unwrap_or(SETTINGS_SECTIONS[0])
}

fn selected_settings_readiness(key: &str) -> SettingsReadinessState {
    SETTINGS_READINESS_STATES
        .iter()
        .copied()
        .find(|state| state.section_key == key)
        .unwrap_or(SETTINGS_READINESS_STATES[0])
}

fn selected_settings_change_preview(key: &str) -> SettingsChangePreview {
    SETTINGS_CHANGE_PREVIEWS
        .iter()
        .copied()
        .find(|preview| preview.section_key == key)
        .unwrap_or(SETTINGS_CHANGE_PREVIEWS[0])
}

fn selected_settings_risk_policy(key: &str) -> SettingsRiskPolicy {
    SETTINGS_RISK_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.section_key == key)
        .unwrap_or(SETTINGS_RISK_POLICIES[0])
}

fn selected_settings_conflict_policy(key: &str) -> SettingsConflictPolicy {
    SETTINGS_CONFLICT_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.section_key == key)
        .unwrap_or(SETTINGS_CONFLICT_POLICIES[0])
}

fn selected_settings_badge_detail(status: &str) -> SettingsBadgeDetail {
    SETTINGS_BADGE_DETAILS
        .iter()
        .copied()
        .find(|detail| detail.status == status)
        .unwrap_or(SETTINGS_BADGE_DETAILS[0])
}

fn settings_section_key_from_query(query: &str) -> &'static str {
    let query = query.trim().trim_start_matches('?');
    for pair in query.split('&') {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        if key == "section" {
            let section = value.trim();
            if let Some(found) = SETTINGS_SECTIONS
                .iter()
                .find(|candidate| candidate.key == section)
            {
                return found.key;
            }
        }
    }
    "company"
}

fn settings_section_url(section_key: &str) -> String {
    format!("/settings?section={section_key}")
}

fn row_state_class(section: &SettingsSection) -> &'static str {
    match section.status {
        "Route-backed" => "settings-section-row route-backed",
        "Unsupported" => "settings-section-row unsupported",
        _ => "settings-section-row",
    }
}

#[component]
pub fn SettingsPage() -> impl IntoView {
    let query = use_query_map();
    let navigate = use_navigate();
    let query_string = create_memo(move |_| query.get().to_query_string());
    let active_section_key =
        create_memo(move |_| settings_section_key_from_query(&query_string.get()));
    let selected = move || selected_settings_section(active_section_key.get());
    let readiness = move || selected_settings_readiness(active_section_key.get());
    let change_preview = move || selected_settings_change_preview(active_section_key.get());
    let risk_policy = move || selected_settings_risk_policy(active_section_key.get());
    let conflict_policy = move || selected_settings_conflict_policy(active_section_key.get());
    let badge_detail = move || selected_settings_badge_detail(selected().status);

    view! {
        <section class="feature-page settings-workspace enterprise-route-shell phase5-route-aligned phase5-finance-admin-route settings-specific-workspace" aria-labelledby="settings-page-title">
            <header class="feature-header enterprise-command-header settings-command-header">
                <div>
                    <span class="eyebrow">"Admin"</span>
                    <h1 id="settings-page-title">"Settings"</h1>
                    <p>"Company operating policy, durable defaults, approvals, and audit evidence."</p>
                </div>
                <div class="settings-command-actions" aria-label="Settings actions">
                    <button type="button" class="secondary-action">"Refresh"</button>
                    <button type="button" class="secondary-action">"Review Audit"</button>
                    <button type="button" class="primary-action" disabled=true>"Save Changes"</button>
                </div>
            </header>

            <section class="enterprise-status-strip settings-summary-strip" aria-label="Settings summary">
                {SUMMARY_METRICS.iter().map(|metric| view! {
                    <article class="settings-summary-card" data-state=metric.state>
                        <span>{metric.label}</span>
                        <strong>{metric.value}</strong>
                    </article>
                }).collect_view()}
            </section>

            <div class="settings-workspace-grid">
                <nav class="settings-section-nav enterprise-saved-view-tabs" aria-label="Settings sections">
                    {SETTINGS_SECTIONS.iter().map(|section| {
                        let section_key = section.key;
                        let section_navigate = navigate.clone();
                        view! {
                        <button
                            type="button"
                            role="tab"
                            class=move || if active_section_key.get() == section_key { "settings-section-tab active" } else { "settings-section-tab" }
                            aria-selected=move || (active_section_key.get() == section_key).to_string()
                            aria-pressed=move || (active_section_key.get() == section_key).to_string()
                            aria-current=move || if active_section_key.get() == section_key { "page" } else { "false" }
                            on:click=move |_| section_navigate(&settings_section_url(section_key), Default::default())
                        >
                            <span class="settings-section-tab-label">{section.label}</span>
                            <span class="settings-section-tab-badge">{section.status}</span>
                        </button>
                    }}).collect_view()}
                </nav>

                <main class="settings-editor-panel" aria-label="Settings editor">
                    <section class="settings-company-profile-form" data-active=move || (active_section_key.get() == "company").to_string() aria-label="Company profile settings">
                        <div class="settings-form-header">
                            <div>
                                <span class="eyebrow">"Company profile"</span>
                                <h2>"Identity and contact settings"</h2>
                                <p>"Fields are company-scoped, version guarded, audited, and redacted where restricted."</p>
                            </div>
                            <div class="settings-form-actions" aria-label="Company profile actions">
                                <button type="button">"Cancel"</button>
                                <button type="button" disabled=true>"Save company profile"</button>
                            </div>
                        </div>
                        <div class="settings-company-field-grid">
                            {COMPANY_PROFILE_FIELDS.iter().map(|field| view! {
                                <label class="settings-company-field" for=format!("settings-company-{}", field.key)>
                                    <span>{field.label}</span>
                                    <input id=format!("settings-company-{}", field.key) type="text" value=field.value readonly=true aria-describedby=format!("settings-company-help-{}", field.key)/>
                                    <small id=format!("settings-company-help-{}", field.key)>
                                        {format!("{} | {} | {}", field.validation, field.permission, field.audit_preview)}
                                    </small>
                                </label>
                            }).collect_view()}
                        </div>
                        <div class="settings-audit-preview" aria-label="Company profile audit preview">
                            <strong>"Audit preview"</strong>
                            <p>"Saving requires permission, CSRF, idempotency, expected version, and reason for legal identity changes."</p>
                        </div>
                    </section>

                    <section class="settings-operating-defaults-form" data-active=move || (active_section_key.get() == "operations").to_string() aria-label="Operating defaults settings">
                        <div class="settings-form-header">
                            <div>
                                <span class="eyebrow">"Operating defaults"</span>
                                <h2>"Load creation and dispatch defaults"</h2>
                                <p>"Defaults are route-backed policy values with downstream impact on loads, rates, tenders, documents, and reporting."</p>
                            </div>
                            <div class="settings-form-actions" aria-label="Operating defaults actions">
                                <button type="button">"Cancel"</button>
                                <button type="button" disabled=true>"Save operating defaults"</button>
                            </div>
                        </div>
                        <div class="settings-company-field-grid settings-operating-default-grid">
                            {OPERATING_DEFAULT_FIELDS.iter().map(|field| view! {
                                <label class="settings-company-field settings-operating-default-field" for=format!("settings-operating-{}", field.key)>
                                    <span>{field.label}</span>
                                    <input id=format!("settings-operating-{}", field.key) type="text" value=field.value readonly=true aria-describedby=format!("settings-operating-help-{}", field.key)/>
                                    <small id=format!("settings-operating-help-{}", field.key)>
                                        {format!("{} | Used by {}", field.validation, field.downstream_use)}
                                    </small>
                                </label>
                            }).collect_view()}
                        </div>
                        <div class="settings-audit-preview" aria-label="Operating defaults audit preview">
                            <strong>"Affected modules"</strong>
                            <p>"Changes require a reason because load creation, tender timing, dispatch planning, rating, documents, and reporting can change immediately."</p>
                        </div>
                    </section>

                    <section class="settings-load-dispatch-rules-form" data-active=move || (active_section_key.get() == "loads").to_string() aria-label="Load and dispatch rules settings">
                        <div class="settings-form-header">
                            <div>
                                <span class="eyebrow">"Load and dispatch rules"</span>
                                <h2>"Creation, dispatch, and closeout guardrails"</h2>
                                <p>"Rules are authoritative server-side settings with affected workflow and override evidence."</p>
                            </div>
                            <div class="settings-form-actions" aria-label="Load and dispatch rule actions">
                                <button type="button">"Cancel"</button>
                                <button type="button" disabled=true>"Save load rules"</button>
                            </div>
                        </div>
                        <div class="settings-rule-list" role="list" aria-label="Load and dispatch rule enforcement">
                            {LOAD_DISPATCH_RULE_FIELDS.iter().map(|rule| view! {
                                <article class="settings-rule-row" role="listitem">
                                    <div>
                                        <strong>{rule.label}</strong>
                                        <span>{rule.key}</span>
                                    </div>
                                    <dl>
                                        <dt>"Enforcement"</dt>
                                        <dd>{rule.enforcement}</dd>
                                        <dt>"Affected modules"</dt>
                                        <dd>{rule.affected_modules}</dd>
                                        <dt>"Safe override"</dt>
                                        <dd>{rule.override_policy}</dd>
                                    </dl>
                                </article>
                            }).collect_view()}
                        </div>
                        <div class="settings-audit-preview" aria-label="Load and dispatch audit preview">
                            <strong>"High-impact rule change"</strong>
                            <p>"Saving requires permission, reason, expected version, audit, and redacted conflict handling."</p>
                        </div>
                    </section>

                    <section class="settings-numbering-form" data-active=move || (active_section_key.get() == "numbering").to_string() aria-label="Numbering and identifier settings">
                        <div class="settings-form-header">
                            <div>
                                <span class="eyebrow">"Numbering and identifiers"</span>
                                <h2>"Sequences, prefixes, and external id policy"</h2>
                                <p>"Numbering changes are version guarded and audited so identifiers cannot drift or duplicate silently."</p>
                            </div>
                            <div class="settings-form-actions" aria-label="Numbering actions">
                                <button type="button">"Cancel"</button>
                                <button type="button" disabled=true>"Save numbering"</button>
                            </div>
                        </div>
                        <div class="settings-rule-list settings-numbering-list" role="list" aria-label="Numbering policy preview">
                            {NUMBERING_FIELDS.iter().map(|field| view! {
                                <article class="settings-rule-row settings-numbering-row" role="listitem">
                                    <div>
                                        <strong>{field.label}</strong>
                                        <span>{field.key}</span>
                                    </div>
                                    <dl>
                                        <dt>"Current"</dt>
                                        <dd>{field.current}</dd>
                                        <dt>"Next value preview"</dt>
                                        <dd>{field.preview}</dd>
                                        <dt>"Collision risk"</dt>
                                        <dd>{field.risk}</dd>
                                    </dl>
                                </article>
                            }).collect_view()}
                        </div>
                        <div class="settings-audit-preview" aria-label="Numbering audit preview">
                            <strong>"Identifier protection"</strong>
                            <p>"Sequence edits require reason, expected version, duplicate/stale handling, and audit evidence."</p>
                        </div>
                    </section>

                    <section class="settings-calendar-policy-form" data-active=move || (active_section_key.get() == "timezones").to_string() aria-label="Timezones calendars and date policy settings">
                        <div class="settings-form-header">
                            <div>
                                <span class="eyebrow">"Timezones and calendars"</span>
                                <h2>"Date, time, cutoff, weekend, and holiday policy"</h2>
                                <p>"Timezone examples show how settings affect appointments, scheduled actions, documents, exports, and audit evidence."</p>
                            </div>
                            <div class="settings-form-actions" aria-label="Calendar policy actions">
                                <button type="button">"Cancel"</button>
                                <button type="button" disabled=true>"Save calendar policy"</button>
                            </div>
                        </div>
                        <div class="settings-rule-list settings-calendar-list" role="list" aria-label="Calendar policy examples">
                            {CALENDAR_POLICY_FIELDS.iter().map(|field| view! {
                                <article class="settings-rule-row settings-calendar-row" role="listitem">
                                    <div>
                                        <strong>{field.label}</strong>
                                        <span>{field.key}</span>
                                    </div>
                                    <dl>
                                        <dt>"Current"</dt>
                                        <dd>{field.value}</dd>
                                        <dt>"Example"</dt>
                                        <dd>{field.example}</dd>
                                        <dt>"Affected workflows"</dt>
                                        <dd>{field.affected_workflows}</dd>
                                    </dl>
                                </article>
                            }).collect_view()}
                        </div>
                        <div class="settings-audit-preview" aria-label="Calendar policy audit preview">
                            <strong>"Deterministic timestamps"</strong>
                            <p>"Calendar changes require expected version, audit, affected-route evidence, and validation before save."</p>
                        </div>
                    </section>

                    <section class="settings-document-defaults-form" data-active=move || (active_section_key.get() == "documents").to_string() aria-label="Document defaults settings">
                        <div class="settings-form-header">
                            <div>
                                <span class="eyebrow">"Document defaults"</span>
                                <h2>"Templates, packets, checklist, retention, and visibility"</h2>
                                <p>"Document defaults affect generated packets, load closeout, exports, retention, and restricted document handling."</p>
                            </div>
                            <div class="settings-form-actions" aria-label="Document defaults actions">
                                <button type="button">"Cancel"</button>
                                <button type="button" disabled=true>"Save document defaults"</button>
                            </div>
                        </div>
                        <div class="settings-rule-list settings-document-defaults-list" role="list" aria-label="Document default policy">
                            {DOCUMENT_DEFAULT_FIELDS.iter().map(|field| view! {
                                <article class="settings-rule-row settings-document-default-row" role="listitem">
                                    <div>
                                        <strong>{field.label}</strong>
                                        <span>{field.key}</span>
                                    </div>
                                    <dl>
                                        <dt>"Current"</dt>
                                        <dd>{field.value}</dd>
                                        <dt>"Validation"</dt>
                                        <dd>{field.validation}</dd>
                                        <dt>"Downstream use"</dt>
                                        <dd>{field.downstream_use}</dd>
                                    </dl>
                                </article>
                            }).collect_view()}
                        </div>
                        <div class="settings-audit-preview" aria-label="Document defaults audit preview">
                            <strong>"Document impact"</strong>
                            <p>"Template and packet defaults require expected version, audit, downstream document evidence, and restricted visibility validation."</p>
                        </div>
                    </section>

                    <section class="settings-notification-preferences-form" data-active=move || (active_section_key.get() == "notifications").to_string() aria-label="Notification preferences settings">
                        <div class="settings-form-header">
                            <div>
                                <span class="eyebrow">"Notification preferences"</span>
                                <h2>"Channels, recipients, suppression, escalation, and digest"</h2>
                                <p>"Notification settings are validated and previewed only; no hidden test sends are triggered from this workspace."</p>
                            </div>
                            <div class="settings-form-actions" aria-label="Notification preference actions">
                                <button type="button">"Cancel"</button>
                                <button type="button" disabled=true>"Save notification preferences"</button>
                            </div>
                        </div>
                        <div class="settings-rule-list settings-notification-list" role="list" aria-label="Notification preference preview">
                            {NOTIFICATION_PREFERENCE_FIELDS.iter().map(|field| view! {
                                <article class="settings-rule-row settings-notification-row" role="listitem">
                                    <div>
                                        <strong>{field.label}</strong>
                                        <span>{field.key}</span>
                                    </div>
                                    <dl>
                                        <dt>"Channel"</dt>
                                        <dd>{field.channel}</dd>
                                        <dt>"Recipients"</dt>
                                        <dd>{field.recipient}</dd>
                                        <dt>"Preview state"</dt>
                                        <dd>{field.preview_state}</dd>
                                    </dl>
                                </article>
                            }).collect_view()}
                        </div>
                        <div class="settings-audit-preview" aria-label="Notification preference audit preview">
                            <strong>"No hidden sends"</strong>
                            <p>"Test notifications stay unavailable until an approved mutation route exists."</p>
                        </div>
                    </section>

                    <section class="settings-compliance-defaults-form" data-active=move || (active_section_key.get() == "compliance").to_string() aria-label="Compliance defaults settings">
                        <div class="settings-form-header">
                            <div>
                                <span class="eyebrow">"Compliance defaults"</span>
                                <h2>"Carrier compliance, retention, legal hold, purge, restricted commodity, and hazmat policy"</h2>
                                <p>"Compliance-impacting settings fail closed and show blockers, restricted values, and safe next actions."</p>
                            </div>
                            <div class="settings-form-actions" aria-label="Compliance default actions">
                                <button type="button">"Cancel"</button>
                                <button type="button" disabled=true>"Save compliance defaults"</button>
                            </div>
                        </div>
                        <div class="settings-rule-list settings-compliance-list" role="list" aria-label="Compliance policy defaults">
                            {COMPLIANCE_DEFAULT_FIELDS.iter().map(|field| view! {
                                <article class="settings-rule-row settings-compliance-row" role="listitem">
                                    <div>
                                        <strong>{field.label}</strong>
                                        <span>{field.key}</span>
                                    </div>
                                    <dl>
                                        <dt>"Policy"</dt>
                                        <dd>{field.policy}</dd>
                                        <dt>"Blocker"</dt>
                                        <dd>{field.blocker}</dd>
                                        <dt>"Safe next action"</dt>
                                        <dd>{field.safe_action}</dd>
                                    </dl>
                                </article>
                            }).collect_view()}
                        </div>
                        <div class="settings-audit-preview" aria-label="Compliance defaults audit preview">
                            <strong>"Compliance approval"</strong>
                            <p>"Compliance-impacting writes require reason, audit, approval evidence where required, and restricted value redaction."</p>
                        </div>
                    </section>

                    <section class="settings-finance-defaults-form" data-active=move || (active_section_key.get() == "finance").to_string() aria-label="Finance defaults settings">
                        <div class="settings-form-header">
                            <div>
                                <span class="eyebrow">"Finance defaults"</span>
                                <h2>"Billing, settlement, cost, margin, credit, currency, and tax policy"</h2>
                                <p>"Restricted finance values stay redacted unless the user has finance/admin permission."</p>
                            </div>
                            <div class="settings-form-actions" aria-label="Finance default actions">
                                <button type="button">"Cancel"</button>
                                <button type="button" disabled=true>"Save finance defaults"</button>
                            </div>
                        </div>
                        <div class="settings-rule-list settings-finance-list" role="list" aria-label="Finance policy defaults">
                            {FINANCE_DEFAULT_FIELDS.iter().map(|field| view! {
                                <article class="settings-rule-row settings-finance-row" role="listitem">
                                    <div>
                                        <strong>{field.label}</strong>
                                        <span>{field.key}</span>
                                    </div>
                                    <dl>
                                        <dt>"Policy"</dt>
                                        <dd>{field.policy}</dd>
                                        <dt>"Visibility"</dt>
                                        <dd>{field.visibility}</dd>
                                        <dt>"Downstream impact"</dt>
                                        <dd>{field.downstream_impact}</dd>
                                    </dl>
                                </article>
                            }).collect_view()}
                        </div>
                        <div class="settings-audit-preview" aria-label="Finance defaults audit preview">
                            <strong>"Restricted finance change"</strong>
                            <p>"Finance-impacting writes require settings permission, finance/admin permission, reason, audit, and redaction of raw restricted values."</p>
                        </div>
                    </section>

                    <section class="settings-security-access-defaults-form" data-active=move || (active_section_key.get() == "security").to_string() aria-label="Security and access defaults settings">
                        <div class="settings-form-header">
                            <div>
                                <span class="eyebrow">"Security and access defaults"</span>
                                <h2>"Security Admin-owned policy references"</h2>
                                <p>"Security-impacting settings are displayed here but mutations remain disabled and owned by Security Admin."</p>
                            </div>
                            <div class="settings-form-actions" aria-label="Security access actions">
                                <button type="button" disabled=true>"Security Admin required"</button>
                            </div>
                        </div>
                        <div class="settings-rule-list settings-security-list" role="list" aria-label="Security policy references">
                            {SECURITY_ACCESS_DEFAULT_FIELDS.iter().map(|field| view! {
                                <article class="settings-rule-row settings-security-row" role="listitem">
                                    <div>
                                        <strong>{field.label}</strong>
                                        <span>{field.key}</span>
                                    </div>
                                    <dl>
                                        <dt>"Policy reference"</dt>
                                        <dd>{field.policy_ref}</dd>
                                        <dt>"Write state"</dt>
                                        <dd>{field.write_state}</dd>
                                        <dt>"Denied behavior"</dt>
                                        <dd>{field.denied_behavior}</dd>
                                    </dl>
                                </article>
                            }).collect_view()}
                        </div>
                        <div class="settings-audit-preview" aria-label="Security defaults audit preview">
                            <strong>"Unsupported writes fail closed"</strong>
                            <p>"Settings can read effective security references, but security mutations require the Security Admin module."</p>
                        </div>
                    </section>

                    <section class="settings-integration-defaults-form" data-active=move || (active_section_key.get() == "integrations").to_string() aria-label="Integration defaults settings">
                        <div class="settings-form-header">
                            <div>
                                <span class="eyebrow">"Integration defaults"</span>
                                <h2>"Provider routing, health, retry, degraded-mode, and credential reference status"</h2>
                                <p>"Provider defaults expose health and redacted credential references, never raw secrets."</p>
                            </div>
                            <div class="settings-form-actions" aria-label="Integration default actions">
                                <button type="button">"Cancel"</button>
                                <button type="button" disabled=true>"Save integration defaults"</button>
                            </div>
                        </div>
                        <div class="settings-rule-list settings-integration-list" role="list" aria-label="Integration defaults">
                            {INTEGRATION_DEFAULT_FIELDS.iter().map(|field| view! {
                                <article class="settings-rule-row settings-integration-row" role="listitem">
                                    <div>
                                        <strong>{field.label}</strong>
                                        <span>{field.key}</span>
                                    </div>
                                    <dl>
                                        <dt>"State"</dt>
                                        <dd>{field.state}</dd>
                                        <dt>"Credential reference"</dt>
                                        <dd>{field.credential_state}</dd>
                                        <dt>"Degraded behavior"</dt>
                                        <dd>{field.degraded_behavior}</dd>
                                    </dl>
                                </article>
                            }).collect_view()}
                        </div>
                        <div class="settings-audit-preview" aria-label="Integration defaults audit preview">
                            <strong>"Secret-safe provider policy"</strong>
                            <p>"Raw secret, token, password, and credential values are rejected; only redacted references are shown."</p>
                        </div>
                    </section>

                    <section class="settings-feature-module-defaults-form" data-active=move || (active_section_key.get() == "features").to_string() aria-label="Features entitlements and module defaults settings">
                        <div class="settings-form-header">
                            <div>
                                <span class="eyebrow">"Features and entitlements"</span>
                                <h2>"Module availability, readiness, ownership, and approval state"</h2>
                                <p>"Module state is explicit and audited; this workspace does not create hidden plan gates or frontend-only enablement."</p>
                            </div>
                            <div class="settings-form-actions" aria-label="Feature module actions">
                                <button type="button">"Cancel"</button>
                                <button type="button" disabled=true>"Save feature defaults"</button>
                            </div>
                        </div>
                        <div class="settings-rule-list settings-feature-list" role="list" aria-label="Feature module defaults">
                            {FEATURE_MODULE_DEFAULT_FIELDS.iter().map(|field| view! {
                                <article class="settings-rule-row settings-feature-row" role="listitem">
                                    <div>
                                        <strong>{field.label}</strong>
                                        <span>{field.key}</span>
                                    </div>
                                    <dl>
                                        <dt>"State"</dt>
                                        <dd>{field.state}</dd>
                                        <dt>"Owner"</dt>
                                        <dd>{field.owner}</dd>
                                        <dt>"Approval"</dt>
                                        <dd>{field.approval}</dd>
                                    </dl>
                                </article>
                            }).collect_view()}
                        </div>
                        <div class="settings-audit-preview" aria-label="Feature module audit preview">
                            <strong>"No hidden gates"</strong>
                            <p>"Feature and module defaults require owner, reason, approval, audit, and rollback policy before write enablement."</p>
                        </div>
                    </section>

                    <section class="settings-governance-panel" data-active=move || (active_section_key.get() == "governance").to_string() aria-label="Governance and audit policy settings">
                        <div class="settings-form-header">
                            <div>
                                <span class="eyebrow">"Governance"</span>
                                <h2>"Owner signoff, audit evidence, retention, and change approval"</h2>
                                <p>"Governance settings stay blocked until durable policy routes exist; the section still shows ownership, blocker, and safe next action."</p>
                            </div>
                            <div class="settings-form-actions" aria-label="Governance actions">
                                <button type="button" disabled=true>"Route contract required"</button>
                            </div>
                        </div>
                        <div class="settings-rule-list" role="list" aria-label="Governance readiness">
                            <article class="settings-rule-row settings-governance-row" role="listitem">
                                <div>
                                    <strong>"Owner signoff policy"</strong>
                                    <span>"owner_signoff_policy"</span>
                                </div>
                                <dl>
                                    <dt>"State"</dt>
                                    <dd>"Blocked"</dd>
                                    <dt>"Required route"</dt>
                                    <dd>"Governance policy mutation route"</dd>
                                    <dt>"Safe next action"</dt>
                                    <dd>"Add durable schema, approvals, and audit export evidence"</dd>
                                </dl>
                            </article>
                        </div>
                        <div class="settings-audit-preview" aria-label="Governance audit preview">
                            <strong>"Governance blocked"</strong>
                            <p>"No governance writes are enabled from this workspace until route-backed contracts, owner signoff, and audit evidence exist."</p>
                        </div>
                    </section>

                    <section class="settings-selected-ux-grid" aria-label="Selected settings workflow">
                        <article class="settings-readiness-panel" data-state=move || readiness().state>
                            <span class="eyebrow">"Save readiness"</span>
                            <h3>{move || readiness().state}</h3>
                            <p>{move || readiness().footer_copy}</p>
                            <div class="settings-save-actions" aria-label="Selected section save actions">
                                <button type="button">"Discard"</button>
                                <button type="button" disabled=move || !readiness().save_enabled>
                                    {move || if readiness().save_enabled { "Review and save" } else { readiness().disabled_reason }}
                                </button>
                            </div>
                        </article>

                        <article class="settings-change-preview-panel" aria-label="Change preview and downstream impact review">
                            <span class="eyebrow">"Change preview"</span>
                            <dl>
                                <dt>"Field"</dt>
                                <dd>{move || change_preview().field}</dd>
                                <dt>"Old value"</dt>
                                <dd>{move || change_preview().old_value}</dd>
                                <dt>"New value"</dt>
                                <dd>{move || change_preview().new_value}</dd>
                                <dt>"Downstream impact"</dt>
                                <dd>{move || change_preview().downstream_impact}</dd>
                                <dt>"Permission"</dt>
                                <dd>{move || change_preview().permission}</dd>
                                <dt>"Approval"</dt>
                                <dd>{move || change_preview().approval}</dd>
                                <dt>"Reason"</dt>
                                <dd>{move || change_preview().reason_state}</dd>
                                <dt>"Audit"</dt>
                                <dd>{move || change_preview().audit_summary}</dd>
                            </dl>
                        </article>

                        <article class="settings-risk-policy-panel" aria-label="Risky change reason and approval">
                            <span class="eyebrow">"Risk and approval"</span>
                            <dl>
                                <dt>"Risk scope"</dt>
                                <dd>{move || risk_policy().risky_scope}</dd>
                                <dt>"Reason requirement"</dt>
                                <dd>{move || risk_policy().reason_requirement}</dd>
                                <dt>"Approval owner"</dt>
                                <dd>{move || risk_policy().approval_owner}</dd>
                                <dt>"Safe next action"</dt>
                                <dd>{move || risk_policy().safe_next_action}</dd>
                            </dl>
                            <label class="settings-reason-field" for="settings-change-reason">
                                <span>"Change reason"</span>
                                <textarea id="settings-change-reason" readonly=true placeholder="Required for risky changes before save"></textarea>
                            </label>
                        </article>

                        <article class="settings-conflict-policy-panel" aria-label="Stale version and conflict resolution">
                            <span class="eyebrow">"Conflict safety"</span>
                            <dl>
                                <dt>"Expected version"</dt>
                                <dd>{move || conflict_policy().expected_version}</dd>
                                <dt>"Stale action"</dt>
                                <dd>{move || conflict_policy().stale_action}</dd>
                                <dt>"Conflict action"</dt>
                                <dd>{move || conflict_policy().conflict_action}</dd>
                                <dt>"Redaction rule"</dt>
                                <dd>{move || conflict_policy().redaction_rule}</dd>
                            </dl>
                            <div class="settings-conflict-actions" aria-label="Conflict actions">
                                <button type="button">"Refresh"</button>
                                <button type="button">"Discard"</button>
                                <button type="button">"Compare"</button>
                            </div>
                        </article>
                    </section>

                    <section class="settings-change-management-console" aria-label="Settings change management console">
                        <div class="settings-form-header">
                            <div>
                                <span class="eyebrow">"Change management"</span>
                                <h2>"Review, approve, apply, and recover"</h2>
                                <p>"Every write stays permissioned, version-checked, audited, redacted, and reversible where policy allows."</p>
                            </div>
                            <div class="settings-form-actions" aria-label="Draft and apply actions">
                                <button type="button">"Save draft"</button>
                                <button type="button">"Discard draft"</button>
                                <button type="button">"Compare changes"</button>
                                <button type="button">"Submit for approval"</button>
                                <button type="button">"Approve"</button>
                                <button type="button">"Reject"</button>
                                <button type="button">"Apply now"</button>
                                <button type="button">"Schedule apply"</button>
                            </div>
                        </div>
                        <div class="settings-management-grid">
                            <article class="settings-management-card" aria-label="Draft state">
                                <strong>"Draft state"</strong>
                                <span>"Unsaved changes"</span>
                                <span>"Draft owner"</span>
                                <span>"Draft age"</span>
                                <span>"Safe next action"</span>
                            </article>
                            <article class="settings-management-card" aria-label="Field validation">
                                <strong>"Field validation"</strong>
                                <span>"Required"</span>
                                <span>"Enum"</span>
                                <span>"Numeric range"</span>
                                <span>"Date and timezone"</span>
                                <span>"Dependency"</span>
                                <span>"Duplicate prevention"</span>
                            </article>
                            <article class="settings-management-card" aria-label="Impact preview">
                                <strong>"Impact preview"</strong>
                                <span>"Affected loads"</span>
                                <span>"Affected customers"</span>
                                <span>"Affected carriers"</span>
                                <span>"Affected invoices"</span>
                                <span>"Affected rates"</span>
                                <span>"Affected documents"</span>
                                <span>"Affected integrations"</span>
                                <span>"Affected permissions"</span>
                            </article>
                            <article class="settings-management-card" aria-label="Approval policy">
                                <strong>"Approval policy"</strong>
                                <span>"No approval"</span>
                                <span>"Reason required"</span>
                                <span>"Manager approval"</span>
                                <span>"Finance approval"</span>
                                <span>"Security approval"</span>
                                <span>"Dual approval"</span>
                                <span>"Emergency override"</span>
                            </article>
                            <article class="settings-management-card" aria-label="Structured reason">
                                <strong>"Structured reason"</strong>
                                <span>"Business reason"</span>
                                <span>"Incident or change ticket"</span>
                                <span>"Effective date"</span>
                                <span>"Affected team"</span>
                                <span>"Rollback note"</span>
                                <span>"Risk acceptance"</span>
                            </article>
                            <article class="settings-management-card" aria-label="Conflict resolution workflow">
                                <strong>"Conflict resolution"</strong>
                                <span>"Expected version"</span>
                                <span>"Stale write"</span>
                                <span>"Policy conflict"</span>
                                <span>"Dependency conflict"</span>
                                <span>"Integration unavailable"</span>
                                <span>"Scheduled overlap"</span>
                                <span>"Environment mismatch"</span>
                            </article>
                            <article class="settings-management-card" aria-label="Rollback workflow">
                                <strong>"Rollback workflow"</strong>
                                <span>"Revert one field"</span>
                                <span>"Revert category"</span>
                                <span>"Revert change set"</span>
                                <span>"Restore prior version"</span>
                                <span>"Rollback scheduled change"</span>
                            </article>
                            <article class="settings-management-card" aria-label="Scheduled changes">
                                <strong>"Scheduled changes"</strong>
                                <span>"Effective date and time"</span>
                                <span>"Timezone aware"</span>
                                <span>"Pending scheduled changes"</span>
                                <span>"Cancel scheduled change"</span>
                                <span>"Collision detection"</span>
                            </article>
                            <article class="settings-management-card" aria-label="Bulk edit workflow">
                                <strong>"Bulk edit"</strong>
                                <span>"Bulk field edit"</span>
                                <span>"Bulk category update"</span>
                                <span>"Preview before apply"</span>
                                <span>"Partial failure summary"</span>
                                <span>"Per-field validation"</span>
                            </article>
                            <article class="settings-management-card" aria-label="Permissioned editing">
                                <strong>"Permissioned editing"</strong>
                                <span>"settings.read"</span>
                                <span>"settings.write"</span>
                                <span>"settings.approve"</span>
                                <span>"settings.security.write"</span>
                                <span>"settings.finance.write"</span>
                                <span>"settings.integration.write"</span>
                                <span>"settings.override"</span>
                            </article>
                            <article class="settings-management-card" aria-label="Sensitive value handling">
                                <strong>"Sensitive values"</strong>
                                <span>"Masked existing values"</span>
                                <span>"Replace secret"</span>
                                <span>"Rotate secret"</span>
                                <span>"Revoke secret"</span>
                                <span>"Configured or not configured"</span>
                                <span>"No secret values in audit"</span>
                            </article>
                            <article class="settings-management-card" aria-label="Environment guards">
                                <strong>"Environment guards"</strong>
                                <span>"Current environment"</span>
                                <span>"Tenant"</span>
                                <span>"Workspace"</span>
                                <span>"Production confirmation"</span>
                                <span>"Sandbox copy blocked"</span>
                            </article>
                        </div>
                    </section>

                    <section class="settings-specialized-write-surfaces" aria-label="Specialized Settings write surfaces">
                        {[
                            ("Integrations", "Endpoint URL, auth method, credential replacement, retry policy, timeout policy, webhook configuration, connection test, pause, resume, disable"),
                            ("Features", "Tenant enable or disable, role-based exposure, staged rollout, dependency checks, kill switch, rollback"),
                            ("Numbering", "Prefix, suffix, next number, padding, uniqueness scope, reserved numbers, collision detection"),
                            ("Documents", "Default templates, required document rules, retention rules, naming conventions, upload constraints, signature requirements"),
                            ("Notifications", "Channel selection, role and team routing, event subscriptions, escalation timing, quiet hours, digest mode"),
                            ("Compliance", "Required checks, hold policies, document retention, audit export policy, jurisdiction rules, exception approval"),
                            ("Finance", "Currency, tax and fee behavior, invoice defaults, payment terms, aging buckets, approval thresholds, write-off tolerance rules"),
                            ("Security", "Session policy, MFA requirements, role defaults, SSO/SAML/OIDC, API token policy, IP allowlist, session revocation"),
                            ("Middleware", "Tenant scoping, RBAC, expected-version enforcement, audit logging, redaction, schema validation, approval policy enforcement, idempotency keys"),
                        ].into_iter().map(|(title, detail)| view! {
                            <article class="settings-management-card">
                                <strong>{title}</strong>
                                <p>{detail}</p>
                            </article>
                        }).collect_view()}
                    </section>

                    <section class="settings-visible-state-grid" aria-label="Settings visible states">
                        {SETTINGS_VISIBLE_STATES.iter().map(|state| view! {
                            <article class="settings-visible-state-card" data-state=state.state>
                                <strong>{state.state}</strong>
                                <span>{state.scope}</span>
                                <p>{state.operator_copy}</p>
                                <small>{state.action}</small>
                            </article>
                        }).collect_view()}
                    </section>

                    <section class="settings-badge-detail-panel" aria-label="Selected status badge detail">
                        <div>
                            <span class="eyebrow">"Status badge detail"</span>
                            <h3>{move || selected().status}</h3>
                        </div>
                        <dl>
                            <dt>"Source family"</dt>
                            <dd>{move || badge_detail().source_family}</dd>
                            <dt>"Owner"</dt>
                            <dd>{move || badge_detail().owner}</dd>
                            <dt>"Blocker"</dt>
                            <dd>{move || badge_detail().blocker}</dd>
                            <dt>"Safe next action"</dt>
                            <dd>{move || badge_detail().safe_next_action}</dd>
                        </dl>
                    </section>

                    <section class="settings-audit-timeline-panel" aria-label="Settings audit timeline">
                        <div class="settings-form-header">
                            <div>
                                <span class="eyebrow">"Audit timeline"</span>
                                <h2>"Recent Settings changes"</h2>
                                <p>"Audit history is company-scoped, permission-filtered, and redacted where restricted."</p>
                            </div>
                            <div class="settings-form-actions" aria-label="Audit timeline actions">
                                <button type="button">"Refresh audit"</button>
                            </div>
                        </div>
                        <div class="settings-audit-timeline-list" role="list" aria-label="Audit timeline states">
                            {SETTINGS_AUDIT_TIMELINE_STATES.iter().map(|event| view! {
                                <article class="settings-audit-timeline-row" data-state=event.state role="listitem">
                                    <strong>{event.state}</strong>
                                    <dl>
                                        <dt>"Actor"</dt>
                                        <dd>{event.actor}</dd>
                                        <dt>"Timestamp"</dt>
                                        <dd>{event.timestamp}</dd>
                                        <dt>"Section"</dt>
                                        <dd>{event.section}</dd>
                                        <dt>"Changed fields"</dt>
                                        <dd>{event.changed_fields}</dd>
                                        <dt>"Reason"</dt>
                                        <dd>{event.reason_state}</dd>
                                        <dt>"Approval"</dt>
                                        <dd>{event.approval_state}</dd>
                                        <dt>"Audit reference"</dt>
                                        <dd>{event.audit_reference}</dd>
                                        <dt>"Rollback"</dt>
                                        <dd>{event.rollback_eligibility}</dd>
                                    </dl>
                                </article>
                            }).collect_view()}
                        </div>
                    </section>

                    <details class="settings-secondary-section-library settings-state-library">
                        <summary>
                            <span>"Workspace states and route contract"</span>
                            <small>"Readiness, permission, validation, and safe next action evidence"</small>
                        </summary>

                    <section class="settings-state-stack" aria-label="Settings workspace states">
                        {SETTINGS_STATES.iter().map(|state| view! {
                            <article class="enterprise-empty-state settings-state-card" data-state=state.state>
                                <strong>{state.title}</strong>
                                <p>{state.detail}</p>
                            </article>
                        }).collect_view()}
                    </section>

                    <section class="settings-section-table-wrap enterprise-work-table-region" aria-label="Settings section status">
                        <table class="enterprise-work-table settings-section-table">
                            <thead>
                                <tr>
                                    <th scope="col">"Section"</th>
                                    <th scope="col">"Source"</th>
                                    <th scope="col">"Permission"</th>
                                    <th scope="col">"Validation"</th>
                                    <th scope="col">"Approval"</th>
                                    <th scope="col">"Safe next action"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {SETTINGS_SECTIONS.iter().map(|section| view! {
                                    <tr class=row_state_class(section) aria-selected=move || (active_section_key.get() == section.key).to_string()>
                                        <th scope="row">{section.label}</th>
                                        <td>{section.source}</td>
                                        <td>{section.permission}</td>
                                        <td>{section.validation}</td>
                                        <td>{section.approval}</td>
                                        <td>{section.next_action}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    </section>
                    </details>
                </main>

                <aside class="settings-inspector enterprise-right-inspector" aria-label="Selected settings inspector">
                    <div class="inspector-header">
                        <span class="eyebrow">"Selected section"</span>
                        <h2>{move || selected().label}</h2>
                        <p class="inspector-guidance">{move || selected().impact}</p>
                    </div>
                    <dl class="inspector-list">
                        <dt>"Owner"</dt>
                        <dd>{move || selected().owner}</dd>
                        <dt>"Source"</dt>
                        <dd>{move || selected().source}</dd>
                        <dt>"Effective value"</dt>
                        <dd>{move || selected().status}</dd>
                        <dt>"Permission state"</dt>
                        <dd>{move || selected().permission}</dd>
                        <dt>"Validation state"</dt>
                        <dd>{move || selected().validation}</dd>
                        <dt>"Last updated"</dt>
                        <dd>{move || selected().updated}</dd>
                        <dt>"Last updated actor"</dt>
                        <dd>{move || selected().actor}</dd>
                        <dt>"Audit reference"</dt>
                        <dd>{move || selected().audit}</dd>
                        <dt>"Approval state"</dt>
                        <dd>{move || selected().approval}</dd>
                        <dt>"Safe next action"</dt>
                        <dd>{move || selected().next_action}</dd>
                    </dl>
                    <details class="enterprise-support-details settings-support-details">
                        <summary>"Support diagnostics"</summary>
                        <p>"Diagnostics stay collapsed and redacted until support-safe observability is available."</p>
                    </details>
                </aside>
            </div>

            <footer class="settings-submit-bar enterprise-submit-bar" aria-label="Settings save readiness">
                <p>{move || readiness().footer_copy}</p>
                <button type="button" disabled=move || !readiness().save_enabled>
                    {move || if readiness().save_enabled { "Review and save selected section" } else { readiness().disabled_reason }}
                </button>
            </footer>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_workspace_defines_enterprise_sections_and_states() {
        for required in [
            "Company",
            "Operations",
            "Loads",
            "Numbering",
            "Timezones",
            "Documents",
            "Notifications",
            "Compliance",
            "Finance",
            "Security",
            "Integrations",
            "Features",
            "Governance",
        ] {
            assert!(
                SETTINGS_SECTIONS.iter().any(|section| section.label == required),
                "missing Settings section {required}"
            );
        }

        for required in [
            "loading",
            "empty",
            "denied",
            "degraded",
            "stale",
            "validation-failed",
            "conflict",
            "unavailable",
        ] {
            assert!(
                SETTINGS_STATES.iter().any(|state| state.state == required),
                "missing Settings state {required}"
            );
        }
    }

    #[test]
    fn settings_workspace_keeps_route_contracts_private_to_code() {
        assert_eq!(SETTINGS_READ_ROUTE, "/api/admin/settings");
        assert_eq!(SETTINGS_AUDIT_ROUTE, "/api/admin/settings/audit");
        assert_eq!(SUMMARY_METRICS.len(), 7);
        assert!(SETTINGS_SECTIONS.iter().any(|section| section.status == "Unsupported"));
        assert!(SETTINGS_SECTIONS.iter().any(|section| section.permission == "Restricted fallback"));
    }

    #[test]
    fn company_profile_form_covers_required_fields_and_redaction() {
        for required in [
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
        ] {
            assert!(
                COMPANY_PROFILE_FIELDS.iter().any(|field| field.key == required),
                "missing company profile field {required}"
            );
        }
        assert!(COMPANY_PROFILE_FIELDS
            .iter()
            .any(|field| field.key == "tax_id_redaction_state" && field.permission == "Restricted"));
    }

    #[test]
    fn operating_defaults_form_covers_policy_defaults_and_impact() {
        for required in [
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
        ] {
            assert!(
                OPERATING_DEFAULT_FIELDS.iter().any(|field| field.key == required),
                "missing operating default field {required}"
            );
        }
        assert!(OPERATING_DEFAULT_FIELDS
            .iter()
            .any(|field| field.downstream_use == "New load creation"));
    }

    #[test]
    fn load_dispatch_rules_cover_guardrails_and_overrides() {
        for required in [
            "require_customer_before_load_creation",
            "require_pickup_dropoff_before_rate_selection",
            "require_carrier_compliance_before_assignment",
            "require_documents_before_load_close",
            "dispatch_hold_requires_reason",
            "credit_hold_blocks_new_loads",
            "prevent_duplicate_load_numbers",
            "manual_override_policy",
            "required_references",
            "cancellation_reason_policy",
            "late_pickup_delivery_escalation_rules",
        ] {
            assert!(
                LOAD_DISPATCH_RULE_FIELDS.iter().any(|field| field.key == required),
                "missing load dispatch rule {required}"
            );
        }
        assert!(LOAD_DISPATCH_RULE_FIELDS
            .iter()
            .any(|field| field.override_policy.contains("reason")));
    }

    #[test]
    fn numbering_form_covers_sequences_identifier_policy_and_collision_handling() {
        for required in [
            "load_prefix",
            "invoice_prefix",
            "carrier_payment_prefix",
            "customer_reference_format",
            "document_packet_naming_rule",
            "external_identifier_policy",
            "manual_number_permission_policy",
            "duplicate_stale_number_handling",
        ] {
            assert!(
                NUMBERING_FIELDS.iter().any(|field| field.key == required),
                "missing numbering field {required}"
            );
        }
        assert!(NUMBERING_FIELDS
            .iter()
            .any(|field| field.risk.contains("duplicates")));
    }

    #[test]
    fn calendar_policy_form_covers_timezone_calendar_and_timestamp_fields() {
        for required in [
            "default_timezone",
            "display_timezone",
            "appointment_timezone_policy",
            "date_format",
            "time_format",
            "cutoff_times",
            "weekend_calendar",
            "holiday_calendar",
            "scheduled_action_timestamp_policy",
        ] {
            assert!(
                CALENDAR_POLICY_FIELDS.iter().any(|field| field.key == required),
                "missing calendar policy field {required}"
            );
        }
        assert!(CALENDAR_POLICY_FIELDS
            .iter()
            .any(|field| field.affected_workflows.contains("audit")));
    }

    #[test]
    fn document_defaults_form_covers_templates_checklists_and_restricted_visibility() {
        for required in [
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
        ] {
            assert!(
                DOCUMENT_DEFAULT_FIELDS.iter().any(|field| field.key == required),
                "missing document default field {required}"
            );
        }
        assert!(DOCUMENT_DEFAULT_FIELDS
            .iter()
            .any(|field| field.downstream_use.contains("compliance")));
    }

    #[test]
    fn notification_preferences_form_covers_channels_suppression_and_escalation() {
        for required in [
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
        ] {
            assert!(
                NOTIFICATION_PREFERENCE_FIELDS.iter().any(|field| field.key == required),
                "missing notification preference field {required}"
            );
        }
        assert!(NOTIFICATION_PREFERENCE_FIELDS
            .iter()
            .all(|field| field.preview_state.contains("only")));
    }

    #[test]
    fn compliance_defaults_form_covers_fail_closed_policies() {
        for required in [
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
        ] {
            assert!(
                COMPLIANCE_DEFAULT_FIELDS.iter().any(|field| field.key == required),
                "missing compliance default field {required}"
            );
        }
        assert!(COMPLIANCE_DEFAULT_FIELDS
            .iter()
            .any(|field| field.blocker.contains("blocked")));
    }
}
