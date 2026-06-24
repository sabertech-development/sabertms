$ErrorActionPreference = "Stop"

$settings = Get-Content -Raw "frontend/src/pages/settings.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"

foreach ($marker in @(
    "SettingsReadinessState",
    "SETTINGS_READINESS_STATES",
    "selected_settings_readiness",
    "settings-readiness-panel",
    "settings-save-actions",
    "unchanged",
    "changed",
    "invalid",
    "approval-required",
    "stale",
    "saving",
    "saved",
    "failed",
    "denied",
    "unsupported",
    "disabled_reason",
    "save_enabled",
    "Discard",
    "Review and save selected section"
)) {
    if ($settings -notmatch [regex]::Escape($marker)) {
        throw "Settings dirty/save readiness marker missing: $marker"
    }
}

foreach ($marker in @(
    ".settings-readiness-panel",
    ".settings-save-actions"
)) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Settings dirty/save readiness style missing: $marker"
    }
}

if ($routes -notmatch [regex]::Escape("settings_section_workflow_hardening")) {
    throw "apiroutes.md missing settings_section_workflow_hardening route-doc key"
}

Write-Host "Settings Batch 21 dirty save readiness check passed."
