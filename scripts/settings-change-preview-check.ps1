$ErrorActionPreference = "Stop"

$settings = Get-Content -Raw "frontend/src/pages/settings.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"

foreach ($marker in @(
    "SettingsChangePreview",
    "SETTINGS_CHANGE_PREVIEWS",
    "selected_settings_change_preview",
    "settings-change-preview-panel",
    "Change preview",
    "Old value",
    "New value",
    "Downstream impact",
    "Permission",
    "Approval",
    "Reason",
    "Audit",
    "[redacted]",
    "empty preview cannot submit"
)) {
    if ($settings -notmatch [regex]::Escape($marker)) {
        throw "Settings change preview marker missing: $marker"
    }
}

if ($styles -notmatch [regex]::Escape(".settings-change-preview-panel")) {
    throw "Settings change preview style missing"
}

if ($routes -notmatch [regex]::Escape("settings_section_workflow_hardening")) {
    throw "apiroutes.md missing settings_section_workflow_hardening route-doc key"
}

Write-Host "Settings Batch 22 change preview check passed."
