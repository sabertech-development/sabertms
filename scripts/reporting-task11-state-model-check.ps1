$ErrorActionPreference = "Stop"

$source = Get-Content -Raw "frontend/src/pages/reporting.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    'reporting-state-model',
    'Report run state model',
    'reporting_workspace_state_label',
    'reporting_workspace_state_action',
    'reporting_run_state_label',
    'reporting_run_retained',
    'Ready',
    'Missing Required Filters',
    'Permission Denied',
    'Export Restricted',
    'Running',
    'Failed',
    'Complete',
    'Expired',
    'Retained'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 11 state marker missing: $marker"
    }
}

foreach ($marker in @(
    '.reporting-state-model',
    '.reporting-state-model strong',
    '.reporting-state-model ul',
    '.reporting-state-model li'
)) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 11 style marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_11_state_model',
    'POST /api/finance/reports/:report_key/run',
    'GET /api/finance/reports/runs/:run_id',
    'POST /api/finance/reports/runs/:run_id/rerun'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 11 marker: $marker"
    }
}

if ($tracker -match '### Task 11 - Add Clear Report Run State Model') {
    throw "Reporting Task 11 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 11 state model check passed."
