$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/refunds"',
      "get(get_accounting_refunds).post(post_accounting_refund)",
      "finance_refund_workflow_contract_context",
      "finance_accounting_refund_approval_required",
      "customer_overpayment",
      "payment_method_detail"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "refund_workflow",
      "Refund Workflow",
      "GET /api/finance/accounting/refunds",
      "POST /api/finance/accounting/refunds",
      "reconciles_to_ar_payment_state",
      "payment_method_details_redacted"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_refunds"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "refund_workflow",
      "Refunds",
      "Reconciliation",
      "Statements"
    )
  },
  @{
    Path = "docs/reporting-refunds.md"
    Patterns = @(
      "GET /api/finance/accounting/refunds",
      "POST /api/finance/accounting/refunds",
      "AR/payment state",
      "reporting_task_49_refunds"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_49_refunds",
      "GET /api/finance/accounting/refunds",
      "POST /api/finance/accounting/refunds",
      "AR/payment state"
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
if ($tracker -match "Task 49 - Add Refund Workflow Coverage") {
  throw "Task 49 still present in reporting.md"
}
if ($tracker -notmatch "Task 50 - Add Customer Portal Exposure Coverage") {
  throw "Task 50 should remain in reporting.md"
}

Write-Host "Reporting Task 49 refunds targeted checks passed."
