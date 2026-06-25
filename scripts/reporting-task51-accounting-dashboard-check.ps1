$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/dashboard", get(get_accounting_dashboard)',
      "finance_accounting_dashboard_contract_context",
      "finance_accounting_dashboard_reconciliation_failed",
      "ar_summary",
      "sync_failures",
      "reconciliation_required"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "accounting_dashboard_workflow",
      "Accounting Dashboard",
      "GET /api/finance/accounting/dashboard",
      "reconciles_to_route_backed_accounting_reports",
      "high_risk_exports",
      "permissioned_drilldowns"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_dashboard"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "accounting_dashboard_workflow",
      "Payments",
      "Disputes",
      "Collections"
    )
  },
  @{
    Path = "docs/reporting-accounting-dashboard.md"
    Patterns = @(
      "GET /api/finance/accounting/dashboard",
      "Dashboard numbers reconcile to route-backed accounting reports",
      "sync failures",
      "reporting_task_51_accounting_dashboard"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_51_accounting_dashboard",
      "GET /api/finance/accounting/dashboard",
      "route-backed accounting reports",
      "sync failures"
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
if ($tracker -match "Task 51 - Add Accounting Dashboard Coverage") {
  throw "Task 51 still present in reporting.md"
}
if ($tracker -notmatch "Task 52 - Add Accounting Data Quality Queue Coverage") {
  throw "Task 52 should remain in reporting.md"
}

Write-Host "Reporting Task 51 accounting dashboard targeted checks passed."
