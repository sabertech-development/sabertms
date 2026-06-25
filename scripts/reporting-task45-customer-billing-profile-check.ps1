$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/customers/:customer_id/billing-profile"',
      "finance_customer_billing_profile_contract_context",
      "finance_accounting_billing_profile_missing",
      "po_requirements",
      "credit_hold",
      "invoice_blocker"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "customer_billing_profile_workflow",
      "Customer Billing Profile",
      "GET /api/finance/accounting/customers/:customer_id/billing-profile",
      "explains_invoice_blockers",
      "customer_specific_requirements",
      "permissioned_contacts"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_customer_billing_profiles"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "customer_billing_profile_workflow",
      "Readiness",
      "Documents",
      "Data Quality"
    )
  },
  @{
    Path = "docs/reporting-customer-billing-profile.md"
    Patterns = @(
      "GET /api/finance/accounting/customers/:customer_id/billing-profile",
      "customer terms, billing contact",
      "invoice blockers",
      "reporting_task_45_customer_billing_profile"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_45_customer_billing_profile",
      "GET /api/finance/accounting/customers/:customer_id/billing-profile",
      "invoice blockers",
      "customer-specific requirements"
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
if ($tracker -match "Task 45 - Add Customer Billing Profile Coverage") {
  throw "Task 45 still present in reporting.md"
}
if ($tracker -notmatch "Task 46 - Add Remittance And Payment Instruction Coverage") {
  throw "Task 46 should remain in reporting.md"
}

Write-Host "Reporting Task 45 customer billing profile targeted checks passed."
