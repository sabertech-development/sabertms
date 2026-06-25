$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "finance_report_incomplete_source_boundary",
      "report_crosses_incomplete_source_boundary",
      "report_freshness_policy_json",
      "report_run_freshness_json",
      "accounting_cutoff",
      "source_refresh_timestamp",
      "closed_period_status",
      "period_lock_rules",
      "crosses_closed_period_boundary"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "Data Freshness",
      "reporting-freshness-panel",
      "reporting_freshness_rows",
      "Accounting cutoff",
      "Source refresh",
      "Closed period",
      "Lock rules",
      "finance_report_incomplete_source_boundary"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_report_incomplete_source_boundary",
      "source_refresh_timestamp",
      "accounting_cutoff",
      "closed_period_status",
      "period_lock_rules",
      "freshness"
    )
  },
  @{
    Path = "docs/reporting-data-freshness-cutoff.md"
    Patterns = @(
      "accounting_cutoff",
      "source_refresh_timestamp",
      "closed_period_status",
      "finance_report_incomplete_source_boundary",
      "reporting_task_32_data_freshness_cutoff"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_32_data_freshness_cutoff",
      "POST /api/finance/reports/:report_key/run",
      "GET /api/finance/reports/runs/:run_id",
      "finance_report_incomplete_source_boundary"
    )
  }
)

foreach ($check in $checks) {
  if (!(Test-Path $check.Path)) {
    throw "Missing expected file $($check.Path)"
  }
  $content = Get-Content $check.Path -Raw
  foreach ($pattern in $check.Patterns) {
    if ($content -notmatch [regex]::Escape($pattern)) {
      throw "Missing pattern '$pattern' in $($check.Path)"
    }
  }
}

$tracker = Get-Content "reporting.md" -Raw
if ($tracker -match "Task 32 - Add Data Freshness And Cutoff Handling") {
  throw "Task 32 still present in reporting.md"
}
if ($tracker -notmatch "Task 33 - Add Print And PDF Layout QA") {
  throw "Task 33 should remain in reporting.md"
}

Write-Host "Reporting Task 32 data freshness and cutoff targeted checks passed."
