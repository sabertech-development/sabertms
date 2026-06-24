$ErrorActionPreference = "Stop"

$settings = Get-Content -Raw "frontend/src/pages/settings.rs"
$api = Get-Content -Raw "backend/src/api/admin_settings.rs"
$domain = Get-Content -Raw "backend/src/domain/settings.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"

foreach ($marker in @(
    "SettingsConflictPolicy",
    "SETTINGS_CONFLICT_POLICIES",
    "selected_settings_conflict_policy",
    "settings-conflict-policy-panel",
    "settings-conflict-actions",
    "Expected version",
    "Stale action",
    "Conflict action",
    "Redaction rule",
    "Refresh",
    "Discard",
    "Compare"
)) {
    if ($settings -notmatch [regex]::Escape($marker)) {
        throw "Settings stale/conflict UX marker missing: $marker"
    }
}

foreach ($marker in @(
    "expected_version",
    "admin_settings_expected_version_required",
    "admin_settings_version_conflict",
    "StatusCode::CONFLICT"
)) {
    if (($api + "`n" + $domain) -notmatch [regex]::Escape($marker)) {
        throw "Settings stale/conflict backend marker missing: $marker"
    }
}

if ($styles -notmatch [regex]::Escape(".settings-conflict-policy-panel")) {
    throw "Settings stale/conflict style missing"
}

if ($routes -notmatch [regex]::Escape("settings_section_workflow_hardening")) {
    throw "apiroutes.md missing settings_section_workflow_hardening route-doc key"
}

Write-Host "Settings Batch 24 stale conflict UX check passed."
