$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/revenue-recognition-policy", get(get_revenue_recognition_policy)',
      "finance_invoice_revenue_recognition_policy_contract_context",
      "finance_accounting_revenue_policy_unsupported",
      "invoice_date",
      "closeout_date",
      "historical_rerun_context_required"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "revenue_recognition_workflow",
      "Revenue Recognition And Accrual Boundary",
      "GET /api/finance/accounting/revenue-recognition-policy",
      "date_basis_fields",
      "closed_period_behavior_consistent",
      "historical_rerun_context_preserved"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_revenue_recognition_policy"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "revenue_recognition_workflow",
      "AR Aging",
      "Closeout",
      "Periods"
    )
  },
  @{
    Path = "docs/reporting-revenue-recognition.md"
    Patterns = @(
      "GET /api/finance/accounting/revenue-recognition-policy",
      "invoice date, service date",
      "Historical reruns preserve",
      "reporting_task_42_revenue_recognition"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_42_revenue_recognition",
      "GET /api/finance/accounting/revenue-recognition-policy",
      "date basis",
      "historical period context"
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
if ($tracker -match "Task 42 - Add Revenue Recognition And Accrual Boundary Coverage") {
  throw "Task 42 still present in reporting.md"
}
if ($tracker -notmatch "Task 43 - Add GL Coding And Account Mapping Coverage") {
  throw "Task 43 should remain in reporting.md"
}

Write-Host "Reporting Task 42 revenue recognition targeted checks passed."
