$ErrorActionPreference = "Stop"

$settings = Get-Content -Raw "frontend/src/pages/settings.rs"
$domain = Get-Content -Raw "backend/src/domain/settings.rs"
$api = Get-Content -Raw "backend/src/api/admin_settings.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"

foreach ($marker in @(
    "SettingsRiskPolicy",
    "SETTINGS_RISK_POLICIES",
    "selected_settings_risk_policy",
    "settings-risk-policy-panel",
    "settings-change-reason",
    "Reason requirement",
    "Approval owner",
    "Non-empty reason before save",
    "Reason and approval required",
    "Finance owner",
    "Security owner",
    "Integration owner",
    "Product operations",
    "Governance owner"
)) {
    if ($settings -notmatch [regex]::Escape($marker)) {
        throw "Settings risky approval marker missing: $marker"
    }
}

foreach ($marker in @(
    "patch_requires_reason",
    "reason_missing",
    "admin_settings_risky_change_reason_required"
)) {
    if ($domain -notmatch [regex]::Escape($marker)) {
        throw "Settings risky backend marker missing: $marker"
    }
}

foreach ($marker in @("reason", "changed_fields", "PATCH /api/admin/settings")) {
    if ($api -notmatch [regex]::Escape($marker)) {
        throw "Settings risky API marker missing: $marker"
    }
}

if ($styles -notmatch [regex]::Escape(".settings-risk-policy-panel")) {
    throw "Settings risky approval style missing"
}

if ($routes -notmatch [regex]::Escape("settings_section_workflow_hardening")) {
    throw "apiroutes.md missing settings_section_workflow_hardening route-doc key"
}

Write-Host "Settings Batch 23 risky approval check passed."
