$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      '"/runs/:run_id/retry", post\(retry_finance_report_run\)',
      '"/runs/:run_id/error-summary", get\(get_finance_report_run_error_summary\)',
      'finance_report_retry_not_allowed',
      'finance_report_error_summary_unavailable',
      'finance_report_retry',
      'finance_report_error_summary_read',
      'idempotency_key\(&headers\)',
      'report_run_error_summary_json',
      'report_support_id'
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      'Retry',
      'Rerun With Same Filters',
      'Edit Filters',
      'Contact Support',
      'Copy Support ID',
      'Download Safe Error Summary',
      'reporting_retry_route',
      'reporting_error_summary_route',
      'REPORTING_IDEMPOTENCY_HEADER',
      'reporting_recovery_idempotency_key'
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      'POST /api/finance/reports/runs/:run_id/retry',
      'GET /api/finance/reports/runs/:run_id/error-summary',
      'finance_report_retry',
      'finance_report_error_summary_read',
      'finance_report_retry_not_allowed',
      'finance_report_error_summary_unavailable'
    )
  },
  @{
    Path = "docs/reporting-failure-recovery-actions.md"
    Patterns = @(
      'POST /api/finance/reports/runs/:run_id/retry',
      'GET /api/finance/reports/runs/:run_id/error-summary',
      'idempotency-key',
      'support ID'
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      'reporting_task_31_failure_recovery',
      'POST /api/finance/reports/runs/:run_id/retry',
      'GET /api/finance/reports/runs/:run_id/error-summary'
    )
  }
)

foreach ($check in $checks) {
  if (!(Test-Path $check.Path)) {
    throw "Missing expected file $($check.Path)"
  }
  $content = Get-Content $check.Path -Raw
  foreach ($pattern in $check.Patterns) {
    if ($content -notmatch $pattern) {
      throw "Missing pattern '$pattern' in $($check.Path)"
    }
  }
}

$tracker = Get-Content "reporting.md" -Raw
if ($tracker -match "Task 31 - Add Failure Recovery Actions") {
  throw "Task 31 still present in reporting.md"
}
if ($tracker -notmatch "Task 32 - Add Data Freshness And Cutoff Handling") {
  throw "Task 32 should remain in reporting.md"
}

Write-Host "Reporting Task 31 failure recovery targeted checks passed."
