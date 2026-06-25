$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/collections", get(get_accounting_collections)',
      '"/customers/:customer_id/collections", get(get_customer_collections)',
      "finance_invoice_collections_cadence_contract_context",
      "automated_reminder_stages",
      "promised_pay_tracking",
      "customer_contact_history",
      "communication_history_permissioned"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "collections_cadence_workflow",
      "Collections Cadence Workflow",
      "GET /api/finance/accounting/collections",
      "GET /api/finance/accounting/customers/:customer_id/collections",
      "promised_pay_tracking",
      "pause_rules"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_collections"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "collections_cadence_workflow",
      "Collections",
      "Overdue",
      "Contact History"
    )
  },
  @{
    Path = "docs/reporting-collections-cadence.md"
    Patterns = @(
      "GET /api/finance/accounting/collections",
      "GET /api/finance/accounting/customers/:customer_id/collections",
      "promised-pay tracking",
      "reporting_task_39_collections_cadence"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_39_collections_cadence",
      "GET /api/finance/accounting/collections",
      "GET /api/finance/accounting/customers/:customer_id/collections",
      "automated reminder stages"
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
if ($tracker -match "Task 39 - Add Dunning And Collections Cadence Coverage") {
  throw "Task 39 still present in reporting.md"
}
if ($tracker -notmatch "Task 40 - Add Tax And Fee Governance Coverage") {
  throw "Task 40 should remain in reporting.md"
}

Write-Host "Reporting Task 39 collections cadence targeted checks passed."
