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
$doc = "docs/reporting-long-running-run-policy.md"
$routeDoc = "apiroutes.md"
$tracker = "reporting.md"

foreach ($marker in @(
    '/runs/:run_id/cancel',
    'cancel_finance_report_run',
    'finance_report_cancel',
    'finance_report_cancel_failed',
    'report_run_progress_json',
    'report_run_cancellation_state',
    '"queued"',
    '"running"',
    '"canceling"',
    '"timed_out"',
    '"cancelled"',
    'Report run was cancelled before delivery.',
    'where id = $1 and company_name = $2 and report_key = $3'
)) {
    Assert-Contains $backend $marker "backend long-running marker"
}

foreach ($marker in @(
    'POST /api/finance/reports/runs/:run_id/cancel',
    'finance_report_cancel',
    'finance_report_cancel_failed',
    '"canceling"',
    '"timed_out"',
    '("running", "timed_out")'
)) {
    Assert-Contains $domain $marker "domain long-running contract"
}

Assert-Contains $smoke '/api/finance/reports/runs/{id}/cancel' "route smoke cancel entry"

foreach ($marker in @(
    'progress: Value',
    'Cancel Run',
    'cancel_reporting_run',
    'reporting_cancel_route',
    'reporting_run_progress_label',
    'reporting_run_cancel_supported',
    'Canceling',
    'Timed out',
    'finance_report_cancel_failed'
)) {
    Assert-Contains $frontend $marker "frontend long-running marker"
}

foreach ($marker in @(
    'queued',
    'running',
    'canceling',
    'canceled',
    'timed_out',
    'failed',
    'completed',
    'POST /api/finance/reports/runs/:run_id/cancel',
    'finance_report_cancel',
    'never SQL, stack traces'
)) {
    Assert-Contains $doc $marker "long-running policy evidence"
}

foreach ($marker in @(
    'reporting_task_23_long_running_reports',
    'POST /api/finance/reports/runs/:run_id/cancel',
    'GET /api/finance/reports/runs/:run_id',
    'POST /api/finance/reports/runs/:run_id/rerun',
    'docs/reporting-long-running-run-policy.md',
    'finance_report_cancel'
)) {
    Assert-Contains $routeDoc $marker "route documentation"
}

Assert-NotContains $tracker "### Task 23 - Improve Long-Running Report UX" "completed tracker task"

Write-Host "Reporting Task 23 long-running report contract passed."
