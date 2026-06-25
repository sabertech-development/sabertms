$ErrorActionPreference = "Stop"

$frontend = Get-Content -Raw "frontend/src/pages/reporting.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$backend = Get-Content -Raw "backend/src/api/finance_reports.rs"
$domain = Get-Content -Raw "backend/src/domain/reporting.rs"
$migration = Get-Content -Raw "backend/migrations/0416_finance_report_schedules.sql"
$routes = Get-Content -Raw "apiroutes.md"
$rollback = Get-Content -Raw "docs/migration-rollback-classification.md"
$manifest = Get-Content -Raw "docs/migration-manifest.sha256"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    'ReportingSchedule',
    'reporting-schedules-panel',
    'Scheduled reports',
    'Save Schedule',
    'save_reporting_schedule',
    'toggle_reporting_schedule',
    'delete_reporting_schedule',
    'reporting_schedules_route',
    'reporting_schedule_route'
)) {
    if ($frontend -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 21 frontend schedule marker missing: $marker"
    }
}

if ($styles -notmatch [regex]::Escape('.reporting-schedules-panel')) {
    throw "Reporting Task 21 schedule style marker missing."
}

foreach ($marker in @(
    '/schedules',
    '/schedules/:schedule_id',
    'list_finance_report_schedules',
    'create_finance_report_schedule',
    'update_finance_report_schedule',
    'delete_finance_report_schedule',
    'where id = $1 and company_name = $2 and owner_user_id = $3',
    'finance_report_schedule_created',
    'finance_report_schedule_updated',
    'finance_report_schedule_deleted'
)) {
    if ($backend -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 21 backend schedule marker missing: $marker"
    }
}

foreach ($marker in @(
    'GET /api/finance/reports/schedules',
    'POST /api/finance/reports/schedules',
    'PATCH /api/finance/reports/schedules/:schedule_id',
    'DELETE /api/finance/reports/schedules/:schedule_id',
    'finance_report_schedule_invalid'
)) {
    if ($domain -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 21 domain marker missing: $marker"
    }
}

foreach ($marker in @(
    'create table if not exists finance_report_schedules',
    'company_name text not null',
    'owner_user_id uuid not null',
    'recurrence text not null',
    'timezone text not null default',
    'recipients jsonb not null',
    'finance_report_schedules_company_next_run_idx'
)) {
    if ($migration -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 21 migration marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_21_scheduled_reports',
    'GET /api/finance/reports/schedules',
    'PATCH /api/finance/reports/schedules/:schedule_id',
    'backend/migrations/0416_finance_report_schedules.sql'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 21 marker: $marker"
    }
}

if ($rollback -notmatch [regex]::Escape('0416_finance_report_schedules.sql')) {
    throw "Rollback classification missing Reporting Task 21 migration."
}

if ($manifest -notmatch [regex]::Escape('backend/migrations/0416_finance_report_schedules.sql')) {
    throw "Migration manifest missing Reporting Task 21 migration hash."
}

if ($tracker -match '### Task 21 - Add Scheduled Reports') {
    throw "Reporting Task 21 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 21 schedules check passed."
