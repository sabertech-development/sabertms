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
        throw "Missing required Settings Batch 7 file: $file"
    }
}

$frontend = Get-Content -Raw "frontend/src/pages/settings.rs"
$domain = Get-Content -Raw "backend/src/domain/settings.rs"
$routes = Get-Content -Raw "apiroutes.md"
$evidence = Get-Content -Raw "docs/settings-scope-freeze.md"
$tracker = Get-Content -Raw "settings.md"

$fields = @(
    "default_timezone",
    "display_timezone",
    "appointment_timezone_policy",
    "date_format",
    "time_format",
    "cutoff_times",
    "weekend_calendar",
    "holiday_calendar",
    "scheduled_action_timestamp_policy"
)

foreach ($field in $fields) {
    foreach ($source in @($frontend, $domain)) {
        if ($source -notmatch [regex]::Escape($field)) {
            throw "Missing calendar policy marker: $field"
        }
    }
}

foreach ($marker in @(
    "settings-calendar-policy-form",
    "Save calendar policy",
    "Timezone examples",
    "Affected workflows",
    "Deterministic timestamps",
    "affected-route evidence"
)) {
    if ($frontend -notmatch [regex]::Escape($marker)) {
        throw "Settings frontend missing calendar marker: $marker"
    }
}

foreach ($marker in @(
    "validate_calendar_policy_values",
    "valid_cutoff_times",
    "valid_weekend_calendar",
    "valid_holiday_calendar",
    "admin_settings_invalid_calendar_policy",
    "admin_settings_invalid_timezone"
)) {
    if ($domain -notmatch [regex]::Escape($marker)) {
        throw "Settings domain missing calendar marker: $marker"
    }
}

foreach ($marker in @(
    "Settings Batch 7 calendar policy route impact",
    "GET /api/admin/settings/timezones",
    "PATCH /api/admin/settings",
    "section=timezones",
    "admin_settings_invalid_calendar_policy",
    "appointment timezone policy"
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Batch 7 marker: $marker"
    }
}

foreach ($marker in @(
    "Batch 7 Timezones Calendars And Date Policy Evidence",
    "GET /api/admin/settings/timezones",
    "admin_settings_invalid_calendar_policy",
    "cutoff times",
    "holiday calendar"
)) {
    if ($evidence -notmatch [regex]::Escape($marker)) {
        throw "Settings evidence missing Batch 7 marker: $marker"
    }
}

if ($tracker -match "## Settings Batch 7 - Timezones, Calendars, And Date Policy") {
    throw "Settings Batch 7 is still present in settings.md after completion."
}

Write-Host "Settings Batch 7 calendar policy check passed."
