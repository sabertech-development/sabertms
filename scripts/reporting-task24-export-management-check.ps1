$ErrorActionPreference = "Stop"

function Assert-Contains {
    param(
        [string]$Path,
        [string]$Pattern,
        [string]$Label
    )

    $content = Get-Content -Raw -Path $Path
    if ($content -notmatch [regex]::Escape($Pattern)) {
        throw "Missing ${Label} in ${Path}: ${Pattern}"
    }
}

function Assert-NotContains {
    param(
        [string]$Path,
        [string]$Pattern,
        [string]$Label
    )

    $content = Get-Content -Raw -Path $Path
    if ($content -match [regex]::Escape($Pattern)) {
        throw "Unexpected ${Label} in ${Path}: ${Pattern}"
    }
}

$backend = "backend/src/api/finance_reports.rs"
$domain = "backend/src/domain/reporting.rs"
$smoke = "backend/src/api/mod.rs"
$frontend = "frontend/src/pages/reporting.rs"
$styles = "frontend/styles.css"
$doc = "docs/reporting-export-file-management.md"
$routeDoc = "apiroutes.md"
$tracker = "reporting.md"

foreach ($marker in @(
    '/exports',
    '/exports/:export_id/download',
    '/exports/:export_id/revoke',
    '/exports/:export_id/regenerate',
    'list_finance_report_exports',
    'download_finance_report_export',
    'revoke_finance_report_export',
    'regenerate_finance_report_export',
    'update_finance_report_export_state',
    'report_export_file_json',
    'finance_report_exports_read',
    'finance_report_export_revoked',
    'finance_report_export_regenerated',
    'finance_report_export_management_failed',
    'where id = $1 and company_name = $2 and report_key = $3'
)) {
    Assert-Contains $backend $marker "backend export management marker"
}

foreach ($marker in @(
    'GET /api/finance/reports/exports',
    'GET /api/finance/reports/exports/:export_id/download',
    'POST /api/finance/reports/exports/:export_id/revoke',
    'POST /api/finance/reports/exports/:export_id/regenerate',
    'finance_report_exports_read',
    'finance_report_export_revoked',
    'finance_report_export_regenerated',
    'finance_report_export_not_found',
    'finance_report_export_not_ready',
    'finance_report_export_management_failed'
)) {
    Assert-Contains $domain $marker "domain export management contract"
}

foreach ($marker in @(
    '/api/finance/reports/exports',
    '/api/finance/reports/exports/{id}/download',
    '/api/finance/reports/exports/{id}/revoke',
    '/api/finance/reports/exports/{id}/regenerate'
)) {
    Assert-Contains $smoke $marker "route smoke export management"
}

foreach ($marker in @(
    'ReportingExportFile',
    'ReportingExportsResponse',
    'ReportingExportAction',
    'reporting-exports-panel',
    'Export file management',
    'Download',
    'Revoke',
    'Regenerate',
    'update_reporting_export_file',
    'reporting_exports_route',
    'reporting_export_revoke_route',
    'reporting_export_regenerate_route'
)) {
    Assert-Contains $frontend $marker "frontend export management marker"
}

Assert-Contains $styles '.reporting-exports-panel' "export management styling"

foreach ($marker in @(
    'GET /api/finance/reports/exports',
    'GET /api/finance/reports/exports/:export_id/download',
    'POST /api/finance/reports/exports/:export_id/revoke',
    'POST /api/finance/reports/exports/:export_id/regenerate',
    'file size',
    'expiry timestamp',
    'redaction state',
    'finance_report_export_revoked',
    'finance_report_export_regenerated'
)) {
    Assert-Contains $doc $marker "export management evidence"
}

foreach ($marker in @(
    'reporting_task_24_export_file_management',
    'GET /api/finance/reports/exports',
    'GET /api/finance/reports/exports/:export_id/download',
    'POST /api/finance/reports/exports/:export_id/revoke',
    'POST /api/finance/reports/exports/:export_id/regenerate',
    'docs/reporting-export-file-management.md'
)) {
    Assert-Contains $routeDoc $marker "route documentation"
}

Assert-NotContains $tracker "### Task 24 - Add Export File Management" "completed tracker task"

Write-Host "Reporting Task 24 export management contract passed."
