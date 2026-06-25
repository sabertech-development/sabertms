$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      "finance_invoice_billing_readiness_contract_context",
      "finance_accounting_closeout_not_invoice_ready",
      "closeout_state",
      "rating_snapshot",
      "non_closeout_ready_loads_not_invoice_ready",
      "GET /api/finance/accounting/loads/:load_id/billing-readiness"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "load_closeout_dependency_workflow",
      "Load Closeout Dependency",
      "GET /api/finance/accounting/loads/:load_id/billing-readiness",
      "invoice_readiness_aligns_with_closeout_policy",
      "flags_non_closeout_ready_as_blocked",
      "safe_next_action"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_billing_readiness"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "load_closeout_dependency_workflow",
      "Closeout",
      "Readiness",
      "Documents"
    )
  },
  @{
    Path = "docs/reporting-load-closeout-dependency.md"
    Patterns = @(
      "GET /api/finance/accounting/loads/:load_id/billing-readiness",
      "Non-closeout-ready loads are not invoice-ready",
      "safe next action",
      "reporting_task_53_load_closeout_dependency"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_53_load_closeout_dependency",
      "GET /api/finance/accounting/loads/:load_id/billing-readiness",
      "non-closeout-ready loads",
      "invoice readiness"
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
if ($tracker -match "Task 53 - Add Load Closeout Dependency Coverage") {
  throw "Task 53 still present in reporting.md"
}
if ($tracker -notmatch "Task 54 - Add Reconciliation Workspace Coverage") {
  throw "Task 54 should remain in reporting.md"
}

Write-Host "Reporting Task 53 load closeout dependency targeted checks passed."
