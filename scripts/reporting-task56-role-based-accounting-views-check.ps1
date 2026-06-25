$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/role-views", get(get_accounting_role_views)',
      "finance_accounting_role_views_contract_context",
      "finance_accounting_role_view_permission_mismatch",
      "ar_clerk",
      "read_only_executive",
      "least_privilege_defaults"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "role_based_accounting_views_workflow",
      "Role-Based Accounting Views",
      "GET /api/finance/accounting/role-views",
      "matches_backend_permissions",
      "matches_redaction_policy",
      "permission_mismatch_fails_closed"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_role_views"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "role_based_accounting_views_workflow",
      "Role Views",
      "Observability",
      "Reconciliation"
    )
  },
  @{
    Path = "docs/reporting-role-based-accounting-views.md"
    Patterns = @(
      "GET /api/finance/accounting/role-views",
      "least-privilege defaults",
      "backend permissions and redaction policy",
      "reporting_task_56_role_based_accounting_views"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_56_role_based_accounting_views",
      "GET /api/finance/accounting/role-views",
      "backend permissions",
      "least-privilege"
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
if ($tracker -match "Task 56 - Add Role-Based Accounting Views Coverage") {
  throw "Task 56 still present in reporting.md"
}

Write-Host "Reporting Task 56 role-based accounting views targeted checks passed."
