$ErrorActionPreference = "Stop"

$checks = @(
  @{
    Path = "backend/src/api/finance_accounting.rs"
    Patterns = @(
      '"/adjustments", get(get_accounting_adjustments)',
      "finance_adjustment_approval_contract_context",
      "finance_accounting_adjustment_approval_required",
      "manual_line_item_edit",
      "pending_approval",
      "cannot_hide_states"
    )
  },
  @{
    Path = "backend/src/api/finance_reports.rs"
    Patterns = @(
      "adjustment_approval_workflow",
      "Adjustment Approval Workflow",
      "GET /api/finance/accounting/adjustments",
      "pending_and_rejected_visible",
      "adjustment_queue",
      "adjustment_history"
    )
  },
  @{
    Path = "backend/src/domain/reporting.rs"
    Patterns = @(
      "finance_accounting_adjustments"
    )
  },
  @{
    Path = "frontend/src/pages/reporting.rs"
    Patterns = @(
      "adjustment_approval_workflow",
      "Adjustments",
      "Credit Memos",
      "Periods"
    )
  },
  @{
    Path = "docs/reporting-adjustment-approval.md"
    Patterns = @(
      "GET /api/finance/accounting/adjustments",
      "Pending and rejected governed changes cannot be hidden",
      "approval state, approver, reason",
      "reporting_task_47_adjustment_approval"
    )
  },
  @{
    Path = "apiroutes.md"
    Patterns = @(
      "reporting_task_47_adjustment_approval",
      "GET /api/finance/accounting/adjustments",
      "pending and rejected",
      "audit evidence"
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
if ($tracker -match "Task 47 - Add Adjustment Approval Workflow Coverage") {
  throw "Task 47 still present in reporting.md"
}
if ($tracker -notmatch "Task 48 - Add Rebill And Revised Invoice Flow Coverage") {
  throw "Task 48 should remain in reporting.md"
}

Write-Host "Reporting Task 47 adjustment approval targeted checks passed."
