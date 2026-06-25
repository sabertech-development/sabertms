$ErrorActionPreference = "Stop"

$frontend = Get-Content -Raw "frontend/src/pages/reporting.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$backend = Get-Content -Raw "backend/src/api/finance_reports.rs"
$domain = Get-Content -Raw "backend/src/domain/reporting.rs"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    'reporting-run-history-section',
    'reporting_filters_summary',
    'reporting_run_actor_label',
    'reporting_run_duration_label',
    'reporting_failure_label',
    'reporting_run_state_label',
    'rerun_reporting_run',
    'reporting_rerun_route',
    'Rerun'
)) {
    if ($frontend -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 10 frontend run-history marker missing: $marker"
    }
}

foreach ($marker in @(
    '.reporting-run-history-section',
    '.reporting-run-history-list',
    '.reporting-run-history-row'
)) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 10 style marker missing: $marker"
    }
}

foreach ($marker in @(
    '/runs/:run_id/rerun',
    'rerun_finance_report_run',
    'finance_report_mutation_user',
    'fetch_run(db, &company, run_id)',
    'build_report_snapshot',
    'finance_report_rerun',
    'POST /api/finance/reports/runs/:run_id/rerun'
)) {
    if ($backend -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 10 backend rerun marker missing: $marker"
    }
}

foreach ($marker in @(
    'POST /api/finance/reports/runs/:run_id/rerun',
    'finance_report_rerun'
)) {
    if ($domain -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 10 domain marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_10_run_history',
    'POST /api/finance/reports/runs/:run_id/rerun',
    'GET /api/finance/reports/runs/:run_id',
    'GET /api/finance/reports/runs/:run_id/export?format=csv'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 10 marker: $marker"
    }
}

if ($tracker -match '### Task 10 - Make Run History First-Class') {
    throw "Reporting Task 10 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 10 run history check passed."
