$ErrorActionPreference = "Stop"

$requiredFiles = @(
    "settings.md",
    "apiroutes.md",
    "docs/settings-scope-freeze.md",
    "frontend/src/pages/settings.rs",
    "backend/src/domain/settings.rs"
)

foreach ($file in $requiredFiles) {
    if (-not (Test-Path $file)) {
        throw "Missing required Settings Batch 4 file: $file"
    }
}

$frontend = Get-Content -Raw "frontend/src/pages/settings.rs"
$domain = Get-Content -Raw "backend/src/domain/settings.rs"
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"

foreach ($field in @(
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
    "accessorial_policy_ref"
)) {
    foreach ($source in @($frontend, $domain)) {
        if ($source -notmatch [regex]::Escape($field)) {
            throw "Missing operating defaults field marker: $field"
        }
    }
}

foreach ($marker in @(
    "settings-operating-defaults-form",
    "Save operating defaults",
    "Affected modules",
    "load creation",
    "tender timing",
    "dispatch planning",
    "rating",
    "documents",
    "reporting"
)) {
    if ($frontend -notmatch [regex]::Escape($marker)) {
        throw "Settings frontend missing operating defaults marker: $marker"
    }
}

foreach ($marker in @(
    '"operating_defaults"',
    "validate_operating_default_values",
    "admin_settings_invalid_operating_defaults",
    "valid_policy_ref",
    "default_mode",
    "default_equipment_type",
    "default_currency",
    "default_tender_expiration_minutes",
    "admin_settings_risky_change_reason_required"
)) {
    if ($domain -notmatch [regex]::Escape($marker)) {
        throw "Settings domain missing operating defaults marker: $marker"
    }
}

foreach ($marker in @(
    "Settings Batch 4 operating defaults route impact",
    "GET /api/admin/settings/operating-defaults",
    "PATCH /api/admin/settings",
    "section=operating_defaults",
    "admin_settings_invalid_operating_defaults",
    "load creation defaults"
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Batch 4 marker: $marker"
    }
}

foreach ($marker in @(
    "Batch 4 Operating Defaults Evidence",
    "operating defaults form",
    "GET /api/admin/settings/operating-defaults",
    "admin_settings_invalid_operating_defaults",
    "load creation defaults"
)) {
    if ($evidence -notmatch [regex]::Escape($marker)) {
        throw "Settings evidence missing Batch 4 marker: $marker"
    }
}

if ($tracker -match "## Settings Batch 4 - Operating Defaults") {
    throw "Settings Batch 4 is still present in settings.md after completion."
}

Write-Host "Settings Batch 4 operating defaults check passed."
