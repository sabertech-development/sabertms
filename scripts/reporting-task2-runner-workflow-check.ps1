$ErrorActionPreference = "Stop"

$source = Get-Content -Raw "frontend/src/pages/reporting.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    'reporting-runner-workflow',
    'reporting-workflow-step',
    'Report runner workflow',
    'Choose report',
    'Set filters',
    'Run report',
    'Review and export',
    'selected_report.get()',
    'date_from.get()',
    'date_to.get()',
    'run_feedback.get()',
    'selected_run.get()'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 2 workflow marker missing: $marker"
    }
}

foreach ($marker in @(
    '.reporting-runner-workflow',
    '.reporting-workflow-step',
    '@media (max-width: 1180px)',
    '@media (max-width: 720px)'
)) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 2 style marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_2_runner_workflow',
    'browser route `/reporting`',
    'GET /api/finance/reports?include_runs=true',
    'POST /api/finance/reports/:report_key/run',
    'adds no backend route'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 2 marker: $marker"
    }
}

if ($tracker -match '### Task 2 - Make The Report Runner Workflow Obvious') {
    throw "Reporting Task 2 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 2 runner workflow check passed."
