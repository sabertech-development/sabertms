$ErrorActionPreference = "Stop"

$settings = Get-Content -Raw "frontend/src/pages/settings.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"

foreach ($marker in @(
    "SettingsBadgeDetail",
    "SETTINGS_BADGE_DETAILS",
    "selected_settings_badge_detail",
    "settings-badge-detail-panel",
    "Status badge detail",
    "Route-backed",
    "Unsupported",
    "Read-only",
    "Approval required",
    "Degraded",
    "Stale",
    "Restricted",
    "Source family",
    "Blocker",
    "Safe next action"
)) {
    if ($settings -notmatch [regex]::Escape($marker)) {
        throw "Settings badge detail marker missing: $marker"
    }
}

if ($styles -notmatch [regex]::Escape(".settings-badge-detail-panel")) {
    throw "Settings badge detail style missing"
}

if ($routes -notmatch [regex]::Escape("settings_section_workflow_hardening")) {
    throw "apiroutes.md missing settings_section_workflow_hardening route-doc key"
}

Write-Host "Settings Batch 26 badge details check passed."
