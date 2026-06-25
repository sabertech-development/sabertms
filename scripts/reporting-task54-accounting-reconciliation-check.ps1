$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      "GET /api/finance/accounting/sync/reconciliation",
      "reconciliation_workspace",
      "finance_accounting_reconciliation_mismatch",
      "missing_external_id",
      "amount_variance",
      "retry_reconcile_links_permissioned"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "accounting_reconciliation_workflow",
      "Reconciliation Workspace",
      "GET /api/finance/accounting/sync/reconciliation",
      "duplicate_external_record",
      "support_safe",
      "audit_backed"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_sync_reconciliation"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "accounting_reconciliation_workflow",
      "Reconciliation",
      "Sync",
      "Payments"
    )
  },
  @{
    Path = "docs/reporting-accounting-reconciliation.md"
    Patterns = @(
      "GET /api/finance/accounting/sync/reconciliation",
      "missing external IDs",
      "support-safe, permissioned, and audit-backed",
      "reporting_task_54_accounting_reconciliation"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_54_accounting_reconciliation",
      "GET /api/finance/accounting/sync/reconciliation",
      "amount variance",
      "support-safe"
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
if ($tracker -match "Task 54 - Add Reconciliation Workspace Coverage") {
  throw "Task 54 still present in reporting.md"
}
if ($tracker -notmatch "Task 55 - Add Accounting Notification Center Coverage") {
  throw "Task 55 should remain in reporting.md"
}

Write-Host "Reporting Task 54 accounting reconciliation targeted checks passed."
