$ErrorActionPreference = "Stop"

$frontend = Get-Content -Raw "frontend/src/pages/reporting.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$backend = Get-Content -Raw "backend/src/api/finance_reports.rs"
$domain = Get-Content -Raw "backend/src/domain/reporting.rs"
$migration = Get-Content -Raw "backend/migrations/0415_finance_report_presets.sql"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"
$rollback = Get-Content -Raw "docs/migration-rollback-classification.md"
$manifest = Get-Content -Raw "docs/migration-manifest.sha256"

foreach ($marker in @(
    'ReportingPreset',
    'reporting-presets-panel',
    'Saved report presets',
    'Save Preset',
    'apply_reporting_preset',
    'delete_reporting_preset',
    'reporting_presets_route',
    'reporting_preset_route'
)) {
    if ($frontend -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 9 frontend preset marker missing: $marker"
    }
}

foreach ($marker in @(
    '.reporting-presets-panel',
    '.reporting-preset-save-row',
    '.reporting-presets-list',
    '.reporting-preset-row'
)) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 9 preset style marker missing: $marker"
    }
}

foreach ($marker in @(
    '/presets',
    '/presets/:preset_id',
    'list_finance_report_presets',
    'create_finance_report_preset',
    'update_finance_report_preset',
    'delete_finance_report_preset',
    'company_name = $1 and (owner_user_id = $2 or shared = true)',
    'where id = $1 and company_name = $2 and owner_user_id = $3',
    'finance_report_preset_created',
    'finance_report_preset_updated',
    'finance_report_preset_deleted'
)) {
    if ($backend -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 9 backend preset marker missing: $marker"
    }
}

foreach ($marker in @(
    'GET /api/finance/reports/presets',
    'POST /api/finance/reports/presets',
    'PATCH /api/finance/reports/presets/:preset_id',
    'DELETE /api/finance/reports/presets/:preset_id',
    'finance_report_preset_invalid',
    'finance_report_preset_not_found'
)) {
    if ($domain -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 9 domain contract marker missing: $marker"
    }
}

foreach ($marker in @(
    'create table if not exists finance_report_presets',
    'company_name text not null',
    'owner_user_id uuid not null',
    'shared boolean not null default false',
    'last_used_at timestamptz',
    'finance_report_presets_company_owner_name_uidx',
    'finance_report_presets_company_visible_idx'
)) {
    if ($migration -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 9 migration marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_9_saved_presets',
    'GET /api/finance/reports/presets',
    'POST /api/finance/reports/presets',
    'PATCH /api/finance/reports/presets/:preset_id',
    'DELETE /api/finance/reports/presets/:preset_id'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 9 marker: $marker"
    }
}

if ($rollback -notmatch [regex]::Escape('0415_finance_report_presets.sql')) {
    throw "Rollback classification missing Reporting Task 9 migration."
}

if ($manifest -notmatch [regex]::Escape('backend/migrations/0415_finance_report_presets.sql')) {
    throw "Migration manifest missing Reporting Task 9 migration hash."
}

if ($tracker -match '### Task 9 - Add Saved Report Presets') {
    throw "Reporting Task 9 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 9 saved presets check passed."
