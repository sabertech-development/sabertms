$ErrorActionPreference = "Stop"

$settings = Get-Content -Raw "frontend/src/pages/settings.rs"
$api = Get-Content -Raw "backend/src/api/admin_settings.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"

foreach ($marker in @(
    "SettingsAuditTimelineState",
    "SETTINGS_AUDIT_TIMELINE_STATES",
    "settings-audit-timeline-panel",
    "settings-audit-timeline-list",
    "settings-audit-timeline-row",
    "Audit timeline",
    "Recent Settings changes",
    "Actor",
    "Timestamp",
    "Changed fields",
    "Rollback",
    "redacted where restricted"
)) {
    if ($settings -notmatch [regex]::Escape($marker)) {
        throw "Settings audit timeline marker missing: $marker"
    }
}

foreach ($marker in @(
    'route("/audit", get(list_admin_settings_audit))',
    "list_admin_settings_audit",
    "admin_tenant_settings_audit",
    "redact_admin_settings_audit_event",
    "GET /api/admin/settings/audit"
)) {
    if (($api + "`n" + $routes) -notmatch [regex]::Escape($marker)) {
        throw "Settings audit timeline API/docs marker missing: $marker"
    }
}

foreach ($marker in @(".settings-audit-timeline-panel", ".settings-audit-timeline-row")) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Settings audit timeline style missing: $marker"
    }
}

if ($routes -notmatch [regex]::Escape("settings_section_workflow_hardening")) {
    throw "apiroutes.md missing settings_section_workflow_hardening route-doc key"
}

Write-Host "Settings Batch 28 audit timeline check passed."
