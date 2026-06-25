$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/currency-policy", get(get_currency_policy)',
      "finance_invoice_currency_policy_contract_context",
      "finance_accounting_currency_policy_unsupported",
      "finance_accounting_currency_policy_mixed",
      "finance_accounting_currency_policy_fx_missing",
      "USD_ONLY_UNLESS_FX_SNAPSHOT_PRESENT",
      "silent_mixing_blocked"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "currency_policy_workflow",
      "Multi-Currency Accounting Policy",
      "GET /api/finance/accounting/currency-policy",
      "fx_metadata",
      "unsupported_currency_fail_closed",
      "silent_mixing_blocked"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_currency_policy"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "currency_policy_workflow",
      "Payments",
      "Statements",
      "Sync"
    )
  },
  @{
    Path = "docs/reporting-currency-policy.md"
    Patterns = @(
      "GET /api/finance/accounting/currency-policy",
      "Reports and exports do not mix currencies silently",
      "FX source",
      "reporting_task_41_currency_policy"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_41_currency_policy",
      "GET /api/finance/accounting/currency-policy",
      "FX source",
      "do not mix currencies silently"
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
if ($tracker -match "Task 41 - Add Multi-Currency Accounting Policy Coverage") {
  throw "Task 41 still present in reporting.md"
}
if ($tracker -notmatch "Task 42 - Add Revenue Recognition And Accrual Boundary Coverage") {
  throw "Task 42 should remain in reporting.md"
}

Write-Host "Reporting Task 41 currency policy targeted checks passed."
