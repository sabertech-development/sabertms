$ErrorActionPreference = "Stop"

$source = Get-Content -Raw "frontend/src/pages/reporting.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    'export_review_confirmed',
    'reporting-export-preview',
    'Export preview before download',
    'Mark Preview Reviewed',
    'reporting_snapshot_columns',
    'reporting_export_risk_label',
    'Review the selected run before exporting',
    '!export_review_confirmed.get()',
    'aria-disabled=move || disabled().to_string()'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 19 export preview marker missing: $marker"
    }
}

if ($styles -notmatch [regex]::Escape('.reporting-export-preview')) {
    throw "Reporting Task 19 style marker missing."
}

foreach ($marker in @(
    'reporting_task_19_export_preview',
    'GET /api/finance/reports/runs/:run_id/export?format=csv',
    'adds no backend route'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 19 marker: $marker"
    }
}

if ($tracker -match '### Task 19 - Add Preview Before Export') {
    throw "Reporting Task 19 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 19 export preview check passed."
