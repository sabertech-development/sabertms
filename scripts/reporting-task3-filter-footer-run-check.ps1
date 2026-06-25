$ErrorActionPreference = "Stop"

$source = Get-Content -Raw "frontend/src/pages/reporting.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    'reporting-filter-footer',
    'Report filter actions',
    'reporting-run-disabled-reason',
    'reporting-filter-actions',
    'Reset',
    'Save Preset',
    'Run Report',
    'Export Selected',
    'run_feedback.get()',
    'disabled=run_disabled',
    'on:click=run_report'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 3 filter footer marker missing: $marker"
    }
}

$headerPrefix = $source.Split('<section class="reporting-runner-workflow"')[0]
if ($headerPrefix -match [regex]::Escape('on:click=run_report')) {
    throw "Reporting Task 3 failed: header still owns Run Report action."
}

foreach ($marker in @(
    '.reporting-filter-footer',
    '.reporting-run-disabled-reason',
    '.reporting-filter-actions'
)) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 3 style marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_3_filter_footer_run_action',
    'POST /api/finance/reports/:report_key/run',
    'GET /api/finance/reports/runs/:run_id/export?format=csv',
    'adds no backend route'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 3 marker: $marker"
    }
}

if ($tracker -match '### Task 3 - Move Run Report Into The Filter Workflow') {
    throw "Reporting Task 3 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 3 filter footer run check passed."
