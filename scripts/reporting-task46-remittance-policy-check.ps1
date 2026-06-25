$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/remittance-policy", get(get_remittance_policy)',
      "finance_remittance_policy_contract_context",
      "finance_accounting_remittance_unmasked_forbidden",
      "masked_bank_detail",
      "unmasked_bank_data_exportable",
      "full_bank_account_number"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "remittance_policy_workflow",
      "Remittance And Payment Instructions",
      "GET /api/finance/accounting/remittance-policy",
      "unmasked_bank_data_exportable",
      "bank_details_masked",
      "portal_reports"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_remittance_policy"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "remittance_policy_workflow",
      "PDFs",
      "Portal",
      "Payments"
    )
  },
  @{
    Path = "docs/reporting-remittance-policy.md"
    Patterns = @(
      "GET /api/finance/accounting/remittance-policy",
      "ACH, wire, check",
      "never exposes unmasked banking data",
      "reporting_task_46_remittance_policy"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_46_remittance_policy",
      "GET /api/finance/accounting/remittance-policy",
      "unmasked banking data",
      "masked bank detail"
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
if ($tracker -match "Task 46 - Add Remittance And Payment Instruction Coverage") {
  throw "Task 46 still present in reporting.md"
}
if ($tracker -notmatch "Task 47 - Add Adjustment Approval Workflow Coverage") {
  throw "Task 47 should remain in reporting.md"
}

Write-Host "Reporting Task 46 remittance policy targeted checks passed."
