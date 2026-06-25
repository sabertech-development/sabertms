$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/statements", post(post_accounting_statement)',
      '"/statements/:statement_id", get(get_accounting_statement_contract)',
      '"/statements/:statement_id/download", get(download_accounting_statement)',
      "finance_customer_statement_contract_context",
      "finance_accounting_statement_guarded",
      "finance_accounting_statement_download_failed",
      "finance_customer_statement_7y",
      "reconciles_to_ar_totals"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "customer_statement_workflow",
      "Customer Statement Workflow",
      "statement_balance",
      "statement_generation",
      "POST /api/finance/accounting/statements",
      "GET /api/finance/accounting/statements/:statement_id/download"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_statements"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "customer_statement_workflow",
      "Statements",
      "Customers",
      "AR Aging",
      "Payments",
      "Disputes"
    )
  },
  @{
    Path = "docs/reporting-customer-statement-workflow.md"
    Patterns = @(
      "POST /api/finance/accounting/statements",
      "GET /api/finance/accounting/statements/:statement_id/download",
      "statement balance",
      "reporting_task_38_customer_statement_workflow"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_38_customer_statement_workflow",
      "POST /api/finance/accounting/statements",
      "GET /api/finance/accounting/statements/:statement_id/download",
      "finance_customer_statement_7y"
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
if ($tracker -match "Task 38 - Add Customer Statement Workflow Coverage") {
  throw "Task 38 still present in reporting.md"
}
if ($tracker -notmatch "Task 39 - Add Dunning And Collections Cadence Coverage") {
  throw "Task 39 should remain in reporting.md"
}

Write-Host "Reporting Task 38 customer statement workflow targeted checks passed."
