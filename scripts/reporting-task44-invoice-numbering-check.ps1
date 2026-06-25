$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/invoice-numbering-policy", get(get_invoice_numbering_policy)',
      "finance_invoice_numbering_policy_contract_context",
      "finance_accounting_invoice_number_collision",
      "manual_override_policy",
      "collision_handling",
      "cross_company_sequence_hidden"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "invoice_numbering_workflow",
      "Invoice Numbering Policy",
      "GET /api/finance/accounting/invoice-numbering-policy",
      "cross_company_sequence_hidden",
      "gap_detected",
      "external_number_conflict"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_invoice_numbering_policy"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "invoice_numbering_workflow",
      "Data Quality",
      "Audit",
      "Exports"
    )
  },
  @{
    Path = "docs/reporting-invoice-numbering.md"
    Patterns = @(
      "GET /api/finance/accounting/invoice-numbering-policy",
      "prefixes, gaps, manual overrides",
      "Cross-company sequence internals are hidden",
      "reporting_task_44_invoice_numbering"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_44_invoice_numbering",
      "GET /api/finance/accounting/invoice-numbering-policy",
      "cross-company sequence",
      "numbering exceptions"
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
if ($tracker -match "Task 44 - Add Invoice Numbering Policy Coverage") {
  throw "Task 44 still present in reporting.md"
}
if ($tracker -notmatch "Task 45 - Add Customer Billing Profile Coverage") {
  throw "Task 45 should remain in reporting.md"
}

Write-Host "Reporting Task 44 invoice numbering targeted checks passed."
