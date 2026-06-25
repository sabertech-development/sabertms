$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/data-quality", get(get_accounting_data_quality)',
      "finance_accounting_data_quality_contract_context",
      "finance_accounting_data_quality_diagnostic_restricted",
      "missing_customer_terms",
      "safe_next_action",
      "raw_diagnostics_exposed"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "accounting_data_quality_workflow",
      "Accounting Data Quality Queue",
      "GET /api/finance/accounting/data-quality",
      "safe_next_action_required",
      "affected_record_route_required",
      "support_only_details_redacted"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_data_quality"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "accounting_data_quality_workflow",
      "Data Quality",
      "Documents",
      "Periods"
    )
  },
  @{
    Path = "docs/reporting-accounting-data-quality.md"
    Patterns = @(
      "GET /api/finance/accounting/data-quality",
      "safe next action",
      "do not expose raw diagnostics",
      "reporting_task_52_accounting_data_quality"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_52_accounting_data_quality",
      "GET /api/finance/accounting/data-quality",
      "safe next action",
      "raw diagnostics"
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
if ($tracker -match "Task 52 - Add Accounting Data Quality Queue Coverage") {
  throw "Task 52 still present in reporting.md"
}
if ($tracker -notmatch "Task 53 - Add Load Closeout Dependency Coverage") {
  throw "Task 53 should remain in reporting.md"
}

Write-Host "Reporting Task 52 accounting data quality targeted checks passed."
