$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/notifications", get(get_accounting_notifications)',
      "finance_accounting_notification_contract_context",
      "finance_accounting_notification_recipient_restricted",
      "promised_pay_missed",
      "delivery_channel",
      "tenant_scoped"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "accounting_notification_workflow",
      "Accounting Notification Center",
      "GET /api/finance/accounting/notifications",
      "restricted_recipients_permissioned",
      "unauthorized_recipients_hidden",
      "audit_state_required"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_notifications"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "accounting_notification_workflow",
      "Notifications",
      "Disputes",
      "Collections"
    )
  },
  @{
    Path = "docs/reporting-accounting-notifications.md"
    Patterns = @(
      "GET /api/finance/accounting/notifications",
      "do not reveal unauthorized recipients",
      "delivery channel",
      "reporting_task_55_accounting_notifications"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_55_accounting_notifications",
      "GET /api/finance/accounting/notifications",
      "unauthorized recipients",
      "tenant-scoped"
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
if ($tracker -match "Task 55 - Add Accounting Notification Center Coverage") {
  throw "Task 55 still present in reporting.md"
}
if ($tracker -notmatch "Task 56 - Add Role-Based Accounting Views Coverage") {
  throw "Task 56 should remain in reporting.md"
}

Write-Host "Reporting Task 55 accounting notifications targeted checks passed."
