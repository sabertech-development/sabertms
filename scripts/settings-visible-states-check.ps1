$ErrorActionPreference = "Stop"

$settings = Get-Content -Raw "frontend/src/pages/settings.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"

foreach ($marker in @(
    "SettingsVisibleState",
    "SETTINGS_VISIBLE_STATES",
    "settings-visible-state-grid",
    "settings-visible-state-card",
    "loading",
    "empty",
    "denied",
    "degraded",
    "validation-failed",
    "stale",
    "conflict",
    "unavailable",
    "unsupported",
    "Hide restricted values",
    "Refresh, discard, or compare"
)) {
    if ($settings -notmatch [regex]::Escape($marker)) {
        throw "Settings visible state marker missing: $marker"
    }
}

foreach ($marker in @(".settings-visible-state-grid", ".settings-visible-state-card")) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Settings visible state style missing: $marker"
    }
}

if ($routes -notmatch [regex]::Escape("settings_section_workflow_hardening")) {
    throw "apiroutes.md missing settings_section_workflow_hardening route-doc key"
}

Write-Host "Settings Batch 25 visible states check passed."
