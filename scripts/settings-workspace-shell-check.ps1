$ErrorActionPreference = "Stop"

$requiredFiles = @(
    "settings.md",
    "apiroutes.md",
    "docs/settings-scope-freeze.md",
    "frontend/src/pages/settings.rs"
)

foreach ($file in $requiredFiles) {
    if (-not (Test-Path $file)) {
        throw "Missing required Settings Batch 2 file: $file"
    }
}

$source = Get-Content -Raw "frontend/src/pages/settings.rs"
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"

foreach ($forbidden in @(
    "use crate::page_frame",
    "<FeaturePage",
    "PageSpec {"
)) {
    if ($source -match [regex]::Escape($forbidden)) {
        throw "Settings page still uses the generic scaffold marker: $forbidden"
    }
}

foreach ($marker in @(
    "settings-specific-workspace",
    "settings-command-header",
    "settings-summary-strip",
    "settings-section-nav",
    "settings-editor-panel",
    "settings-inspector",
    "settings-submit-bar",
    "enterprise-route-shell",
    "enterprise-status-strip",
    "enterprise-right-inspector",
    "enterprise-submit-bar",
    "SETTINGS_READ_ROUTE",
    "SETTINGS_AUDIT_ROUTE",
    '"/api/admin/settings"',
    '"/api/admin/settings/audit"',
    "Support diagnostics"
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Settings workspace source missing marker: $marker"
    }
}

foreach ($section in @(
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
    "Governance"
)) {
    if ($source -notmatch [regex]::Escape($section)) {
        throw "Settings workspace missing section: $section"
    }
}

foreach ($state in @(
    "loading",
    "empty",
    "denied",
    "degraded",
    "stale",
    "validation-failed",
    "conflict",
    "unavailable"
)) {
    if ($source -notmatch [regex]::Escape($state)) {
        throw "Settings workspace missing state: $state"
    }
}

foreach ($routeMarker in @(
    'Settings Batch 2 workspace shell route impact',
    'browser route `/settings`',
    'GET /api/admin/settings',
    'GET /api/admin/settings/audit',
    'Settings-specific workspace',
    'section navigation',
    'right inspector',
    'collapsed support diagnostics'
)) {
    if ($routes -notmatch [regex]::Escape($routeMarker)) {
        throw "apiroutes.md missing Batch 2 marker: $routeMarker"
    }
}

foreach ($evidenceMarker in @(
    "Batch 2 Workspace Shell Evidence",
    "settings-specific workspace",
    "summary strip",
    "right inspector",
    "loading",
    "validation-failed",
    "conflict",
    "unavailable"
)) {
    if ($evidence -notmatch [regex]::Escape($evidenceMarker)) {
        throw "Settings evidence missing Batch 2 marker: $evidenceMarker"
    }
}

if ($tracker -match "## Settings Batch 2 - Settings Workspace UI Shell") {
    throw "Settings Batch 2 is still present in settings.md after completion."
}

Write-Host "Settings Batch 2 workspace shell check passed."
