$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/invoices/:invoice_id/revisions"',
      "finance_invoice_revision_contract_context",
      "finance_accounting_invoice_revision_lineage_missing",
      "void_and_reissue",
      "revision_group_id",
      "double_count_controls"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "invoice_revision_workflow",
      "Rebill And Revised Invoice Flow",
      "GET /api/finance/accounting/invoices/:invoice_id/revisions",
      "lineage_preserved",
      "original_and_replacement_deduplicated",
      "sync_reversal_visible"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_invoice_revisions"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "invoice_revision_workflow",
      "Invoices",
      "Disputes",
      "Customers"
    )
  },
  @{
    Path = "docs/reporting-invoice-revisions.md"
    Patterns = @(
      "GET /api/finance/accounting/invoices/:invoice_id/revisions",
      "Original and replacement invoices are deduplicated",
      "external accounting sync reversal",
      "reporting_task_48_invoice_revisions"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_48_invoice_revisions",
      "GET /api/finance/accounting/invoices/:invoice_id/revisions",
      "do not double-count",
      "revision lineage"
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
if ($tracker -match "Task 48 - Add Rebill And Revised Invoice Flow Coverage") {
  throw "Task 48 still present in reporting.md"
}
if ($tracker -notmatch "Task 49 - Add Refund Workflow Coverage") {
  throw "Task 49 should remain in reporting.md"
}

Write-Host "Reporting Task 48 invoice revisions targeted checks passed."
