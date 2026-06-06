Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Assert-Contains {
    param([string]$Path, [string]$Needle, [string]$Label)
    $content = Get-Content -Raw -LiteralPath $Path
    if (-not $content.Contains($Needle)) {
        throw "Missing $Label in ${Path}: $Needle"
    }
}

$backend = 'backend/src/api/customers.rs'
$frontend = 'frontend/src/pages/customers.rs'
$migration = 'backend/migrations/0238_customer_holiday_calendar_imports.sql'
$routeDocs = 'docs/customers-route-documentation.md'
$apiRoutes = 'apiroutes.md'
$featureDoc = 'docs/customers-holiday-calendar-import.md'
$rollback = 'docs/migration-rollback-classification.md'
$manifest = 'docs/migration-manifest.sha256'

foreach ($path in @($backend, $frontend, $migration, $routeDocs, $apiRoutes, $featureDoc, $rollback, $manifest)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required artifact: $path" }
}

foreach ($needle in @(
    '/:id/holiday-calendar-import/preview',
    '/:id/holiday-calendar-import',
    'preview_customer_holiday_calendar_import',
    'execute_customer_holiday_calendar_import',
    'CustomerHolidayCalendarImportRequest',
    'CustomerHolidayCalendarImportEntryRequest',
    'CustomerHolidayCalendarImportPreview',
    'CustomerHolidayCalendarImportResponse',
    'validate_customer_holiday_calendar_import_request',
    'apply_customer_holiday_calendar_import',
    'insert_customer_holiday_calendar_import_run',
    'write_customer_holiday_calendar_import_audit',
    'customer_holiday_calendar_import_audit_event',
    'customer_holiday_calendar_import_preview',
    'customer_holiday_calendar_import_execute',
    'customer_holiday_calendar_import_preview_failed',
    'customer_holiday_calendar_import_failed',
    'customer_holiday_calendar_import_audit_failed',
    'missing_customer_holiday_calendar_import_timezone',
    'invalid_customer_holiday_calendar_import_timezone',
    'invalid_customer_holiday_calendar_import_date',
    'duplicate_customer_holiday_calendar_import_date',
    'customer_holiday_calendar_timezone_conflict',
    'customer_holiday_calendar_inactive',
    'customer_holiday_calendar_location_not_found',
    'too_many_customer_holiday_calendar_import_rows',
    'holiday_dates',
    'customer and location holidays',
    'Preview changes before import',
    'Audit imported calendar changes'
)) { Assert-Contains $backend $needle 'backend holiday calendar import contract' }

foreach ($needle in @(
    'create table if not exists customer_holiday_calendar_imports',
    'accepted_count integer not null default 0',
    'rejected_count integer not null default 0',
    'duplicate_count integer not null default 0',
    'timezone_conflict_count integer not null default 0',
    'inactive_count integer not null default 0',
    'preview_payload jsonb not null default',
    'applied_calendar_ids uuid[] not null default',
    'customer_holiday_calendar_imports_status_check',
    'idx_customer_holiday_calendar_imports_customer',
    'idx_customer_holiday_calendar_imports_actor'
)) { Assert-Contains $migration $needle 'migration holiday calendar import contract' }

foreach ($needle in @(
    'holiday_calendar_import',
    'CustomerHolidayCalendarImportPreview',
    'customer_holiday_calendar_import_table_rows',
    'Holiday Import',
    'customer_holiday_calendar_import_state_label',
    'customer_holiday_calendar_import_failed'
)) { Assert-Contains $frontend $needle 'frontend holiday calendar import contract' }

foreach ($path in @($routeDocs, $apiRoutes, $featureDoc)) {
    foreach ($needle in @(
        'holiday-calendar-import',
        'customer_holiday_calendar_import',
        'customer and location holidays',
        'duplicate dates',
        'invalid dates',
        'timezone conflicts',
        'inactive calendars',
        'Preview changes before import',
        'Audit imported calendar changes',
        'customer_holiday_calendar_import_execute'
    )) { Assert-Contains $path $needle 'documentation holiday calendar import contract' }
}

Assert-Contains $rollback '0238_customer_holiday_calendar_imports.sql' 'rollback classification'
Assert-Contains $manifest '0238_customer_holiday_calendar_imports.sql' 'migration manifest'

Write-Output 'Customers holiday calendar import contract passed.'
