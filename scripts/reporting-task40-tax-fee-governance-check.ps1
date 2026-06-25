$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/tax-fee-policy", get(get_tax_fee_policy)',
      "finance_invoice_tax_fee_policy_contract_context",
      "finance_accounting_tax_fee_policy_unsupported",
      "finance_accounting_tax_fee_policy_ambiguous",
      "fail_closed_without_partial_totals",
      "jurisdiction_required"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "tax_fee_governance_workflow",
      "Tax And Fee Governance",
      "GET /api/finance/accounting/tax-fee-policy",
      "partial_or_ambiguous_totals_blocked",
      "exemption_state_preserved",
      "jurisdiction_state_preserved"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_tax_fee_policy"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "tax_fee_governance_workflow",
      "Line Items",
      "Exports",
      "Sync"
    )
  },
  @{
    Path = "docs/reporting-tax-fee-governance.md"
    Patterns = @(
      "GET /api/finance/accounting/tax-fee-policy",
      "unsupported, exempt, taxable",
      "fails closed without partial",
      "reporting_task_40_tax_fee_governance"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_40_tax_fee_governance",
      "GET /api/finance/accounting/tax-fee-policy",
      "unsupported, exempt, taxable",
      "fail-closed"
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
if ($tracker -match "Task 40 - Add Tax And Fee Governance Coverage") {
  throw "Task 40 still present in reporting.md"
}
if ($tracker -notmatch "Task 41 - Add Multi-Currency Accounting Policy Coverage") {
  throw "Task 41 should remain in reporting.md"
}

Write-Host "Reporting Task 40 tax and fee governance targeted checks passed."
