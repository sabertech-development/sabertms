$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/customer-portal-exposure", get(get_customer_portal_exposure)',
      "finance_customer_portal_exposure_contract_context",
      "finance_accounting_portal_internal_field_blocked",
      "invoice_list",
      "internal_only_fields",
      "access_audit_fields"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "customer_portal_exposure_workflow",
      "Customer Portal Exposure",
      "GET /api/finance/accounting/customer-portal-exposure",
      "customer_can_see",
      "internal_only_blocked",
      "access_audit_available"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_customer_portal_exposure"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "customer_portal_exposure_workflow",
      "Portal",
      "PDFs",
      "Statements"
    )
  },
  @{
    Path = "docs/reporting-customer-portal-exposure.md"
    Patterns = @(
      "GET /api/finance/accounting/customer-portal-exposure",
      "what customers can and cannot see",
      "internal-only accounting fields",
      "reporting_task_50_customer_portal_exposure"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_50_customer_portal_exposure",
      "GET /api/finance/accounting/customer-portal-exposure",
      "what customers can and cannot see",
      "internal-only accounting fields"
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
if ($tracker -match "Task 50 - Add Customer Portal Exposure Coverage") {
  throw "Task 50 still present in reporting.md"
}
if ($tracker -notmatch "Task 51 - Add Accounting Dashboard Coverage") {
  throw "Task 51 should remain in reporting.md"
}

Write-Host "Reporting Task 50 customer portal exposure targeted checks passed."
